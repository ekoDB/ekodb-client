/**
 * Query index management: the typed helpers over /api/indexes/query.
 *
 * These tests mock fetch, as client.test.ts does, so they exercise the public
 * methods through the real request path: the URL, the method, the JSON body and
 * the error mapping.
 */

import { describe, it, expect, beforeEach, vi } from "vitest";
import { EkoDBApiError, EkoDBClient, SerializationFormat } from "./client";

const mockFetch = vi.fn();
global.fetch = mockFetch;

function createTestClient(): EkoDBClient {
  return new EkoDBClient({
    baseURL: "http://localhost:8080",
    apiKey: "test-api-key",
    format: SerializationFormat.Json,
    shouldRetry: false,
  });
}

function mockTokenResponse(): void {
  mockFetch.mockResolvedValueOnce({
    ok: true,
    status: 200,
    json: async () => ({ token: "test-jwt-token" }),
    headers: new Headers(),
  });
}

function mockJsonResponse(data: unknown, status = 200): void {
  mockFetch.mockResolvedValueOnce({
    ok: status >= 200 && status < 300,
    status,
    json: async () => data,
    text: async () => JSON.stringify(data),
    headers: new Headers({ "content-type": "application/json" }),
  });
}

/** The request the client sent after the token exchange (call 0 is the exchange). */
function sentRequest(): { url: string; method: string; body: unknown } {
  const [url, init] = mockFetch.mock.calls[1] as [string, RequestInit];
  const body =
    typeof init.body === "string" ? JSON.parse(init.body) : undefined;
  return { url, method: init.method ?? "GET", body };
}

const compositeIndex = {
  label: "one_membership_per_person",
  collection: "memberships",
  fields: ["person_id", "club_id"],
  index_type: "Hash" as const,
  unique: true,
  sparse: false,
};

describe("createQueryIndex", () => {
  beforeEach(() => {
    mockFetch.mockReset();
  });

  it("posts a composite unique definition and returns the created index", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(
      {
        status: "success",
        message: "Index 'one_membership_per_person' created successfully",
        index: compositeIndex,
      },
      201,
    );

    const index = await client.createQueryIndex("memberships", {
      label: "one_membership_per_person",
      fields: ["person_id", "club_id"],
      index_type: "Hash",
      unique: true,
      sparse: false,
    });

    expect(sentRequest()).toEqual({
      url: "http://localhost:8080/api/indexes/query/memberships",
      method: "POST",
      body: {
        label: "one_membership_per_person",
        fields: ["person_id", "club_id"],
        index_type: "Hash",
        unique: true,
        sparse: false,
      },
    });
    expect(index).toEqual(compositeIndex);
  });

  it("defaults to a Hash, non-unique, non-sparse index when those are omitted", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(
      {
        status: "success",
        message: "ok",
        index: { ...compositeIndex, unique: false },
      },
      201,
    );

    await client.createQueryIndex("memberships", {
      label: "by_person",
      fields: ["person_id"],
    });

    expect(sentRequest().body).toEqual({
      label: "by_person",
      fields: ["person_id"],
      index_type: "Hash",
      unique: false,
      sparse: false,
    });
  });

  it("sends a BTree index type as the server's BTree string", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(
      {
        status: "success",
        message: "ok",
        index: { ...compositeIndex, index_type: "BTree" },
      },
      201,
    );

    await client.createQueryIndex("memberships", {
      label: "by_person",
      fields: ["person_id"],
      index_type: "BTree",
    });

    expect((sentRequest().body as { index_type: string }).index_type).toBe(
      "BTree",
    );
  });

  it("surfaces a 409 for an index that already exists as an EkoDBApiError", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(
      { error: "An index on fields [person_id, club_id] already exists" },
      409,
    );

    const error = await client
      .createQueryIndex("memberships", {
        label: "one_membership_per_person",
        fields: ["person_id", "club_id"],
        unique: true,
      })
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(409);
    expect((error as EkoDBApiError).message).toContain("already exists");
  });

  it("surfaces a 409 over stored duplicates, carrying the server's message", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(
      {
        error:
          "cannot create a unique index on [person_id, club_id] in collection 'memberships': stored records already share values",
      },
      409,
    );

    const error = await client
      .createQueryIndex("memberships", {
        label: "one_membership_per_person",
        fields: ["person_id", "club_id"],
        unique: true,
      })
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(409);
    expect((error as EkoDBApiError).message).toContain(
      "stored records already share values",
    );
  });

  it("refuses a blank label before sending any request", async () => {
    const client = createTestClient();

    await expect(
      client.createQueryIndex("memberships", {
        label: "   ",
        fields: ["person_id"],
      }),
    ).rejects.toThrow("A query index needs a label");
    expect(mockFetch).not.toHaveBeenCalled();
  });

  it("refuses an empty field list before sending any request", async () => {
    const client = createTestClient();

    await expect(
      client.createQueryIndex("memberships", { label: "x", fields: [] }),
    ).rejects.toThrow("A query index needs at least one field");
    expect(mockFetch).not.toHaveBeenCalled();
  });

  it("refuses an empty field name before sending any request", async () => {
    const client = createTestClient();

    await expect(
      client.createQueryIndex("memberships", {
        label: "x",
        fields: ["person_id", ""],
      }),
    ).rejects.toThrow("A query index field name cannot be empty");
    expect(mockFetch).not.toHaveBeenCalled();
  });

  it("refuses a field name containing the key separator before sending any request", async () => {
    const client = createTestClient();

    await expect(
      client.createQueryIndex("memberships", {
        label: "x",
        fields: ["person+id"],
      }),
    ).rejects.toThrow("cannot contain '+'");
    expect(mockFetch).not.toHaveBeenCalled();
  });
});

describe("createQueryIndex is sent once", () => {
  /** A client with retries enabled, as a default client is: the create must still go out once. */
  function retryingClient(): EkoDBClient {
    return new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.Json,
      shouldRetry: true,
      maxRetries: 3,
    });
  }

  const createRequest = {
    label: "memberships_person_club",
    fields: ["person_id", "club_id"],
    unique: true,
  };

  beforeEach(() => {
    mockFetch.mockReset();
  });

  it("does not re-send a create the server throttles with 429", async () => {
    const client = retryingClient();
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({}),
      text: async () => "rate limited",
      headers: new Headers({ "retry-after": "0" }),
    });

    await expect(
      client.createQueryIndex("memberships", createRequest),
    ).rejects.toThrow();
    // Call 0 is the token exchange; the create is exactly one send.
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("does not re-send a create the server answers 503", async () => {
    const client = retryingClient();
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 503,
      json: async () => ({}),
      text: async () => "unavailable",
      headers: new Headers(),
    });

    await expect(
      client.createQueryIndex("memberships", createRequest),
    ).rejects.toThrow();
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("does not re-send a create whose transport failed", async () => {
    const client = retryingClient();
    mockTokenResponse();
    mockFetch.mockRejectedValueOnce(new TypeError("fetch failed"));

    await expect(
      client.createQueryIndex("memberships", createRequest),
    ).rejects.toThrow();
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("refuses a whitespace-only field name before sending any request, as Rust and Python do", async () => {
    const client = retryingClient();

    await expect(
      client.createQueryIndex("memberships", {
        label: "x",
        fields: ["person_id", "   "],
      }),
    ).rejects.toThrow("A query index field name cannot be empty");
    expect(mockFetch).not.toHaveBeenCalled();
  });
});

describe("listQueryIndexes", () => {
  beforeEach(() => {
    mockFetch.mockReset();
  });

  it("reads single-field and composite indexes from the collection's list route", async () => {
    const client = createTestClient();
    mockTokenResponse();
    const single = {
      label: "by_person",
      collection: "memberships",
      field: "person_id",
      fields: ["person_id"],
      index_type: "BTree",
      unique: false,
      sparse: true,
    };
    mockJsonResponse({
      collection: "memberships",
      indexes: [single, compositeIndex],
      count: 2,
    });

    const indexes = await client.listQueryIndexes("memberships");

    expect(sentRequest()).toEqual({
      url: "http://localhost:8080/api/indexes/query/memberships",
      method: "GET",
      body: undefined,
    });
    expect(indexes).toEqual([single, compositeIndex]);
    expect(indexes[1].field).toBeUndefined();
  });
});

describe("deleteQueryIndex", () => {
  beforeEach(() => {
    mockFetch.mockReset();
  });

  it("names a composite index by its fields joined with '+' in the path", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "success", message: "deleted", index: null });

    await client.deleteQueryIndex("memberships", ["person_id", "club_id"]);

    expect(sentRequest()).toEqual({
      url: "http://localhost:8080/api/indexes/query/memberships/person_id+club_id",
      method: "DELETE",
      body: undefined,
    });
  });

  it("names a single-field index by that field", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "success", message: "deleted", index: null });

    await client.deleteQueryIndex("memberships", ["person_id"]);

    expect(sentRequest().url).toBe(
      "http://localhost:8080/api/indexes/query/memberships/person_id",
    );
  });

  it("refuses an empty field list or a '+' in a field before sending any request", async () => {
    const client = createTestClient();

    await expect(client.deleteQueryIndex("memberships", [])).rejects.toThrow(
      "A query index needs at least one field",
    );
    await expect(
      client.deleteQueryIndex("memberships", ["a+b"]),
    ).rejects.toThrow("cannot contain '+'");
    expect(mockFetch).not.toHaveBeenCalled();
  });
});
