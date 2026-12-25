/**
 * Unit tests for ekoDB TypeScript client
 *
 * These tests use vitest and mock fetch to test client methods
 * without requiring a running ekoDB server.
 */

import { describe, it, expect, beforeEach, vi, afterEach } from "vitest";
import { encode } from "@msgpack/msgpack";
import {
  COUNT_UNSUPPORTED_MESSAGE,
  EkoDBApiError,
  EkoDBClient,
  RateLimitError,
  SerializationFormat,
  extractRecordId,
  DEFAULT_REQUEST_TIMEOUT_MS,
  parseHealthStatus,
} from "./client";
import type { ChatMessageRequest, ChatModels } from "./client";
import { SearchQueryBuilder } from "./search";
import { VALID_FIELD_TYPES } from "./schema";
import type { QueryExpression } from "./query-expression";

// Mock fetch globally
const mockFetch = vi.fn();
global.fetch = mockFetch;

// ============================================================================
// Test Helpers
// ============================================================================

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
    headers: new Headers({
      "content-type": "application/json",
    }),
  });
}

it("does not expose the retired force_summarize chat option", () => {
  const request: ChatMessageRequest = {
    message: "hello",
    // @ts-expect-error force_summarize was removed from the server contract
    force_summarize: true,
  };
  expect(request.message).toBe("hello");
});

function mockErrorResponse(status: number, message: string): void {
  mockFetch.mockResolvedValueOnce({
    ok: false,
    status,
    json: async () => ({ error: message }),
    text: async () => message,
    headers: new Headers(),
  });
}

// ============================================================================
// Setup/Teardown
// ============================================================================

beforeEach(() => {
  mockFetch.mockReset();
});

afterEach(() => {
  vi.clearAllMocks();
});

// ============================================================================
// Client Configuration Tests
// ============================================================================

describe("EkoDBClient configuration", () => {
  it("creates client with required config", () => {
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-key",
    });
    expect(client).toBeInstanceOf(EkoDBClient);
  });

  it("creates client with all options", () => {
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-key",
      maxRetries: 5,
      shouldRetry: true,
      format: SerializationFormat.Json,
    });
    expect(client).toBeInstanceOf(EkoDBClient);
  });
});

// ============================================================================
// Health Check Tests
// ============================================================================

// Note: Health check tests require specific response format matching
// Covered by integration tests

// ============================================================================
// Insert Tests
// ============================================================================

describe("EkoDBClient insert", () => {
  it("forwards bypassCache=false on the wire", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "record_123" });

    await client.insert("users", { name: "Test" }, { bypassCache: false });

    const [url] = mockFetch.mock.calls[1];
    expect(new URL(url as string).searchParams.get("bypass_cache")).toBe(
      "false",
    );
  });

  it("inserts record successfully", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "record_123", name: "Test" });

    const result = await client.insert("users", { name: "Test" });

    expect(result).toHaveProperty("id", "record_123");
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("inserts record with TTL", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "record_123", name: "Test", ttl: "30m" });

    const result = await client.insert("users", { name: "Test", ttl: "30m" });

    expect(result).toHaveProperty("id");
  });
});

// ============================================================================
// Find Tests
// ============================================================================

describe("EkoDBClient find", () => {
  it("finds records with query", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([
      { id: "user_1", name: "Alice" },
      { id: "user_2", name: "Bob" },
    ]);

    const result = await client.find("users", { limit: 10 });

    expect(result).toHaveLength(2);
    expect(result[0]).toHaveProperty("name", "Alice");
  });

  it("finds record by ID", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123", name: "Alice" });

    const result = await client.findById("users", "user_123");

    expect(result).toHaveProperty("id", "user_123");
  });

  it("throws error for not found record", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(404, "Not found");

    await expect(client.findById("users", "nonexistent")).rejects.toThrow();
  });
});

// ============================================================================
// Update Tests
// ============================================================================

describe("EkoDBClient update", () => {
  it("forwards cache and projection options on the wire", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "user_123" });

    await client.update(
      "users",
      "user_123",
      { name: "Test" },
      {
        bypassCache: true,
        selectFields: ["name", "display name"],
        excludeFields: ["secret"],
      },
    );

    const [url] = mockFetch.mock.calls[1];
    const params = new URL(url as string).searchParams;
    expect(params.get("bypass_cache")).toBe("true");
    expect(params.get("select_fields")).toBe("name,display name");
    expect(params.get("exclude_fields")).toBe("secret");
  });

  it("updates record successfully", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123", name: "Updated" });

    const result = await client.update("users", "user_123", {
      name: "Updated",
    });

    expect(result).toHaveProperty("name", "Updated");
  });
});

// ============================================================================
// Atomic Field Action Tests
// ============================================================================

describe("EkoDBClient updateWithAction", () => {
  it("increments a field", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "rec_1", views: 42 });

    const result = await client.updateWithAction(
      "counters",
      "rec_1",
      "increment",
      "views",
      1,
    );

    expect(result).toHaveProperty("views", 42);
  });

  it("pushes to an array field", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "rec_2", tags: ["rust", "new-tag"] });

    const result = await client.updateWithAction(
      "lists",
      "rec_2",
      "push",
      "tags",
      "new-tag",
    );

    expect(result.tags).toContain("new-tag");
  });

  it("clears a field without value", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "rec_3", temp: 0 });

    const result = await client.updateWithAction(
      "data",
      "rec_3",
      "clear",
      "temp",
    );

    expect(result).toHaveProperty("temp", 0);
  });
});

describe("EkoDBClient updateWithActionSequence", () => {
  it("applies multiple actions atomically", async () => {
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.MessagePack,
      shouldRetry: false,
    });

    mockTokenResponse();
    mockJsonResponse({ id: "player_1", score: 110, lives: 2 });

    const result = await client.updateWithActionSequence("game", "player_1", [
      ["increment", "score", 10],
      ["decrement", "lives", 1],
      ["push", "log", "hit"],
    ]);

    expect(result).toHaveProperty("score", 110);
    expect(result).toHaveProperty("lives", 2);
    expect(mockFetch.mock.calls[1]?.[1]?.headers).toMatchObject({
      "Content-Type": "application/json",
      Accept: "application/json",
    });
  });
});

// ============================================================================
// Delete Tests
// ============================================================================

describe("EkoDBClient delete", () => {
  it("deletes record successfully", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123", deleted: true });

    await expect(client.delete("users", "user_123")).resolves.not.toThrow();
  });
});

// ============================================================================
// Batch Operations Tests
// ============================================================================

describe("EkoDBClient batch operations", () => {
  it("batch inserts records", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      successful: ["id_1", "id_2", "id_3"],
      failed: [],
    });

    const records = [{ name: "A" }, { name: "B" }, { name: "C" }];
    const result = await client.batchInsert("users", records);

    expect(result.successful).toHaveLength(3);
    expect(result.failed).toHaveLength(0);
  });

  it("batch deletes records", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      successful: ["id_1", "id_2"],
      failed: [],
    });

    const result = await client.batchDelete("users", ["id_1", "id_2"]);

    expect(result.successful).toHaveLength(2);
  });

  it("batchInsert sends transaction_id as a query param", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ successful: ["id_1"], failed: [] });

    await client.batchInsert("users", [{ name: "A" }], {
      transactionId: "tx_123",
    });

    const [url, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("POST");
    const parsed = new URL(url as string);
    expect(parsed.pathname).toBe("/api/batch/insert/users");
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
  });

  it("batchUpdate sends transaction_id as a query param", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ successful: ["id_1"], failed: [] });

    await client.batchUpdate("users", [{ id: "id_1", data: { name: "B" } }], {
      transactionId: "tx_123",
    });

    const [url, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("PUT");
    const parsed = new URL(url as string);
    expect(parsed.pathname).toBe("/api/batch/update/users");
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
  });

  it("batchDelete sends transaction_id as a query param", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ successful: ["id_1", "id_2"], failed: [] });

    await client.batchDelete("users", ["id_1", "id_2"], undefined, {
      transactionId: "tx_123",
    });

    const [url, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("DELETE");
    const parsed = new URL(url as string);
    expect(parsed.pathname).toBe("/api/batch/delete/users");
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
  });

  it("batch ops without transaction_id send no such query param (additive)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ successful: ["id_1"], failed: [] });

    // Legacy call sites: no options object at all.
    await client.batchUpdate("users", [{ id: "id_1", data: { name: "B" } }]);

    const [url] = mockFetch.mock.calls[1];
    const parsed = new URL(url as string);
    expect(parsed.searchParams.get("transaction_id")).toBeNull();
    expect(parsed.search).toBe("");
  });
});

// ============================================================================
// KV Store Tests
// ============================================================================

describe("EkoDBClient KV store", () => {
  it("sets KV value", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ success: true });

    await expect(
      client.kvSet("my_key", { data: "value" }),
    ).resolves.not.toThrow();
  });

  it("gets KV value", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ value: { data: "stored_value" } });

    const result = await client.kvGet("my_key");

    expect(result).toEqual({ data: "stored_value" });
  });

  it("preserves colons in KV paths while escaping path separators", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ value: { data: "stored_value" } });

    await client.kvGet("session:user/123");

    expect(mockFetch.mock.calls[1][0]).toBe(
      "http://localhost:8080/api/kv/get/session:user%2F123",
    );
  });

  it("deletes KV value", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ deleted: true });

    await expect(client.kvDelete("my_key")).resolves.not.toThrow();
  });

  it("clears KV store", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ message: "success" });

    await expect(client.kvClear()).resolves.not.toThrow();
  });

  it("checks KV exists", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ value: "something" });

    const result = await client.kvExists("my_key");

    expect(result).toBe(true);
  });

  it("returns false when KV lookup returns 404", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(404, "Not found");

    await expect(client.kvExists("missing_key")).resolves.toBe(false);
  });

  it("propagates non-404 KV lookup failures", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(500, "Internal server error");

    await expect(client.kvExists("my_key")).rejects.toThrow("status 500");
  });

  it("does not mistake a non-404 body mentioning status 404 for a 404", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(500, "upstream request failed with status 404");

    await expect(client.kvExists("my_key")).rejects.toThrow("status 500");
  });
});

// ============================================================================
// Transaction Tests
// ============================================================================

describe("EkoDBClient transactions", () => {
  it("begins transaction", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ transaction_id: "tx_123456" });

    const txId = await client.beginTransaction();

    expect(txId).toBe("tx_123456");
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    expect(JSON.parse(calls[1][1]?.body as string)).toEqual({});
  });

  it("sends an explicitly selected transaction isolation level", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ transaction_id: "tx_serializable" });

    const txId = await client.beginTransaction("Serializable");

    expect(txId).toBe("tx_serializable");
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    expect(JSON.parse(calls[1][1]?.body as string)).toEqual({
      isolation_level: "Serializable",
    });
  });

  it("commits transaction", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "committed" });

    await expect(client.commitTransaction("tx_123")).resolves.not.toThrow();
  });

  it("rolls back transaction", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "rolled_back" });

    await expect(client.rollbackTransaction("tx_123")).resolves.not.toThrow();
  });
});

// ============================================================================
// Transaction Error Tests (#406)
// ============================================================================

describe("EkoDBClient transaction errors", () => {
  function createRetryingClient(maxRetries: number): EkoDBClient {
    return new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.Json,
      shouldRetry: true,
      maxRetries,
    });
  }

  function mockTransactionFailure(status: number, body: string): void {
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status,
      json: async () => JSON.parse(body),
      text: async () => body,
      headers: new Headers({ "content-type": "application/json" }),
    });
  }

  function transactionCalls(): string[] {
    return mockFetch.mock.calls
      .map(([url]) => new URL(url as string).pathname)
      .filter((path) => path.startsWith("/api/transactions"));
  }

  function tokenCalls(): string[] {
    return mockFetch.mock.calls
      .map(([url]) => new URL(url as string).pathname)
      .filter((path) => path === "/api/auth/token");
  }

  it("throws a 409 commit as a retryable EkoDBApiError after one send", async () => {
    const client = createRetryingClient(3);
    const body = JSON.stringify({
      error: "write conflict on users/1",
      transaction_id: "tx-1",
      retryable: true,
    });
    mockTokenResponse();
    mockTransactionFailure(409, body);
    // A second answer is queued so that a re-send would succeed instead of
    // failing loudly: the assertions below must catch it.
    mockJsonResponse({ status: "committed" });

    const error = await client
      .commitTransaction("tx-1")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(409);
    expect((error as EkoDBApiError).message).toBe("write conflict on users/1");
    expect((error as EkoDBApiError).retryable).toBe(true);
    expect((error as EkoDBApiError).body).toBe(body);
    // Retries are enabled, and the commit is still sent exactly once.
    expect(transactionCalls()).toEqual(["/api/transactions/tx-1/commit"]);
  });

  it("does not retry a commit the server marked not retryable", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(
      400,
      JSON.stringify({
        error: "unique constraint violated",
        transaction_id: "tx-2",
        retryable: false,
      }),
    );

    const error = await client
      .commitTransaction("tx-2")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(400);
    expect((error as EkoDBApiError).message).toBe("unique constraint violated");
    expect((error as EkoDBApiError).retryable).toBe(false);
    expect(transactionCalls()).toEqual(["/api/transactions/tx-2/commit"]);
  });

  it("does not re-send a 503, whatever its flag", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(
      503,
      JSON.stringify({
        error: "at capacity",
        transaction_id: "tx-3",
        retryable: false,
      }),
    );

    const error = await client
      .commitTransaction("tx-3")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect((error as EkoDBApiError).status).toBe(503);
    expect((error as EkoDBApiError).retryable).toBe(false);
    expect(transactionCalls()).toEqual(["/api/transactions/tx-3/commit"]);
  });

  it("does not re-send a shutdown 503 the server marked retryable", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(
      503,
      JSON.stringify({
        error: "shutting down",
        transaction_id: "tx-5",
        retryable: true,
      }),
    );
    mockJsonResponse({ status: "committed" });

    const error = await client
      .commitTransaction("tx-5")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect((error as EkoDBApiError).status).toBe(503);
    expect((error as EkoDBApiError).retryable).toBe(true);
    expect(transactionCalls()).toEqual(["/api/transactions/tx-5/commit"]);
  });

  it("does not re-send a commit after a network error", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockFetch.mockRejectedValueOnce(new TypeError("fetch failed"));
    mockJsonResponse({ status: "committed" });

    await expect(client.commitTransaction("tx-6")).rejects.toThrow(
      "fetch failed",
    );
    expect(transactionCalls()).toEqual(["/api/transactions/tx-6/commit"]);
  });

  it("falls back to the raw text for a non-JSON error body", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 502,
      json: async () => {
        throw new SyntaxError("Unexpected token");
      },
      text: async () => "upstream connect error",
      headers: new Headers({ "content-type": "text/plain" }),
    });

    const error = await client
      .commitTransaction("tx-4")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(502);
    expect((error as EkoDBApiError).message).toBe("upstream connect error");
    expect((error as EkoDBApiError).retryable).toBe(false);
    expect(transactionCalls()).toEqual(["/api/transactions/tx-4/commit"]);
  });

  it("maps every call on an existing transaction to the typed error", async () => {
    const client = createRetryingClient(3);
    const gone = JSON.stringify({
      error: "transaction tx-9 not found",
      transaction_id: "tx-9",
      retryable: false,
    });
    const calls: Array<() => Promise<unknown>> = [
      () => client.rollbackTransaction("tx-9"),
      () => client.createSavepoint("tx-9", "sp1"),
      () => client.rollbackToSavepoint("tx-9", "sp1"),
      () => client.releaseSavepoint("tx-9", "sp1"),
    ];
    mockTokenResponse();
    for (const call of calls) {
      mockTransactionFailure(404, gone);
      const error = await call()
        .then(() => undefined)
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect((error as EkoDBApiError).status).toBe(404);
      expect((error as EkoDBApiError).message).toBe(
        "transaction tx-9 not found",
      );
      expect((error as EkoDBApiError).retryable).toBe(false);
    }
    expect(transactionCalls()).toHaveLength(calls.length);
  });

  it("sends a commit answered 429 once as an EkoDBApiError", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({ error: "too many requests", retryable: true }),
      text: async () =>
        JSON.stringify({ error: "too many requests", retryable: true }),
      headers: new Headers({ "Retry-After": "0" }),
    });
    mockJsonResponse({ status: "committed" });

    const error = await client
      .commitTransaction("tx-7")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error).not.toBeInstanceOf(RateLimitError);
    expect((error as EkoDBApiError).status).toBe(429);
    expect((error as EkoDBApiError).message).toBe("too many requests");
    expect((error as EkoDBApiError).retryable).toBe(true);
    expect(transactionCalls()).toEqual(["/api/transactions/tx-7/commit"]);
  });

  it("reads a non-boolean retryable flag as false", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(
      409,
      JSON.stringify({
        error: "write conflict",
        transaction_id: "tx-8",
        retryable: "true",
      }),
    );

    const error = await client
      .commitTransaction("tx-8")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect((error as EkoDBApiError).status).toBe(409);
    expect((error as EkoDBApiError).message).toBe("write conflict");
    expect((error as EkoDBApiError).retryable).toBe(false);
  });

  it("reads a message-only body as the message, and error before message", async () => {
    for (const [body, want] of [
      [{ message: "only a message", retryable: true }, "only a message"],
      [{ error: "the error", message: "the message" }, "the error"],
    ] as const) {
      const client = createRetryingClient(3);
      mockTokenResponse();
      mockTransactionFailure(409, JSON.stringify(body));

      const error = await client
        .commitTransaction("tx-9")
        .then(() => undefined)
        .catch((e: unknown) => e);

      expect((error as EkoDBApiError).status).toBe(409);
      expect((error as EkoDBApiError).message).toBe(want);
    }
  });

  it("retries a begin answered 429 and returns the second answer", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({ error: "Rate limit exceeded" }),
      text: async () => "Rate limit exceeded",
      headers: new Headers({ "Retry-After": "0" }),
    });
    mockJsonResponse({ transaction_id: "tx-new" });

    await expect(client.beginTransaction()).resolves.toBe("tx-new");
    // A refused begin started no transaction, so it is sent again.
    expect(transactionCalls()).toEqual([
      "/api/transactions",
      "/api/transactions",
    ]);
  });

  it("rejects a begin throttled past its retries with RateLimitError", async () => {
    const client = createRetryingClient(1);
    mockTokenResponse();
    for (let i = 0; i < 2; i++) {
      mockFetch.mockResolvedValueOnce({
        ok: false,
        status: 429,
        json: async () => ({ error: "Rate limit exceeded" }),
        text: async () => "Rate limit exceeded",
        headers: new Headers({ "Retry-After": "0" }),
      });
    }

    const error = await client
      .beginTransaction()
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(RateLimitError);
    expect((error as RateLimitError).retryAfterSecs).toBe(0);
    // The first send plus the one retry.
    expect(transactionCalls()).toEqual([
      "/api/transactions",
      "/api/transactions",
    ]);
  });

  it("retries a status read answered 429", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({ error: "Rate limit exceeded" }),
      text: async () => "Rate limit exceeded",
      headers: new Headers({ "Retry-After": "0" }),
    });
    mockJsonResponse({ state: "Active", operations_count: 2 });

    await expect(client.getTransactionStatus("tx-10")).resolves.toEqual({
      state: "Active",
      operations_count: 2,
    });
    expect(transactionCalls()).toEqual([
      "/api/transactions/tx-10",
      "/api/transactions/tx-10",
    ]);
  });

  it("refreshes the token once on a 401 commit and sends it once more", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(401, JSON.stringify({ error: "token expired" }));
    mockTokenResponse();
    mockJsonResponse({ status: "committed" });

    await expect(client.commitTransaction("tx-11")).resolves.toBeUndefined();

    expect(transactionCalls()).toEqual([
      "/api/transactions/tx-11/commit",
      "/api/transactions/tx-11/commit",
    ]);
    expect(tokenCalls()).toHaveLength(2);
  });

  it("stops after two sends when a commit is answered 401 twice", async () => {
    const client = createRetryingClient(3);
    mockTokenResponse();
    mockTransactionFailure(401, JSON.stringify({ error: "token expired" }));
    mockTokenResponse();
    mockTransactionFailure(401, JSON.stringify({ error: "token expired" }));
    // Queued so that a third send or refresh would be visible below.
    mockTokenResponse();
    mockJsonResponse({ status: "committed" });

    const error = await client
      .commitTransaction("tx-12")
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(401);
    expect(transactionCalls()).toEqual([
      "/api/transactions/tx-12/commit",
      "/api/transactions/tx-12/commit",
    ]);
    expect(tokenCalls()).toHaveLength(2);
  });

  it("leaves retryable false on errors from other routes", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(409, "conflict");

    const error = await client
      .insert("users", { name: "Test" })
      .then(() => undefined)
      .catch((e: unknown) => e);

    expect((error as EkoDBApiError).retryable).toBe(false);
  });
});

// ============================================================================
// Collection Management Tests
// ============================================================================

describe("EkoDBClient collections", () => {
  it("lists collections", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ collections: ["users", "posts", "comments"] });

    const result = await client.listCollections();

    expect(result).toContain("users");
    expect(result).toHaveLength(3);
  });

  it("lists user collections (excludes internal)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ collections: ["users", "posts"] });

    const result = await client.listUserCollections();

    expect(result).toEqual(["users", "posts"]);
  });

  it("deletes collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "deleted" });

    await expect(
      client.deleteCollection("test_collection"),
    ).resolves.not.toThrow();
  });
});

// ============================================================================
// Restore Operations Tests
// ============================================================================

describe("EkoDBClient restore operations", () => {
  it("restores deleted record", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "success", restored: true });

    await expect(client.restoreRecord("users", "record_123")).resolves.toBe(
      true,
    );
  });

  it("returns false when the server did not restore the record", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "success", restored: false });

    await expect(client.restoreRecord("users", "missing")).resolves.toBe(false);
  });

  it("returns the restored collection count", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "success", cleared_count: 5 });

    await expect(client.restoreCollection("users")).resolves.toEqual({
      clearedCount: 5,
      // Deprecated alias, kept for one release: the same tombstone count.
      recordsRestored: 5,
    });
  });

  it("reports both restore counts from their own server fields", async () => {
    const client = createTestClient();

    mockTokenResponse();
    // A tombstone can be cleared while its record's data is gone.
    mockJsonResponse({
      status: "success",
      cleared_count: 5,
      records_restored: 3,
    });

    await expect(client.restoreCollectionCounts("users")).resolves.toEqual({
      clearedCount: 5,
      recordsRestored: 3,
    });
  });

  it("leaves recordsRestored null when the server does not send it", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "success", cleared_count: 5 });

    await expect(client.restoreCollectionCounts("users")).resolves.toEqual({
      clearedCount: 5,
      recordsRestored: null,
    });
  });
});

// ============================================================================
// Search Tests
// ============================================================================

describe("EkoDBClient search", () => {
  it("performs search", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      results: [
        { id: "doc_1", score: 0.95 },
        { id: "doc_2", score: 0.85 },
      ],
      total: 2,
    });

    const result = await client.search("documents", { query: "test" });

    expect(result.results).toHaveLength(2);
    expect(result.total).toBe(2);
  });

  // Note: textSearch and hybridSearch require specific mock setup - covered by integration tests

  it("builds a vector search query with a metadata filter", () => {
    const filter = {
      type: "Condition",
      content: { field: "category", operator: "Eq", value: "ml" },
    };
    const query = new SearchQueryBuilder("test")
      .vector([0.1, 0.2, 0.3])
      .filters(filter)
      .build();

    expect(query.filters).toEqual(filter);
    expect(query.vector).toEqual([0.1, 0.2, 0.3]);
  });

  it("omits filters when not set", () => {
    const query = new SearchQueryBuilder("test").build();
    expect(query.filters).toBeUndefined();
  });
});

// ============================================================================
// KV Batch Operations Tests
// ============================================================================

describe("EkoDBClient KV batch operations", () => {
  it("batch gets multiple keys", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      { data: "value1" },
      { data: "value2" },
      { data: "value3" },
    ]);

    const keys = ["key1", "key2", "key3"];
    const results = await client.kvBatchGet(keys);

    expect(results).toHaveLength(3);
    expect(results[0]).toEqual({ data: "value1" });
    expect(results[1]).toEqual({ data: "value2" });
    expect(results[2]).toEqual({ data: "value3" });
  });

  it("batch sets multiple keys", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      ["key1", true],
      ["key2", true],
      ["key3", true],
    ]);

    const entries = [
      { key: "key1", value: { data: "value1" } },
      { key: "key2", value: { data: "value2" } },
      { key: "key3", value: { data: "value3" } },
    ];
    const results = await client.kvBatchSet(entries);

    expect(results).toHaveLength(3);
    expect(results[0]).toEqual(["key1", true]);
    expect(results[1]).toEqual(["key2", true]);
    expect(results[2]).toEqual(["key3", true]);
  });

  it("batch sets with TTL", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      ["key1", true],
      ["key2", true],
    ]);

    const entries = [
      { key: "key1", value: { data: "value1" }, ttl: 3600 },
      { key: "key2", value: { data: "value2" }, ttl: 3600 },
    ];
    const results = await client.kvBatchSet(entries);

    expect(results).toHaveLength(2);
    expect(results[0][1]).toBe(true);
    expect(results[1][1]).toBe(true);
  });

  it("batch deletes multiple keys", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      ["key1", true],
      ["key2", true],
      ["key3", false],
    ]);

    const keys = ["key1", "key2", "key3"];
    const results = await client.kvBatchDelete(keys);

    expect(results).toHaveLength(3);
    expect(results[0]).toEqual(["key1", true]);
    expect(results[1]).toEqual(["key2", true]);
    expect(results[2]).toEqual(["key3", false]);
  });

  it("handles empty batch get", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([]);

    const results = await client.kvBatchGet([]);

    expect(results).toHaveLength(0);
  });

  it("handles partial batch set failures", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      ["key1", true],
      ["key2", false],
      ["key3", true],
    ]);

    const entries = [
      { key: "key1", value: { data: "value1" } },
      { key: "key2", value: { data: "value2" } },
      { key: "key3", value: { data: "value3" } },
    ];
    const results = await client.kvBatchSet(entries);

    expect(results[0][1]).toBe(true);
    expect(results[1][1]).toBe(false);
    expect(results[2][1]).toBe(true);
  });
});

// ============================================================================
// Chat Tests
// ============================================================================

describe("EkoDBClient chat", () => {
  it("creates chat session", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      chat_id: "chat_123",
      message_id: "msg_001",
      responses: ["Hello!"],
    });

    const result = await client.createChatSession({
      collections: [{ collection_name: "documents" }],
      llm_provider: "openai",
      llm_model: "gpt-4",
    });

    expect(result).toHaveProperty("chat_id", "chat_123");
  });

  it("sends chat message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      chat_id: "chat_123",
      message_id: "msg_002",
      responses: ["Here is my response."],
    });

    const request = { message: "What is the answer?" };
    const result = await client.chatMessage("chat_123", request);

    expect(result).toHaveProperty("message_id");
  });

  it("lists chat sessions", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      sessions: [
        { id: "chat_1", created_at: "2024-01-01T00:00:00Z" },
        { id: "chat_2", created_at: "2024-01-02T00:00:00Z" },
      ],
      total: 2,
    });

    const result = await client.listChatSessions();

    expect(result.sessions).toHaveLength(2);
  });

  it("gets chat session", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      id: "chat_123",
      created_at: "2024-01-01T00:00:00Z",
      messages: [],
    });

    const result = await client.getChatSession("chat_123");

    expect(result).toHaveProperty("id", "chat_123");
  });

  it("deletes chat session", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "deleted" });

    await expect(client.deleteChatSession("chat_123")).resolves.not.toThrow();
  });

  it("compacts chat history", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      folded: 12,
      kept_recent: 8,
      summary_chars: 1024,
      summary_message_id: "msg_summary_001",
      already_compact: false,
    });

    const result = await client.compactChat("chat_123", 8);

    expect(result).toHaveProperty("folded", 12);
    expect(result).toHaveProperty("kept_recent", 8);
    expect(result).toHaveProperty("summary_message_id", "msg_summary_001");
    expect(result).toHaveProperty("already_compact", false);

    const [, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("POST");
    expect(JSON.parse(init.body as string)).toEqual({ keep_recent: 8 });
  });

  it("compacts chat history without keepRecent", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      folded: 0,
      kept_recent: 0,
      summary_chars: 0,
      summary_message_id: null,
      already_compact: true,
    });

    const result = await client.compactChat("chat_123");

    expect(result.already_compact).toBe(true);
    expect(result.summary_message_id).toBeNull();

    const [, init] = mockFetch.mock.calls[1];
    expect(JSON.parse(init.body as string)).toEqual({});
  });
});

// ============================================================================
// Error Handling Tests
// ============================================================================

describe("EkoDBClient error handling", () => {
  it("handles server error", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(500, "Internal Server Error");

    await expect(client.insert("users", { name: "Test" })).rejects.toThrow();
  });

  it("handles rate limit error", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({ error: "Rate limit exceeded" }),
      text: async () => "Rate limit exceeded",
      headers: new Headers({
        "Retry-After": "60",
      }),
    });

    await expect(client.insert("users", { name: "Test" })).rejects.toThrow();
  });

  it.each([404, 409, 500])(
    "throws EkoDBApiError carrying status %i and the body",
    async (status) => {
      const client = createTestClient();

      mockTokenResponse();
      mockErrorResponse(status, `answer ${status}`);

      const error = await client
        .insert("users", { name: "Test" })
        .then(() => undefined)
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect(error).not.toBeInstanceOf(RateLimitError);
      expect((error as EkoDBApiError).status).toBe(status);
      expect((error as EkoDBApiError).body).toBe(`answer ${status}`);
      // The message keeps its existing text, so callers matching on it still work.
      expect((error as Error).message).toBe(
        `Request failed with status ${status}: answer ${status}`,
      );
    },
  );

  it("throws RateLimitError as an EkoDBApiError with status 429", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 429,
      json: async () => ({ error: "Rate limit exceeded" }),
      text: async () => "Rate limit exceeded",
      headers: new Headers({ "Retry-After": "42" }),
    });

    const error = await client
      .insert("users", { name: "Test" })
      .then(() => undefined)
      .catch((e: unknown) => e);
    expect(error).toBeInstanceOf(RateLimitError);
    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as RateLimitError).status).toBe(429);
    expect((error as RateLimitError).retryAfterSecs).toBe(42);
  });

  it("throws a refused token exchange as EkoDBApiError with its status", async () => {
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 401,
      json: async () => ({ error: "Invalid API key" }),
      text: async () => JSON.stringify({ error: "Invalid API key" }),
      headers: new Headers(),
    });

    const client = createTestClient();

    const error = await client
      .insert("users", { name: "Test" })
      .then(() => undefined)
      .catch((e: unknown) => e);
    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(401);
    expect((error as EkoDBApiError).body).toBe('{"error":"Invalid API key"}');
    // The message is still the server's error text.
    expect((error as Error).message).toBe("Invalid API key");
  });

  it.each(["rawCompletionStream", "rawCompletionStreamWithProgress"] as const)(
    "throws a refused %s answer as EkoDBApiError with its status",
    async (method) => {
      const client = createTestClient();
      mockTokenResponse();
      mockErrorResponse(503, "model unavailable");

      const call =
        method === "rawCompletionStream"
          ? client.rawCompletionStream({ system_prompt: "s", message: "m" })
          : client.rawCompletionStreamWithProgress(
              { system_prompt: "s", message: "m" },
              () => {},
            );
      const error = await call.then(() => undefined).catch((e: unknown) => e);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect((error as EkoDBApiError).status).toBe(503);
      expect((error as EkoDBApiError).body).toBe("model unavailable");
      expect((error as Error).message).toBe(
        "SSE raw completion failed (503): model unavailable",
      );
    },
  );
});

// Note: Rate limit info tests require actual HTTP response headers
// which are handled differently in the real client vs mocks
// Covered by integration tests

// ============================================================================
// Additional Missing Method Tests - Added Jan 4, 2026
// ============================================================================

// Note: findAll/findAllWithLimit use WebSocket, not HTTP - covered by integration tests

describe("EkoDBClient batchUpdate", () => {
  it("batch updates records", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      successful: ["id_1", "id_2"],
      failed: [],
    });

    const updates = [
      { id: "id_1", data: { name: "Updated 1" } },
      { id: "id_2", data: { name: "Updated 2" } },
    ];
    const result = await client.batchUpdate("users", updates);

    expect(result.successful).toHaveLength(2);
  });
});

describe("EkoDBClient collection management", () => {
  it("creates collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "created" });

    await expect(
      client.createCollection("new_collection", { fields: {} }),
    ).resolves.not.toThrow();
  });

  // A schema written by hand, without the builder, still reaches the server
  // in exact case, and an unknown name is refused before any request.
  it.each(VALID_FIELD_TYPES.map((name) => [name]))(
    "creates a raw-schema %s field in exact case for exact, lower and upper case input",
    async (name) => {
      for (const input of [name, name.toLowerCase(), name.toUpperCase()]) {
        mockFetch.mockClear();
        const client = createTestClient();
        mockTokenResponse();
        mockJsonResponse({ status: "created" });
        const schema = { fields: { f: { field_type: input, required: true } } };

        await client.createCollection("users", schema);

        const [, init] = mockFetch.mock.calls[1];
        const sent = JSON.parse(init.body as string);
        expect(sent.fields.f).toEqual({ field_type: name, required: true });
        expect(schema.fields.f.field_type).toBe(input);
      }
    },
  );

  it.each(["", "str", "Strings", "Text", " String"])(
    "refuses a raw-schema field of unknown type %j before any request",
    async (name) => {
      mockFetch.mockClear();
      const client = createTestClient();

      await expect(
        client.createCollection("users", {
          fields: { bad: { field_type: name } },
        }),
      ).rejects.toThrow(/Field "bad": Unknown field type/);
      expect(mockFetch).not.toHaveBeenCalled();
    },
  );

  it("passes an array fields property through unchanged", async () => {
    mockFetch.mockClear();
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "created" });

    await client.createCollection("users", {
      fields: [] as unknown as Record<string, never>,
    });

    const [, init] = mockFetch.mock.calls[1];
    expect(JSON.parse(init.body as string).fields).toEqual([]);
  });

  it("gets collection metadata", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      collection: { fields: { name: { field_type: "String" } } },
    });

    const result = await client.getCollection("users");

    expect(result).toBeDefined();
  });

  // Note: getSchema requires specific response format - covered by integration tests

  it("sends a top-level constraints key, never fields, to PUT /api/schemas/:collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "updated" });

    await client.updateSchemaConstraints("users", {
      email: { unique: true, required: true },
    });

    const [url, init] = mockFetch.mock.calls[1];
    expect(url).toBe("http://localhost:8080/api/schemas/users");
    expect(init.method).toBe("PUT");
    const body = JSON.parse(init.body as string);
    expect(body).toHaveProperty("constraints");
    expect(body.fields).toBeUndefined();
    expect(body).toEqual({
      constraints: { email: { unique: true, required: true } },
    });
  });

  it("omits unset SchemaConstraintUpdate attributes from the outgoing body", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "updated" });

    await client.updateSchemaConstraints("orders", {
      total: { min: 0 },
    });

    const [, init] = mockFetch.mock.calls[1];
    const body = JSON.parse(init.body as string);
    const fieldUpdate = body.constraints.total;
    expect(fieldUpdate).toEqual({ min: 0 });
    expect(fieldUpdate).not.toHaveProperty("max");
    expect(fieldUpdate).not.toHaveProperty("field_type");
    expect(fieldUpdate).not.toHaveProperty("default");
    expect(fieldUpdate).not.toHaveProperty("unique");
    expect(fieldUpdate).not.toHaveProperty("required");
    expect(fieldUpdate).not.toHaveProperty("enums");
    expect(fieldUpdate).not.toHaveProperty("regex");
  });

  // The server compares a constraint update's field_type in exact case, so the
  // client sends the exact name for any casing and refuses an unknown name.
  it.each(VALID_FIELD_TYPES.map((name) => [name]))(
    "sends %s in exact case for exact, lower and upper case input",
    async (name) => {
      for (const input of [name, name.toLowerCase(), name.toUpperCase()]) {
        mockFetch.mockClear();
        const client = createTestClient();
        mockTokenResponse();
        mockJsonResponse({ status: "updated" });
        const update = { field_type: input, required: true };

        await client.updateSchemaConstraints("users", { f: update });

        const [, init] = mockFetch.mock.calls[1];
        expect(JSON.parse(init.body as string).constraints.f.field_type).toBe(
          name,
        );
        expect(update.field_type).toBe(input);
      }
    },
  );

  it.each(["", "str", "Strings", "Text", " String"])(
    "refuses the unknown field type %j before any request",
    async (name) => {
      mockFetch.mockClear();
      const client = createTestClient();

      await expect(
        client.updateSchemaConstraints("users", {
          bad: { field_type: name },
        }),
      ).rejects.toThrow(/Field "bad": Unknown field type/);
      expect(mockFetch).not.toHaveBeenCalled();
    },
  );
});

describe("EkoDBClient KV advanced", () => {
  it("queries KV by pattern", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([
      { key: "config:app", value: "value1" },
      { key: "config:db", value: "value2" },
    ]);

    const result = await client.kvFind({ pattern: "config:*" });

    expect(result).toHaveLength(2);
  });
});

describe("EkoDBClient scripts advanced", () => {
  it("saves script", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "func_123", label: "my_function" });

    const script = {
      label: "my_function",
      name: "my_function",
      parameters: {
        query: { required: true, param_type: "string" },
      },
      functions: [],
    };
    const result = await client.saveFunction(script);

    expect(result).toBeDefined();
    const request = mockFetch.mock.calls[1][1] as RequestInit;
    const body = JSON.parse(request.body as string);
    expect(body.parameters.query).toEqual({ required: true });
    expect(script.parameters.query.param_type).toBe("string");
  });

  it("gets script by ID", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "func_123", label: "my_function" });

    const result = await client.getFunction("func_123");

    expect(result).toBeDefined();
  });

  it("updates script", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "func_123", label: "updated_function" });

    const script = {
      label: "updated_function",
      name: "updated_function",
      parameters: {},
      functions: [],
    };
    await expect(
      client.updateFunction("func_123", script),
    ).resolves.not.toThrow();
  });

  it("preserves unknown function data across get and update transport", async () => {
    const client = createTestClient();
    const futureFunction = {
      label: "future_contract",
      name: "Future contract",
      parameters: {},
      functions: [
        { type: "FindAll", collection: "items", future_field: true },
        { type: "FutureStage", future_value: { nested: true } },
      ],
      transaction_config: {
        enabled: true,
        auto_rollback: true,
        isolation_level: "Serializable",
      },
    };

    mockTokenResponse();
    mockJsonResponse(futureFunction);
    const decoded = await client.getFunction("func_123");

    mockJsonResponse(null);
    await client.updateFunction("func_123", decoded);

    const [url, init] = mockFetch.mock.calls[2];
    expect(url).toBe("http://localhost:8080/api/functions/func_123");
    expect(init.method).toBe("PUT");
    expect(JSON.parse(init.body as string)).toEqual(futureFunction);
  });
});

describe("EkoDBClient chat advanced", () => {
  it("gets chat session messages", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      messages: [
        { id: "msg_1", role: "user", content: "Hello" },
        { id: "msg_2", role: "assistant", content: "Hi" },
      ],
    });

    const result = await client.getChatSessionMessages("chat_123");

    expect(result).toBeDefined();
  });

  it("updates chat session", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "chat_123", updated: true });

    await expect(
      client.updateChatSession("chat_123", { system_prompt: "New prompt" }),
    ).resolves.not.toThrow();
  });

  it("branches chat session", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ chat_id: "chat_456", branched_from: "chat_123" });

    const result = await client.branchChatSession({
      collections: [{ collection_name: "documents" }],
      llm_provider: "openai",
    });

    expect(result).toBeDefined();
  });

  it("merges chat sessions", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ chat_id: "chat_123", merged: true });

    const result = await client.mergeChatSessions({
      source_chat_ids: ["chat_456"],
      target_chat_id: "chat_123",
      merge_strategy: "Interleaved" as any,
    });

    expect(result).toBeDefined();
  });

  it("deletes chat message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ deleted: true });

    await expect(
      client.deleteChatMessage("chat_123", "msg_001"),
    ).resolves.not.toThrow();
  });

  it("updates chat message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ message_id: "msg_001", updated: true });

    await expect(
      client.updateChatMessage("chat_123", "msg_001", "Updated content"),
    ).resolves.not.toThrow();
  });

  it("regenerates chat message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ message_id: "msg_002", content: "Regenerated" });

    const result = await client.regenerateMessage("chat_123", "msg_001");

    expect(result).toBeDefined();
  });

  it("toggles forgotten message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ message_id: "msg_001", forgotten: true });

    await expect(
      client.toggleForgottenMessage("chat_123", "msg_001", true),
    ).resolves.not.toThrow();
  });
});

describe("EkoDBClient transaction status", () => {
  it("gets transaction status", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ state: "Active", operations_count: 2 });

    const result = await client.getTransactionStatus("tx_123");

    expect(result).toEqual({ state: "Active", operations_count: 2 });
  });
});

describe("bypass_ripple on the transactional read path", () => {
  it("findById sends bypass_ripple AND transaction_id together (query params)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123", name: "Alice" });

    await client.findById("users", "user_123", {
      bypassRipple: true,
      transactionId: "tx_123",
    });

    const [url, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("GET");
    const parsed = new URL(url as string);
    expect(parsed.searchParams.get("bypass_ripple")).toBe("true");
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
  });

  it("findById sends bypass_ripple=false explicitly alongside transaction_id", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123", name: "Alice" });

    await client.findById("users", "user_123", {
      bypassRipple: false,
      transactionId: "tx_123",
    });

    const [url] = mockFetch.mock.calls[1];
    const parsed = new URL(url as string);
    expect(parsed.searchParams.get("bypass_ripple")).toBe("false");
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
  });

  it("find sends bypass_ripple AND transaction_id together as query params", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([{ id: "user_1", name: "Alice" }]);

    await client.find(
      "users",
      { limit: 10 },
      { bypassRipple: true, transactionId: "tx_123" },
    );

    const [url, init] = mockFetch.mock.calls[1];
    expect(init.method).toBe("POST");
    const parsed = new URL(url as string);
    // bypass_ripple is a query param (like every other method), not in the body.
    expect(parsed.searchParams.get("transaction_id")).toBe("tx_123");
    expect(parsed.searchParams.get("bypass_ripple")).toBe("true");
    const body = JSON.parse(init.body as string);
    expect(body.bypass_ripple).toBeUndefined();
    expect(body.limit).toBe(10);
  });

  it("find hoists bypass_ripple from the query object into the query string", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([]);

    // A query object carrying bypass_ripple, as QueryBuilder.bypassRipple() builds.
    await client.find("users", { limit: 5, bypass_ripple: true } as any);

    const [url, init] = mockFetch.mock.calls[1];
    const parsed = new URL(url as string);
    // Hoisted to the query string, removed from the body.
    expect(parsed.searchParams.get("bypass_ripple")).toBe("true");
    const body = JSON.parse(init.body as string);
    expect(body.bypass_ripple).toBeUndefined();
    expect(body.limit).toBe(5);
  });
});

// ============================================================================
// Convenience Methods Tests
// ============================================================================

describe("Convenience methods", () => {
  describe("upsert", () => {
    it("inserts when record not found", async () => {
      mockTokenResponse();
      // Preflight lookup does not find the caller-supplied ID.
      mockErrorResponse(404, "Not found");
      // Mock insert succeeding
      mockJsonResponse({ id: "user123", name: "John Doe" });

      const client = createTestClient();
      await client.init();

      const record = {
        id: "different-id",
        name: "John Doe",
      };
      const result = await client.upsert("users", "user123", record);
      expect(result).toEqual({ id: "user123", name: "John Doe" });
      expect(record.id).toBe("different-id");
      expect(mockFetch.mock.calls[1][0]).toBe(
        "http://localhost:8080/api/find/users/user123",
      );
      expect(mockFetch.mock.calls[2][0]).toBe(
        "http://localhost:8080/api/insert/users",
      );
      const insertRequest = mockFetch.mock.calls[2][1] as RequestInit;
      expect(JSON.parse(insertRequest.body as string)).toEqual({
        id: "user123",
        name: "John Doe",
      });
    });

    it("updates when record exists", async () => {
      mockTokenResponse();
      // Preflight lookup proves the caller-supplied ID exists.
      mockJsonResponse({ id: "user123", name: "John Doe" });
      mockJsonResponse({ id: "user123", name: "John Doe Updated" });

      const client = createTestClient();
      await client.init();

      const result = await client.upsert("users", "user123", {
        name: "John Doe Updated",
      });
      expect(result).toEqual({ id: "user123", name: "John Doe Updated" });
      expect(mockFetch.mock.calls[1][0]).toBe(
        "http://localhost:8080/api/find/users/user123",
      );
      expect(mockFetch.mock.calls[2][0]).toBe(
        "http://localhost:8080/api/update/users/user123",
      );
    });

    it("throws on non-404 errors", async () => {
      mockTokenResponse();
      // Preflight lookup fails with a server error.
      mockErrorResponse(500, "Internal server error");

      const client = createTestClient();
      await client.init();

      await expect(
        client.upsert("users", "user123", { name: "John Doe" }),
      ).rejects.toThrow();
    });
  });

  describe("findOne", () => {
    it("returns record when found", async () => {
      mockTokenResponse();
      mockJsonResponse([
        { id: "user123", email: "test@example.com", name: "John" },
      ]);

      const client = createTestClient();
      await client.init();

      const result = await client.findOne("users", "email", "test@example.com");
      expect(result).toEqual({
        id: "user123",
        email: "test@example.com",
        name: "John",
      });
    });

    it("returns null when not found", async () => {
      mockTokenResponse();
      mockJsonResponse([]);

      const client = createTestClient();
      await client.init();

      const result = await client.findOne(
        "users",
        "email",
        "notfound@example.com",
      );
      expect(result).toBeNull();
    });
  });

  describe("exists", () => {
    it("returns true when record exists", async () => {
      mockTokenResponse();
      mockJsonResponse({ id: "user123", name: "John" });

      const client = createTestClient();
      await client.init();

      const result = await client.exists("users", "user123");
      expect(result).toBe(true);
    });

    it("returns false when record not found", async () => {
      mockTokenResponse();
      mockErrorResponse(404, "Not found");

      const client = createTestClient();
      await client.init();

      const result = await client.exists("users", "user123");
      expect(result).toBe(false);
    });

    it("throws on non-404 errors", async () => {
      mockTokenResponse();
      mockErrorResponse(500, "Internal server error");

      const client = createTestClient();
      await client.init();

      await expect(client.exists("users", "user123")).rejects.toThrow();
    });
  });

  describe("paginate", () => {
    it("calculates skip correctly for page 2", async () => {
      mockTokenResponse();
      mockJsonResponse([{ id: "user11", name: "User 11" }]);

      const client = createTestClient();
      await client.init();

      const result = await client.paginate("users", 2, 10);
      expect(result).toHaveLength(1);
      expect(result[0]).toEqual({ id: "user11", name: "User 11" });
    });

    it("skips zero records for page 1", async () => {
      mockTokenResponse();
      mockJsonResponse([{ id: "user1", name: "User 1" }]);

      const client = createTestClient();
      await client.init();

      const result = await client.paginate("users", 1, 10);
      expect(result).toHaveLength(1);
      expect(result[0]).toEqual({ id: "user1", name: "User 1" });
    });

    it("returns empty array when no records", async () => {
      mockTokenResponse();
      mockJsonResponse([]);

      const client = createTestClient();
      await client.init();

      const result = await client.paginate("users", 5, 10);
      expect(result).toHaveLength(0);
    });
  });
});

// ============================================================================
// executeTool Tests
// ============================================================================

describe("EkoDBClient executeTool", () => {
  it("executes tool successfully", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      success: true,
      result: { count: 42 },
    });

    const result = await client.executeTool("count_records", {
      collection: "users",
    });

    expect(result).toEqual({ count: 42 });
  });

  it("passes chat_id when provided", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      success: true,
      result: { value: "hello" },
    });

    const result = await client.executeTool(
      "kv_get",
      { key: "greeting" },
      "chat_456",
    );

    expect(result).toEqual({ value: "hello" });

    // Verify the request body included chat_id
    const lastCall = mockFetch.mock.calls[1];
    const body = JSON.parse(lastCall[1].body);
    expect(body.chat_id).toBe("chat_456");
    expect(body.tool).toBe("kv_get");
    expect(body.params).toEqual({ key: "greeting" });
  });

  it("throws on tool execution failure", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      success: false,
      error: "permission denied",
    });

    await expect(
      client.executeTool("delete_collection", { collection: "system" }),
    ).rejects.toThrow("permission denied");
  });

  it("returns null when server does not support endpoint", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(404, "Not Found");

    const result = await client.executeTool("count_records", {
      collection: "users",
    });

    expect(result).toBeNull();
  });
});

// ============================================================================
// Chat Models Tests
// ============================================================================

describe("EkoDBClient chat models", () => {
  it("gets all chat models", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      openai: ["gpt-4", "gpt-3.5-turbo"],
      anthropic: ["claude-3-opus", "claude-3-sonnet"],
      perplexity: ["llama-3.1-sonar-small"],
    });

    const result = await client.getChatModels();

    expect(result.openai).toHaveLength(2);
    expect(result.anthropic).toHaveLength(2);
    expect(result.perplexity).toHaveLength(1);
  });

  it("carries gemini and the per-provider status from the server", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      openai: [],
      anthropic: ["claude-sonnet-4-5"],
      perplexity: ["sonar"],
      gemini: ["gemini-2.5-flash"],
      providers: {
        anthropic: { status: "ok", verified: true, model_count: 1 },
        gemini: { status: "ok", verified: true, model_count: 1 },
        openai: {
          status: "auth_failed",
          verified: true,
          http_status: 401,
          message: "Failed to fetch OpenAI models: 401 Unauthorized",
        },
        perplexity: {
          status: "ok",
          verified: false,
          message: "static model list; key not verified",
        },
      },
    });

    const result: ChatModels = await client.getChatModels();

    expect(result.gemini).toEqual(["gemini-2.5-flash"]);
    expect(result.providers?.openai.status).toBe("auth_failed");
    expect(result.providers?.openai.http_status).toBe(401);
    expect(result.providers?.openai.verified).toBe(true);
    expect(result.providers?.perplexity.verified).toBe(false);
    expect(result.providers?.anthropic.model_count).toBe(1);
  });

  it("tolerates a server that predates gemini and providers", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ openai: ["gpt-4o"], anthropic: [], perplexity: [] });

    const result: ChatModels = await client.getChatModels();

    expect(result.openai).toEqual(["gpt-4o"]);
    expect(result.gemini).toBeUndefined();
    expect(result.providers).toBeUndefined();
  });

  it("gets models for specific provider", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse(["gpt-4", "gpt-3.5-turbo", "gpt-4-turbo"]);

    const result = await client.getChatModel("openai");

    expect(result).toHaveLength(3);
    expect(result).toContain("gpt-4");
  });

  it("gets specific chat message", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      id: "msg_123",
      role: "user",
      content: "Hello there",
      created_at: "2024-01-01T00:00:00Z",
    });

    const result = await client.getChatMessage("chat_123", "msg_123");

    expect(result).toHaveProperty("id", "msg_123");
    expect(result).toHaveProperty("content", "Hello there");
  });
});

// ============================================================================
// User Functions Tests
// ============================================================================

describe("EkoDBClient user functions", () => {
  it("saves user function", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "uf_123" });

    const userFunction = {
      label: "my_function",
      name: "My Function",
      parameters: {},
      functions: [],
    };
    const result = await client.saveUserFunction(userFunction);

    expect(result).toBe("uf_123");
  });

  it("gets user function by label", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      label: "my_function",
      name: "My Function",
      parameters: {},
      functions: [],
      id: "uf_123",
    });

    const result = await client.getUserFunction("my_function");

    expect(result).toHaveProperty("label", "my_function");
    expect(result).toHaveProperty("id", "uf_123");
  });

  it("lists user functions", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([
      { label: "func_1", name: "Function 1" },
      { label: "func_2", name: "Function 2" },
    ]);

    const result = await client.listUserFunctions();

    expect(result).toHaveLength(2);
    expect(result[0]).toHaveProperty("label", "func_1");
  });

  it("lists user functions filtered by tags", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([{ label: "func_1", name: "Function 1", tags: ["data"] }]);

    const result = await client.listUserFunctions(["data"]);

    expect(result).toHaveLength(1);
  });

  it("updates user function", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "updated" });

    const userFunction = {
      label: "my_function",
      name: "Updated Function",
      parameters: {},
      functions: [],
    };
    await expect(
      client.updateUserFunction("my_function", userFunction),
    ).resolves.not.toThrow();
  });

  it("deletes user function", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "deleted" });

    await expect(
      client.deleteUserFunction("my_function"),
    ).resolves.not.toThrow();
  });
});

// ============================================================================
// Collection Utility Tests
// ============================================================================

describe("EkoDBClient collection utilities", () => {
  it("collectionExists returns true for existing collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ collections: ["users", "posts", "comments"] });

    const result = await client.collectionExists("users");

    expect(result).toBe(true);
  });

  it("collectionExists returns false for non-existing collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ collections: ["users", "posts", "comments"] });

    const result = await client.collectionExists("nonexistent");

    expect(result).toBe(false);
  });

  it("collectionExists throws when the server answers an error (#491)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(500, "Server error");

    // A 5xx is not an absent collection: the caller must see the failure.
    await expect(client.collectionExists("users")).rejects.toThrow(/500/);
  });

  it("collectionExists throws when the server cannot be reached (#491)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockFetch.mockRejectedValueOnce(new TypeError("fetch failed"));

    await expect(client.collectionExists("users")).rejects.toThrow(
      "fetch failed",
    );
  });

  it("countDocuments returns a count above one page exactly", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ count: 2029 });

    const result = await client.countDocuments("users");

    expect(result).toBe(2029);
    expect(mockFetch).toHaveBeenCalledTimes(2);
    const [url, init] = mockFetch.mock.calls[1];
    expect(url).toBe("http://localhost:8080/api/count/users");
    expect(init.method).toBe("POST");
    expect(init.headers).toMatchObject({
      Authorization: "Bearer test-jwt-token",
      "Content-Type": "application/json",
      Accept: "application/json",
    });
    expect(JSON.parse(init.body)).toEqual({});
  });

  it("countDocuments sends a filter as the request body", async () => {
    const client = createTestClient();
    const filter: QueryExpression = {
      type: "Condition",
      content: { field: "status", operator: "Eq", value: "active" },
    };

    mockTokenResponse();
    mockJsonResponse({ count: 1500 });

    const result = await client.countDocuments("users", filter);

    expect(result).toBe(1500);
    const [url, init] = mockFetch.mock.calls[1];
    expect(url).toBe("http://localhost:8080/api/count/users");
    expect(JSON.parse(init.body)).toEqual({ filter });
  });

  it("countDocuments on a server without the route throws the version error", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockErrorResponse(404, "Not Found");

    const error = await client.countDocuments("users").catch((e) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error.status).toBe(404);
    expect(error.message).toBe(COUNT_UNSUPPORTED_MESSAGE);
    expect(error.message).toBe(
      "count requires ekoDB server 0.84.0 or later (POST /api/count is not available on this server)",
    );
    // The token exchange and the one count request: no find followed.
    expect(mockFetch).toHaveBeenCalledTimes(2);
    expect(mockFetch.mock.calls[1][0]).toBe(
      "http://localhost:8080/api/count/users",
    );
  });

  it("countDocuments throws a 403 as EkoDBApiError with the server's error", async () => {
    const client = createTestClient();
    const body = JSON.stringify({
      error: "No read permission for field salary",
    });

    mockTokenResponse();
    mockErrorResponse(403, body);

    const error = await client
      .countDocuments("users", {
        type: "Condition",
        content: { field: "salary", operator: "Gt", value: 100 },
      })
      .catch((e) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error.status).toBe(403);
    expect(error.body).toBe(body);
    expect(error.message).toContain("No read permission for field salary");
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("countDocuments passes a 400 through as itself, not the version error", async () => {
    const client = createTestClient();
    const body = JSON.stringify({ error: "Invalid filter structure in body" });

    mockTokenResponse();
    mockErrorResponse(400, body);

    const error = await client
      .countDocuments("users", {
        type: "Condition",
        content: { field: "salary", operator: "Gt", value: 100 },
      })
      .catch((e) => e);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error.status).toBe(400);
    expect(error.message).toContain("Invalid filter structure in body");
    expect(error.message).not.toContain("0.84.0");
  });

  it("countDocuments refuses a response without a non-negative integer count", async () => {
    for (const body of [
      {},
      { count: null },
      { count: "5" },
      { count: 2.5 },
      { count: -1 },
    ]) {
      const client = createTestClient();
      mockTokenResponse();
      mockJsonResponse(body);
      await expect(client.countDocuments("users")).rejects.toThrow(
        "count response has no non-negative integer count",
      );
    }

    // Control: an integer count is returned.
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ count: 7 });
    expect(await client.countDocuments("users")).toBe(7);
  });

  it("countDocuments path-escapes the collection name", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ count: 3 });

    const result = await client.countDocuments("team/a b");

    expect(result).toBe(3);
    expect(mockFetch.mock.calls[1][0]).toBe(
      "http://localhost:8080/api/count/team%2Fa%20b",
    );
  });
});

// ============================================================================
// Distinct Values Tests
// ============================================================================

describe("EkoDBClient distinctValues", () => {
  it("returns distinct values for a field", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      collection: "products",
      field: "category",
      values: ["books", "electronics", "food"],
      count: 3,
    });

    const result = await client.distinctValues("products", "category");

    expect(result.collection).toBe("products");
    expect(result.field).toBe("category");
    expect(result.count).toBe(3);
    expect(result.values).toHaveLength(3);
    expect(result.values).toContain("books");
  });

  it("sends filter in request body", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      collection: "orders",
      field: "status",
      values: ["active", "pending"],
      count: 2,
    });

    const filter = {
      type: "Condition",
      content: { field: "region", operator: "Eq", value: "us" },
    };
    const result = await client.distinctValues("orders", "status", { filter });

    expect(result.count).toBe(2);
    expect(result.values).toContain("active");
  });

  it("returns empty values for collection with no matching records", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      collection: "empty",
      field: "tag",
      values: [],
      count: 0,
    });

    const result = await client.distinctValues("empty", "tag");

    expect(result.count).toBe(0);
    expect(result.values).toHaveLength(0);
  });

  it("calls correct endpoint", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({
      collection: "users",
      field: "role",
      values: ["admin", "user"],
      count: 2,
    });

    await client.distinctValues("users", "role");

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1]; // calls[0] is token
    expect(dataCall[0]).toContain("/api/distinct/users/role");
    expect(dataCall[1]?.method).toBe("POST");
  });
});

// ============================================================================
// Raw Completion Tests
// ============================================================================

describe("EkoDBClient rawCompletion", () => {
  it("returns content from LLM response", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ content: "The answer is 42." });

    const result = await client.rawCompletion({
      system_prompt: "You are a helpful assistant.",
      message: "What is the answer?",
    });

    expect(result.content).toBe("The answer is 42.");
  });

  it("sends all fields in request body", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ content: "Response text." });

    await client.rawCompletion({
      system_prompt: "System.",
      message: "User.",
      provider: "openai",
      model: "gpt-4o",
      max_tokens: 512,
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1]; // calls[0] is token
    const body = JSON.parse(dataCall[1]?.body as string);
    expect(body.system_prompt).toBe("System.");
    expect(body.message).toBe("User.");
    expect(body.provider).toBe("openai");
    expect(body.model).toBe("gpt-4o");
    expect(body.max_tokens).toBe(512);
  });

  it("omits optional fields when not provided", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ content: "Response." });

    await client.rawCompletion({
      system_prompt: "System.",
      message: "User.",
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    const body = JSON.parse(dataCall[1]?.body as string);
    expect(body.provider).toBeUndefined();
    expect(body.model).toBeUndefined();
    expect(body.max_tokens).toBeUndefined();
  });

  it("calls correct endpoint with POST method", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ content: "Response." });

    await client.rawCompletion({
      system_prompt: "System.",
      message: "User.",
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/complete");
    expect(dataCall[1]?.method).toBe("POST");
  });
});

// ============================================================================
// rawCompletionStream (SSE) Tests
// ============================================================================

describe("EkoDBClient rawCompletionStream", () => {
  it("parses SSE done event and returns content", async () => {
    const client = createTestClient();

    mockTokenResponse();
    // SSE response with token chunks and a done event
    const sseBody = [
      'data: {"token":"Hello"}',
      'data: {"token":" world"}',
      'data: {"content":"Hello world","done":true}',
      "",
    ].join("\n");

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers(),
    });

    const result = await client.rawCompletionStream({
      system_prompt: "System.",
      message: "User.",
    });

    expect(result.content).toBe("Hello world");
  });

  it("accumulates tokens when no done event", async () => {
    const client = createTestClient();

    mockTokenResponse();
    const sseBody = [
      'data: {"token":"chunk1"}',
      'data: {"token":"chunk2"}',
      "",
    ].join("\n");

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers(),
    });

    const result = await client.rawCompletionStream({
      system_prompt: "System.",
      message: "User.",
    });

    expect(result.content).toBe("chunk1chunk2");
  });

  it("throws on SSE error event", async () => {
    const client = createTestClient();

    mockTokenResponse();
    const sseBody = 'data: {"error":"LLM timeout"}\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers(),
    });

    await expect(
      client.rawCompletionStream({
        system_prompt: "System.",
        message: "User.",
      }),
    ).rejects.toThrow("LLM timeout");
  });

  it("throws on non-200 HTTP response", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 401,
      text: async () => "Unauthorized",
      headers: new Headers(),
    });

    await expect(
      client.rawCompletionStream({
        system_prompt: "System.",
        message: "User.",
      }),
    ).rejects.toThrow("401");
  });

  it("calls the /stream endpoint", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => 'data: {"content":"ok"}\n',
      headers: new Headers(),
    });

    await client.rawCompletionStream({
      system_prompt: "System.",
      message: "User.",
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/complete/stream");
    expect(dataCall[1]?.headers?.Accept).toBe("text/event-stream");
  });
});

// ============================================================================
// Token Management Tests
// ============================================================================

describe("refreshToken", () => {
  it("fetches a new token", async () => {
    const client = createTestClient();

    // First token fetch (init)
    mockTokenResponse();
    mockJsonResponse({ status: "ok" });
    await client.health();

    // Refresh token
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ token: "new-jwt-token" }),
      headers: new Headers(),
    });
    await client.refreshToken();

    // Verify it called the token endpoint again
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const tokenCalls = calls.filter((c: unknown[]) =>
      (c[0] as string).includes("/api/auth/token"),
    );
    expect(tokenCalls.length).toBe(2);
  });
});

describe("clearTokenCache", () => {
  it("clears the cached token", async () => {
    const client = createTestClient();

    // Init with token
    mockTokenResponse();
    mockJsonResponse({ status: "ok" });
    await client.health();

    // Clear cache
    client.clearTokenCache();

    // Next request should fetch a new token
    mockTokenResponse();
    mockJsonResponse({ status: "ok" });
    await client.health();

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const tokenCalls = calls.filter((c: unknown[]) =>
      (c[0] as string).includes("/api/auth/token"),
    );
    expect(tokenCalls.length).toBe(2);
  });
});

// ============================================================================
// findByIdWithProjection Tests
// ============================================================================

describe("findByIdWithProjection", () => {
  it("calls correct endpoint with select_fields", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "123", name: "Alice" });

    await client.findByIdWithProjection("users", "123", ["name", "email"]);

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/find/users/123");
    expect(dataCall[0]).toContain("select_fields=name%2Cemail");
  });

  it("calls correct endpoint with exclude_fields", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "123", name: "Alice" });

    await client.findByIdWithProjection("users", "123", undefined, [
      "password",
    ]);

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("exclude_fields=password");
  });

  it("calls without params when no projection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "123", name: "Alice" });

    await client.findByIdWithProjection("users", "123");

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toBe("http://localhost:8080/api/find/users/123");
  });

  it("appends transaction_id when a transactionId is given", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "123", name: "Alice" });

    await client.findByIdWithProjection(
      "users",
      "123",
      ["name"],
      undefined,
      "txn-abc",
    );

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("transaction_id=txn-abc");
    expect(dataCall[0]).toContain("select_fields=name");
  });
});

// ============================================================================
// Goal CRUD Tests
// ============================================================================

describe("EkoDBClient goals", () => {
  it("creates a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", title: "Test Goal", status: "active" });

    const result = await client.goalCreate({ title: "Test Goal" });
    expect(result).toHaveProperty("id", "goal_1");
    expect(result).toHaveProperty("status", "active");
  });

  it("lists goals", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ goals: [{ id: "goal_1" }, { id: "goal_2" }] });

    const result = await client.goalList();
    expect(result).toHaveProperty("goals");
  });

  it("gets a goal by ID", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", title: "Test Goal" });

    const result = await client.goalGet("goal_1");
    expect(result).toHaveProperty("id", "goal_1");
  });

  it("updates a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", title: "Updated" });

    const result = await client.goalUpdate("goal_1", { title: "Updated" });
    expect(result).toHaveProperty("title", "Updated");
  });

  it("deletes a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await expect(client.goalDelete("goal_1")).resolves.not.toThrow();
  });

  it("searches goals", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ goals: [{ id: "goal_1" }] });

    const result = await client.goalSearch("test query");
    expect(result).toHaveProperty("goals");
  });

  it("completes a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", status: "pending_review" });

    const result = await client.goalComplete("goal_1", { summary: "Done" });
    expect(result).toHaveProperty("status", "pending_review");
  });

  it("approves a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", status: "in_progress" });

    const result = await client.goalApprove("goal_1");
    expect(result).toHaveProperty("status", "in_progress");
  });

  it("rejects a goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1", status: "failed" });

    const result = await client.goalReject("goal_1", { reason: "Bad plan" });
    expect(result).toHaveProperty("status", "failed");
  });

  it("starts a goal step", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1" });

    const result = await client.goalStepStart("goal_1", 0);
    expect(result).toHaveProperty("id", "goal_1");
  });

  it("completes a goal step", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1" });

    const result = await client.goalStepComplete("goal_1", 0, {
      result: "Step done",
    });
    expect(result).toHaveProperty("id", "goal_1");
  });

  it("fails a goal step", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "goal_1" });

    const result = await client.goalStepFail("goal_1", 0, {
      error: "Step failed",
    });
    expect(result).toHaveProperty("id", "goal_1");
  });

  it("returns error for non-existent goal", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(404, "Not Found");

    await expect(client.goalGet("nonexistent")).rejects.toThrow();
  });
});

// ============================================================================
// Task CRUD Tests
// ============================================================================

describe("EkoDBClient tasks", () => {
  it("creates a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1" });

    const result = await client.taskCreate({
      name: "Test Task",
      cron: "0 * * * *",
    });
    expect(result).toHaveProperty("id", "task_1");
  });

  it("lists tasks", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ count: 0, items: [] });

    const result = await client.taskList();
    expect(result).toEqual({ count: 0, items: [] });
  });

  it("gets a task by ID", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", name: "Test Task" });

    const result = await client.taskGet("task_1");
    expect(result).toHaveProperty("id", "task_1");
  });

  it("updates a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", name: "Updated" });

    const result = await client.taskUpdate("task_1", { name: "Updated" });
    expect(result).toHaveProperty("name", "Updated");
  });

  it("deletes a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await expect(client.taskDelete("task_1")).resolves.not.toThrow();
  });

  it("gets due tasks", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ tasks: [] });

    const result = await client.taskDue("2026-03-20T00:00:00Z");
    expect(result).toHaveProperty("tasks");
  });

  it("starts a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", status: "running" });

    const result = await client.taskStart("task_1");
    expect(result).toHaveProperty("status", "running");
  });

  it("succeeds a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", status: "active" });

    const result = await client.taskSucceed("task_1", { output: "Success" });
    expect(result).toHaveProperty("status", "active");
  });

  it("fails a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", status: "active" });

    const result = await client.taskFail("task_1", { error: "Timeout" });
    expect(result).toHaveProperty("status", "active");
  });

  it("pauses a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", status: "paused" });

    const result = await client.taskPause("task_1");
    expect(result).toHaveProperty("status", "paused");
  });

  it("resumes a task", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "task_1", status: "active" });

    const result = await client.taskResume("task_1", {});
    expect(result).toHaveProperty("status", "active");
  });
});

// ============================================================================
// Agent CRUD Tests
// ============================================================================

describe("EkoDBClient agents", () => {
  it("creates an agent", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "agent_1" });

    const result = await client.agentCreate({
      name: "TestAgent",
      system_prompt: "You help.",
    });
    expect(result).toHaveProperty("id", "agent_1");
  });

  it("lists agents", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ count: 0, items: [] });

    const result = await client.agentList();
    expect(result).toEqual({ count: 0, items: [] });
  });

  it("gets an agent by ID", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "agent_1", name: "TestAgent" });

    const result = await client.agentGet("agent_1");
    expect(result).toHaveProperty("id", "agent_1");
  });

  it("gets an agent by name", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "agent_1", name: "TestAgent" });

    const result = await client.agentGetByName("TestAgent");
    expect(result).toHaveProperty("name", "TestAgent");
  });

  it("updates an agent", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "agent_1", name: "Updated" });

    const result = await client.agentUpdate("agent_1", { name: "Updated" });
    expect(result).toHaveProperty("name", "Updated");
  });

  it("deletes an agent", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await expect(client.agentDelete("agent_1")).resolves.not.toThrow();
  });

  it("gets agents by deployment", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ agents: [{ id: "agent_1" }] });

    const result = await client.agentsByDeployment("deploy_1");
    expect(result).toHaveProperty("agents");
  });

  it("returns error for non-existent agent", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(404, "Not Found");

    await expect(client.agentGet("nonexistent")).rejects.toThrow();
  });
});

// ============================================================================
// rawCompletionStreamWithProgress Tests
// ============================================================================

describe("EkoDBClient rawCompletionStreamWithProgress", () => {
  it("calls onToken for each token", async () => {
    const client = createTestClient();
    mockTokenResponse();

    // Mock SSE response
    const sseBody = [
      'data: {"token": "Hello"}',
      'data: {"token": " World"}',
      'data: {"content": "Hello World"}',
    ].join("\n");

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const tokens: string[] = [];
    const result = await client.rawCompletionStreamWithProgress(
      { system_prompt: "test", message: "test" },
      (token) => tokens.push(token),
    );

    expect(tokens).toEqual(["Hello", " World"]);
    expect(result.content).toBe("Hello World");
  });

  it("throws on SSE error event", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody = 'data: {"error": "Model overloaded"}';
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const tokens: string[] = [];
    await expect(
      client.rawCompletionStreamWithProgress(
        { system_prompt: "test", message: "test" },
        (token) => tokens.push(token),
      ),
    ).rejects.toThrow("Model overloaded");
  });
});

// ============================================================================
// Goal Template CRUD Tests
// ============================================================================

describe("EkoDBClient goal templates", () => {
  it("creates a goal template", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_1" });

    const result = await client.goalTemplateCreate({
      title: "Deploy Checklist",
      steps: [{ title: "Run tests" }],
    });
    expect(result).toHaveProperty("id", "gt_1");
  });

  it("creates a goal template and verifies POST method", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_2" });

    await client.goalTemplateCreate({ title: "Onboarding" });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1]; // calls[0] is token
    expect(dataCall[0]).toContain("/api/chat/goal-templates");
    expect(dataCall[1]?.method).toBe("POST");
  });

  it("lists goal templates", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      count: 2,
      items: [{ id: "gt_1" }, { id: "gt_2" }],
    });

    const result = await client.goalTemplateList();
    expect(result).toEqual({
      count: 2,
      items: [{ id: "gt_1" }, { id: "gt_2" }],
    });
  });

  it("lists goal templates and verifies GET method", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ templates: [] });

    await client.goalTemplateList();

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/goal-templates");
    expect(dataCall[1]?.method).toBe("GET");
  });

  it("gets a goal template by ID", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_1", title: "Deploy Checklist" });

    const result = await client.goalTemplateGet("gt_1");
    expect(result).toHaveProperty("id", "gt_1");
    expect(result).toHaveProperty("title", "Deploy Checklist");
  });

  it("gets a goal template and verifies endpoint", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_1", title: "Deploy Checklist" });

    await client.goalTemplateGet("gt_1");

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/goal-templates/gt_1");
    expect(dataCall[1]?.method).toBe("GET");
  });

  it("updates a goal template", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_1", title: "Updated Checklist" });

    const result = await client.goalTemplateUpdate("gt_1", {
      title: "Updated Checklist",
    });
    expect(result).toHaveProperty("title", "Updated Checklist");
  });

  it("updates a goal template and verifies PUT method", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "gt_1", title: "Updated" });

    await client.goalTemplateUpdate("gt_1", { title: "Updated" });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/goal-templates/gt_1");
    expect(dataCall[1]?.method).toBe("PUT");
  });

  it("deletes a goal template", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await expect(client.goalTemplateDelete("gt_1")).resolves.not.toThrow();
  });

  it("deletes a goal template and verifies DELETE method", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await client.goalTemplateDelete("gt_1");

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/goal-templates/gt_1");
    expect(dataCall[1]?.method).toBe("DELETE");
  });

  it("returns error for non-existent goal template", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(404, "Not Found");

    await expect(client.goalTemplateGet("nonexistent")).rejects.toThrow();
  });
});

// ============================================================================
// chatMessageStream (SSE) Tests
// ============================================================================

describe("EkoDBClient chatMessageStream", () => {
  it("emits chunk and end events from SSE stream", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody = [
      'data: {"token":"Hello"}',
      'data: {"token":" world"}',
      'data: {"content":"Hello world","message_id":"msg_1","execution_time_ms":42}',
      "",
    ].join("\n");

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    // Wait for the async SSE processing to complete
    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toHaveLength(3);
    expect(events[0]).toEqual({ type: "chunk", content: "Hello" });
    expect(events[1]).toEqual({ type: "chunk", content: " world" });
    expect(events[2].type).toBe("end");
    expect(events[2].messageId).toBe("msg_1");
    expect(events[2].executionTimeMs).toBe(42);
  });

  it("treats a frame named error as an error even when its payload says message", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody =
      'event: token\ndata: {"token":"Hel"}\n\nevent: error\ndata: {"message":"boom"}\n\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toEqual([
      { type: "chunk", content: "Hel" },
      { type: "error", error: "boom" },
    ]);
  });

  it("stops reading after an error frame and emits nothing that follows it", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody =
      'event: error\ndata: {"message":"boom"}\n\nevent: token\ndata: {"token":"late"}\n\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toEqual([{ type: "error", error: "boom" }]);
  });

  it("cancels the body reader after an error frame instead of waiting for the server to close", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const encoder = new TextEncoder();
    const chunks = [
      encoder.encode('event: error\ndata: {"message":"boom"}\n\n'),
      encoder.encode('event: token\ndata: {"token":"late"}\n\n'),
    ];
    const cancel = vi.fn(async () => {});
    let reads = 0;
    const reader = {
      read: vi.fn(async () => {
        // A server (or proxy) that does not close after the error frame: it
        // keeps sending frames. Bounded so a client that never stops fails
        // the assertions below instead of looping forever.
        if (reads >= 50) return { done: true, value: undefined };
        const value = chunks[Math.min(reads, chunks.length - 1)];
        reads += 1;
        return { done: false, value };
      }),
      cancel,
    };

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      body: { getReader: () => reader },
      text: async () => "",
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toEqual([{ type: "error", error: "boom" }]);
    // One read delivered the error frame; the reader was cancelled rather
    // than read until the server closed.
    expect(reader.read).toHaveBeenCalledTimes(1);
    expect(cancel).toHaveBeenCalledTimes(1);
  });

  it("keeps the error text a string when the server sends a structured error", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody =
      'event: error\ndata: {"error":{"code":"upstream_down","status":503},"error_kind":"provider_unavailable","provider":"openai"}\n\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toEqual([
      {
        type: "error",
        error: "Unknown error",
        errorKind: "provider_unavailable",
        provider: "openai",
      },
    ]);
  });

  it("emits error event on SSE error", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody = 'data: {"error":"LLM timeout"}\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toHaveLength(1);
    expect(events[0]).toEqual({ type: "error", error: "LLM timeout" });
  });

  it("carries the provider failure classification on an error event", async () => {
    // The deployment classifies a provider failure (`error_kind`, `provider`,
    // `provider_status`, `retry_after_secs` on the wire); the event carries
    // every one of them, in this shape's camelCase, so a consumer can act on
    // it without string-matching.
    const client = createTestClient();
    mockTokenResponse();

    const sseBody =
      'data: {"error":"OpenAI API error: Incorrect API key provided","error_kind":"provider_auth_failed","provider":"openai","provider_status":401}\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => sseBody,
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toEqual([
      {
        type: "error",
        error: "OpenAI API error: Incorrect API key provided",
        errorKind: "provider_auth_failed",
        provider: "openai",
        providerStatus: 401,
      },
    ]);
  });

  it("emits error event on non-200 HTTP response", async () => {
    const client = createTestClient();
    mockTokenResponse();

    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 401,
      text: async () => "Unauthorized",
      headers: new Headers(),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_123", {
      message: "Hello",
    });
    stream.on("event", (evt: any) => events.push(evt));

    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(events).toHaveLength(1);
    expect(events[0].type).toBe("error");
    expect(events[0].error).toContain("401");
  });

  it("calls the correct stream endpoint", async () => {
    const client = createTestClient();
    mockTokenResponse();

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => 'data: {"token":"ok"}\n',
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    client.chatMessageStream("chat_456", { message: "Test" });

    await new Promise((resolve) => setTimeout(resolve, 50));

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/chat/chat_456/messages/stream");
    expect(dataCall[1]?.method).toBe("POST");
    expect(dataCall[1]?.headers?.Accept).toBe("text/event-stream");
  });

  it("sends a resolved Bearer token, not a Promise (regression #124)", async () => {
    const client = createTestClient();
    mockTokenResponse();

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      text: async () => 'data: {"token":"ok"}\n',
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    client.chatMessageStream("chat_789", { message: "Test" });
    await new Promise((resolve) => setTimeout(resolve, 50));

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const auth = (calls[1][1]?.headers as Record<string, string>)
      ?.Authorization;
    expect(auth).toBe("Bearer test-jwt-token");
    expect(auth).not.toContain("[object Promise]");
  });

  it("streams SSE events incrementally from response.body, reassembling split lines (regression #125)", async () => {
    const client = createTestClient();
    mockTokenResponse();

    // A data line is deliberately split across chunk boundaries to exercise the
    // incremental buffer (the old code buffered the whole body via text()).
    const enc = new TextEncoder();
    const chunks = [
      'data: {"token":"He"}\nda',
      'ta: {"token":"llo"}\n',
      'data: {"content":"Hello","message_id":"m1","execution_time_ms":1}\n',
    ];
    const body = new ReadableStream({
      start(controller) {
        for (const c of chunks) controller.enqueue(enc.encode(c));
        controller.close();
      },
    });

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      body,
      text: async () => chunks.join(""),
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const events: any[] = [];
    const stream = client.chatMessageStream("chat_s", { message: "Hi" });
    stream.on("event", (evt: any) => events.push(evt));
    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(
      events.filter((e) => e.type === "chunk").map((e) => e.content),
    ).toEqual(["He", "llo"]);
    expect(events[events.length - 1].type).toBe("end");
    expect(events[events.length - 1].messageId).toBe("m1");
  });
});

describe("EkoDBClient retry backoff", () => {
  it("backoffSeconds grows, caps at 5s, and jitters within [d/2, d] (#126)", () => {
    const client = createTestClient() as any;
    for (let attempt = 0; attempt < 10; attempt++) {
      const d = Math.min(0.2 * 2 ** attempt, 5);
      for (let i = 0; i < 50; i++) {
        const v = client.backoffSeconds(attempt);
        expect(v).toBeGreaterThanOrEqual(d / 2);
        expect(v).toBeLessThanOrEqual(d);
      }
    }
  });
});

// ============================================================================
// Schedule CRUD Tests
// ============================================================================

describe("EkoDBClient schedules", () => {
  it("creates a schedule", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      id: "sched_1",
      name: "Nightly Backup",
      function_label: "nightly_backup",
      cron_expression: "0 0 2 * * *",
      enabled: true,
    });

    const result = await client.createSchedule({
      name: "Nightly Backup",
      function_label: "nightly_backup",
      cron_expression: "0 0 2 * * *",
    });
    expect(result).toHaveProperty("id", "sched_1");
    expect(result).toHaveProperty("enabled", true);
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    expect(JSON.parse(calls[1][1]?.body as string)).toEqual({
      name: "Nightly Backup",
      function_label: "nightly_backup",
      cron_expression: "0 0 2 * * *",
    });
  });

  it("lists schedules", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      schedules: [
        { id: "sched_1", name: "Nightly Backup" },
        { id: "sched_2", name: "Hourly Sync" },
      ],
    });

    const result = await client.listSchedules();
    expect(result).toHaveProperty("schedules");
  });

  it("gets a schedule by ID", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      id: "sched_1",
      name: "Nightly Backup",
      cron_expression: "0 0 2 * * *",
    });

    const result = await client.getSchedule("sched_1");
    expect(result).toHaveProperty("id", "sched_1");
    expect(result).toHaveProperty("name", "Nightly Backup");
  });

  it("reads schedule stats from the stats route", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ active_schedules: 3 });

    await expect(client.getScheduleStats()).resolves.toEqual({
      active_schedules: 3,
    });
    const statsCall = mockFetch.mock.calls[1];
    expect(statsCall[0]).toBe("http://localhost:8080/api/schedules/stats");
    expect(statsCall[1].method).toBe("GET");
  });

  it("surfaces a 403 from schedule stats as EkoDBApiError", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(403, "admin required");

    const error = await client
      .getScheduleStats()
      .then(() => undefined)
      .catch((e: unknown) => e);
    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(403);
  });

  it("updates a schedule", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      id: "sched_1",
      name: "Updated Backup",
      cron_expression: "0 0 3 * * *",
    });

    const result = await client.updateSchedule("sched_1", {
      name: "Updated Backup",
      cron_expression: "0 0 3 * * *",
    });
    expect(result).toHaveProperty("name", "Updated Backup");
    expect(result).toHaveProperty("cron_expression", "0 0 3 * * *");
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    expect(JSON.parse(calls[1][1]?.body as string)).toEqual({
      name: "Updated Backup",
      cron_expression: "0 0 3 * * *",
    });
  });

  it("deletes a schedule", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await expect(client.deleteSchedule("sched_1")).resolves.not.toThrow();
  });

  it("pauses a schedule", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "sched_1", enabled: false });

    const result = await client.pauseSchedule("sched_1");
    expect(result).toHaveProperty("enabled", false);

    // Assert the REQUEST. There is no /pause route; pausing is a partial
    // update of `enabled`. A response-only assertion passed for as long as
    // this method POSTed to a route that does not exist.
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1]; // calls[0] is the token exchange
    expect(dataCall[0]).toContain("/api/schedules/sched_1");
    expect(dataCall[0]).not.toContain("/pause");
    expect(dataCall[1]?.method).toBe("PUT");
    expect(JSON.parse(dataCall[1]?.body as string)).toEqual({ enabled: false });
  });

  it("resumes a schedule", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ id: "sched_1", enabled: true });

    const result = await client.resumeSchedule("sched_1");
    expect(result).toHaveProperty("enabled", true);

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/schedules/sched_1");
    expect(dataCall[0]).not.toContain("/resume");
    expect(dataCall[1]?.method).toBe("PUT");
    expect(JSON.parse(dataCall[1]?.body as string)).toEqual({ enabled: true });
  });

  it("triggers a schedule immediately", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "triggered", schedule_id: "nightly/backup" });

    const result = await client.triggerSchedule("nightly/backup");
    expect(result).toEqual({
      status: "triggered",
      schedule_id: "nightly/backup",
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain("/api/schedules/nightly%2Fbackup/trigger");
    expect(dataCall[1]?.method).toBe("POST");
  });
});

// ============================================================================
// KV Links Tests
// ============================================================================

describe("EkoDBClient kv links", () => {
  it("gets links for a KV key", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse([
      { collection: "users", record_id: "user_1" },
      { collection: "orders", record_id: "order_1" },
    ]);

    const result = await client.kvGetLinks("session:user/123");
    expect(result).toEqual([
      { collection: "users", record_id: "user_1" },
      { collection: "orders", record_id: "order_1" },
    ]);

    // Assert the REQUEST, not just the mocked response. These three methods
    // shipped pointing at routes that do not exist, and every one of these
    // tests passed the whole time, because a mocked response says nothing
    // about the URL the client actually asked for.
    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1]; // calls[0] is the token exchange
    expect(dataCall[0]).toContain("/api/kv/session:user%2F123/links");
    expect(dataCall[1]?.method).toBe("GET");
  });

  it("links a document to a KV key", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(null);

    const result = await client.kvLink("session:user/123", "users", "user_1");
    expect(result).toBeNull();

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    // The identifying triple belongs in the PATH, not the body.
    expect(dataCall[0]).toContain(
      "/api/kv/session:user%2F123/links/users/user_1",
    );
    expect(dataCall[1]?.method).toBe("POST");
  });

  it("passes optional link data in the body", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(null);

    await client.kvLink("session:user123", "users", "user_1", {
      field_path: "profile.avatar",
      metadata: { source: "signup" },
    });

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const body = JSON.parse(calls[1][1]?.body as string);
    expect(body).toEqual({
      field_path: "profile.avatar",
      metadata: { source: "signup" },
    });
  });

  it("unlinks a document from a KV key", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse(null);

    const result = await client.kvUnlink("session:user/123", "users", "user_1");
    expect(result).toBeNull();

    const calls = (global.fetch as ReturnType<typeof vi.fn>).mock.calls;
    const dataCall = calls[1];
    expect(dataCall[0]).toContain(
      "/api/kv/session:user%2F123/links/users/user_1",
    );
    // DELETE, not POST — the previous implementation used POST and 404'd.
    expect(dataCall[1]?.method).toBe("DELETE");
  });
});

// ============================================================================
// Text Search and Hybrid Search Tests
// ============================================================================

describe("EkoDBClient text and hybrid search", () => {
  it("performs text search", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      results: [
        {
          record: { id: "doc_1", title: "Ownership Guide" },
          score: 0.92,
          matched_fields: ["title"],
        },
        {
          record: { id: "doc_2", title: "Property Ownership" },
          score: 0.85,
          matched_fields: ["title"],
        },
      ],
      total: 2,
      execution_time_ms: 12,
    });

    const result = await client.textSearch("documents", "ownership", {
      limit: 10,
      select_fields: ["title", "content"],
    });

    expect(result.results).toHaveLength(2);
    expect(result.total).toBe(2);
    expect(result.results[0].score).toBe(0.92);
  });

  it("performs hybrid search", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      results: [
        {
          record: { id: "doc_1", title: "ML Guide", content: "Learn ML" },
          score: 0.95,
          matched_fields: ["title", "content"],
        },
      ],
      total: 1,
      execution_time_ms: 25,
    });

    const queryVector = [0.1, 0.2, 0.3, 0.4, 0.5];
    const result = await client.hybridSearch(
      "documents",
      "machine learning",
      queryVector,
      5,
    );

    expect(result).toHaveLength(1);
    expect(result[0]).toHaveProperty("id", "doc_1");
    expect(result[0]).toHaveProperty("title", "ML Guide");
    expect(result[0]).toHaveProperty("_score", 0.95);
  });
});

// ============================================================================
// Auth Token Management
// ============================================================================

describe("EkoDBClient auth token management", () => {
  beforeEach(() => {
    mockFetch.mockReset();
  });

  it("getToken auto-refreshes when token is about to expire", async () => {
    const client = createTestClient();

    // First init — get a token with a short expiry (30s from now)
    const shortExp = Math.floor(Date.now() / 1000) + 30;
    const shortPayload = btoa(JSON.stringify({ exp: shortExp }))
      .replace(/\+/g, "-")
      .replace(/\//g, "_")
      .replace(/=/g, "");
    const shortJwt = `eyJhbGciOiJIUzI1NiJ9.${shortPayload}.fakesig`;
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ token: shortJwt }),
      headers: new Headers(),
    });
    await client.init();

    // Now getToken should see it's about to expire and refresh
    const newExp = Math.floor(Date.now() / 1000) + 3600;
    const newPayload = btoa(JSON.stringify({ exp: newExp }))
      .replace(/\+/g, "-")
      .replace(/\//g, "_")
      .replace(/=/g, "");
    const newJwt = `eyJhbGciOiJIUzI1NiJ9.${newPayload}.fakesig`;
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ token: newJwt }),
      headers: new Headers(),
    });

    const token = await client.getToken();
    expect(token).toBe(newJwt);
    // 2 fetch calls: init + proactive refresh
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });

  it("getToken returns cached token when not expired", async () => {
    const client = createTestClient();

    // Token with expiry far in the future
    const farExp = Math.floor(Date.now() / 1000) + 7200;
    const payload = btoa(JSON.stringify({ exp: farExp }))
      .replace(/\+/g, "-")
      .replace(/\//g, "_")
      .replace(/=/g, "");
    const jwt = `eyJhbGciOiJIUzI1NiJ9.${payload}.fakesig`;
    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      json: async () => ({ token: jwt }),
      headers: new Headers(),
    });
    await client.init();

    // getToken should return cached — no extra fetch
    const token = await client.getToken();
    expect(token).toBe(jwt);
    expect(mockFetch).toHaveBeenCalledTimes(1); // only init
  });

  it("clearTokenCache resets token and expiry", async () => {
    const client = createTestClient();
    mockTokenResponse();
    await client.init();
    expect(await client.getToken()).toBeTruthy();

    client.clearTokenCache();
    // After clear, getToken will auto-refresh (fetch a new token)
    mockTokenResponse();
    const token = await client.getToken();
    expect(token).toBe("test-jwt-token");
    // 2 fetch calls: init + post-clear getToken refresh
    expect(mockFetch).toHaveBeenCalledTimes(2);
  });
});

// ============================================================================
// agent_id Tests
// ============================================================================

describe("agent_id on chat types", () => {
  it("CreateChatSessionRequest includes agent_id", () => {
    const req: any = {
      collections: [{ collection_name: "docs" }],
      llm_provider: "openai",
      agent_id: "my-agent",
    };
    expect(req.agent_id).toBe("my-agent");
  });

  it("CreateChatSessionRequest omits agent_id when undefined", () => {
    const req: any = {
      collections: [],
      llm_provider: "openai",
    };
    expect(req.agent_id).toBeUndefined();
  });

  it("ChatSession includes agent_id", () => {
    const session: any = {
      chat_id: "c1",
      created_at: "2026-01-01",
      updated_at: "2026-01-01",
      llm_provider: "openai",
      llm_model: "gpt-4",
      collections: [],
      agent_id: "bot-1",
      message_count: 0,
    };
    expect(session.agent_id).toBe("bot-1");
  });

  it("ChatSession allows missing agent_id", () => {
    const session: any = {
      chat_id: "c1",
      created_at: "2026-01-01",
      updated_at: "2026-01-01",
      llm_provider: "openai",
      llm_model: "gpt-4",
      collections: [],
      message_count: 0,
    };
    expect(session.agent_id).toBeUndefined();
  });
});

// ============================================================================
// client_tools / confirm_tools / exclude_tools Tests
// ============================================================================

describe("ChatMessageRequest tool fields", () => {
  it("includes client_tools, confirm_tools, exclude_tools", () => {
    const req: any = {
      message: "hello",
      client_tools: [
        {
          name: "weather",
          description: "Get weather",
          parameters: { type: "object" },
        },
      ],
      confirm_tools: ["shell_exec"],
      exclude_tools: ["file_delete"],
    };
    expect(req.client_tools).toHaveLength(1);
    expect(req.client_tools[0].name).toBe("weather");
    expect(req.confirm_tools).toEqual(["shell_exec"]);
    expect(req.exclude_tools).toEqual(["file_delete"]);
  });

  it("tool fields are optional", () => {
    const req: any = { message: "hi" };
    expect(req.client_tools).toBeUndefined();
    expect(req.confirm_tools).toBeUndefined();
    expect(req.exclude_tools).toBeUndefined();
  });

  it("ClientToolDefinition has correct shape", () => {
    const tool: any = {
      name: "calc",
      description: "Calculator",
      parameters: { type: "object", properties: {} },
    };
    expect(tool.name).toBe("calc");
    expect(tool.description).toBe("Calculator");
    expect(tool.parameters.type).toBe("object");
  });
});

// ============================================================================
// submitChatToolResult Tests
// ============================================================================

describe("submitChatToolResult", () => {
  it("sends tool result to correct endpoint", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await client.submitChatToolResult("chat-123", "call-456", true, {
      temp: "72F",
    });

    expect(mockFetch).toHaveBeenCalledTimes(2);
    const call = mockFetch.mock.calls[1];
    expect(call[0]).toContain("/api/chat/chat-123/tool-result");
    const body = JSON.parse(call[1].body);
    expect(body.call_id).toBe("call-456");
    expect(body.success).toBe(true);
    expect(body.result.temp).toBe("72F");
  });

  it("sends error result", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await client.submitChatToolResult(
      "chat-123",
      "call-456",
      false,
      undefined,
      "tool crashed",
    );

    const call = mockFetch.mock.calls[1];
    const body = JSON.parse(call[1].body);
    expect(body.success).toBe(false);
    expect(body.error).toBe("tool crashed");
    expect(body.result).toBeUndefined();
  });
});

// ============================================================================
// submitChatToolKeepalive Tests
// ============================================================================

describe("submitChatToolKeepalive", () => {
  it("sends keepalive to correct endpoint", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({});

    await client.submitChatToolKeepalive("chat-123", "call-456");

    expect(mockFetch).toHaveBeenCalledTimes(2);
    const call = mockFetch.mock.calls[1];
    expect(call[0]).toContain("/api/chat/chat-123/tool-result");
    const body = JSON.parse(call[1].body);
    expect(body.call_id).toBe("call-456");
    expect(body.keepalive).toBe(true);
    expect(body.success).toBeUndefined();
    expect(body.result).toBeUndefined();
  });
});

// ============================================================================
// subscribeSSE Tests
// ============================================================================

describe("subscribeSSE", () => {
  /** Create a mock ReadableStream from a string */
  function mockReadableStream(data: string) {
    return new ReadableStream<Uint8Array>({
      start(controller) {
        controller.enqueue(new TextEncoder().encode(data));
        controller.close();
      },
    });
  }

  it("parses mutation events from SSE stream", async () => {
    const client = createTestClient();
    mockTokenResponse();

    const sseBody =
      "event: subscribed\ndata: {}\n\n" +
      'event: mutation\ndata: {"collection":"orders","event":"insert","record_ids":["r1"],"timestamp":"t1"}\n\n' +
      'event: mutation\ndata: {"collection":"orders","event":"update","record_ids":["r2"],"timestamp":"t2"}\n\n';

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      body: mockReadableStream(sseBody),
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    const stream = client.subscribeSSE("orders");
    const events: any[] = [];
    await new Promise<void>((resolve) => {
      stream.on("event", (e: any) => events.push(e));
      stream.on("close", resolve);
      setTimeout(resolve, 100);
    });

    expect(events).toHaveLength(2);
    expect(events[0].event).toBe("insert");
    expect(events[0].recordIds).toEqual(["r1"]);
    expect(events[1].event).toBe("update");
    expect(events[1].recordIds).toEqual(["r2"]);
  });

  it("passes filter params in URL", async () => {
    const client = createTestClient();
    mockTokenResponse();

    mockFetch.mockResolvedValueOnce({
      ok: true,
      status: 200,
      body: mockReadableStream(""),
      headers: new Headers({ "content-type": "text/event-stream" }),
    });

    client.subscribeSSE("orders", {
      filterField: "status",
      filterValue: "active",
    });

    // Wait for async fetch
    await new Promise((r) => setTimeout(r, 50));

    const call = mockFetch.mock.calls[1];
    expect(call[0]).toContain("/api/subscribe/orders");
    expect(call[0]).toContain("filter_field=status");
    expect(call[0]).toContain("filter_value=active");
  });

  it("emits error on HTTP failure", async () => {
    const client = createTestClient();
    mockTokenResponse();

    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 401,
      text: async () => "Unauthorized",
      headers: new Headers(),
    });

    const stream = client.subscribeSSE("orders");
    const errors: string[] = [];
    await new Promise<void>((resolve) => {
      stream.on("error", (e: string) => errors.push(e));
      stream.on("close", resolve);
      setTimeout(resolve, 100);
    });

    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain("401");
  });
});

describe("baseURL normalization", () => {
  it("strips a trailing slash so request URLs have no double slash", async () => {
    mockTokenResponse();
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080/",
      apiKey: "test-api-key",
      format: SerializationFormat.Json,
      shouldRetry: false,
    });
    await client.init();

    const url = mockFetch.mock.calls[0][0] as string;
    expect(url).toBe("http://localhost:8080/api/auth/token");
    expect(url).not.toContain("//api");
  });

  it("leaves a URL without a trailing slash unchanged", async () => {
    mockTokenResponse();
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.Json,
      shouldRetry: false,
    });
    await client.init();

    const url = mockFetch.mock.calls[0][0] as string;
    expect(url).toBe("http://localhost:8080/api/auth/token");
  });
});

describe("extractRecordId", () => {
  it("returns a plain string id", () => {
    expect(extractRecordId({ id: "abc" })).toBe("abc");
  });

  it("unwraps a genuine typed wrapper id", () => {
    expect(extractRecordId({ id: { type: "String", value: "abc" } })).toBe(
      "abc",
    );
  });

  it("stringifies a wrapped numeric id", () => {
    expect(extractRecordId({ id: { type: "Integer", value: 123 } })).toBe(
      "123",
    );
  });

  it("does not treat a user object with a value key (no type) as the id", () => {
    // Regression for #134: { value: 1, currency: "USD" } is a user object,
    // not a typed wrapper, so it must not be unwrapped into the id.
    expect(
      extractRecordId({ id: { value: 1, currency: "USD" } }),
    ).toBeUndefined();
  });

  it("prefers an alias candidate over id", () => {
    expect(extractRecordId({ users_id: "u1", id: "x" }, ["users_id"])).toBe(
      "u1",
    );
  });

  it("ignores a non-wrapper alias object and falls back to id", () => {
    expect(
      extractRecordId({ users_id: { value: 7, label: "lvl" }, id: "real" }, [
        "users_id",
      ]),
    ).toBe("real");
  });

  it("falls back to _id", () => {
    expect(extractRecordId({ _id: "underscore" })).toBe("underscore");
  });
});

// ============================================================================
// URL Path Segment Encoding Tests
//
// Every caller-supplied path segment (collection, id, function label, chat
// model/provider, session/message ids, etc.) must be percent-encoded so a
// reserved char (`/`, space, `#`, `?`) can't break the URL. This matches the
// Rust and Go clients. Query parameters are NOT path segments and go through
// URLSearchParams, so they are out of scope here.
// ============================================================================

describe("EkoDBClient URL path segment encoding", () => {
  it("listUserFunctions repeats and percent-encodes the tag query param", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse([]);

    await client.listUserFunctions(["a&injected=1", "b"]);

    const [url] = mockFetch.mock.calls[1];
    const parsed = new URL(url as string);
    expect(parsed.searchParams.getAll("tag")).toEqual(["a&injected=1", "b"]);
    expect(parsed.searchParams.has("injected")).toBe(false);
  });

  it("findById encodes a reserved-char id (a/b -> a%2Fb)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "a/b", name: "Alice" });

    await client.findById("users", "a/b");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/find/users/a%2Fb");
    expect(url as string).not.toContain("/api/find/users/a/b");
  });

  it("findById encodes a reserved-char collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "user_123" });

    await client.findById("my coll", "user_123");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/find/my%20coll/user_123");
  });

  it("findById leaves a normal id unchanged (/api/find/users/123)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ id: "123", name: "Alice" });

    await client.findById("users", "123");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/find/users/123");
    expect(url as string).not.toContain("%2F");
    expect(url as string).not.toContain("%20");
  });

  it("callFunction encodes a label containing a slash (anthropic/claude)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ result: { ok: true } });

    await client.callFunction("anthropic/claude", {});

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/functions/anthropic%2Fclaude");
    expect(url as string).not.toContain("/api/functions/anthropic/claude");
  });

  it("getUserFunction encodes a label containing reserved chars", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ label: "items get/by id" });

    await client.getUserFunction("items get/by id");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/functions/items%20get%2Fby%20id");
  });

  it("getChatModel encodes a provider containing a slash (anthropic/claude)", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse(["claude-3"]);

    await client.getChatModel("anthropic/claude");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/chat_models/anthropic%2Fclaude");
    expect(url as string).not.toContain("/api/chat_models/anthropic/claude");
  });

  it("deleteCollection encodes a reserved-char collection", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ status: "deleted" });

    await client.deleteCollection("a/b");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/collections/a%2Fb");
  });

  it("getChatSessionMessages encodes the session id path segment", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ messages: [], total: 0 });

    await client.getChatSessionMessages("sess/1");

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/chat/sess%2F1/messages");
    expect(url as string).not.toContain("/api/chat/sess/1/messages");
  });

  it("chatMessage encodes the session id and leaves a normal one unchanged", async () => {
    const client = createTestClient();

    mockTokenResponse();
    mockJsonResponse({ message_id: "m1", content: "hi" });

    await client.chatMessage("sess#1", { message: "hi" });

    const [url] = mockFetch.mock.calls[1];
    expect(url as string).toContain("/api/chat/sess%231/messages");
  });
});

describe("request timeout", () => {
  it("defaults to a 30s request timeout", () => {
    expect(DEFAULT_REQUEST_TIMEOUT_MS).toBe(30000);
  });

  it("aborts a request that exceeds the configured timeout", async () => {
    const client = new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.Json,
      shouldRetry: false,
      timeout: 20,
    });

    // Token fetch resolves immediately...
    mockTokenResponse();
    // ...but the actual request hangs until the request-timeout signal aborts
    // it. The mock honors the AbortSignal the client attaches, rejecting with
    // its reason (a "TimeoutError" DOMException) exactly like real fetch.
    mockFetch.mockImplementationOnce(
      (_url: string, opts: RequestInit) =>
        new Promise((_resolve, reject) => {
          const signal = opts.signal as AbortSignal | undefined;
          signal?.addEventListener("abort", () => {
            reject(
              signal.reason ?? new DOMException("timed out", "TimeoutError"),
            );
          });
        }),
    );

    await expect(client.find("users")).rejects.toThrow(/timed out after 20ms/);
  });
});

// ============================================================================
// Health Contract Tests
// ============================================================================

describe("health / healthStatus", () => {
  it("health() returns true for a reachable degraded server (bug fix)", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "degraded", integrity_ok: false });
    expect(await client.health()).toBe(true);
  });

  it("health() returns false when unreachable", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(503, "unavailable");
    expect(await client.health()).toBe(false);
  });

  it("healthStatus() surfaces degraded without erroring", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({ status: "degraded", integrity_ok: false });
    const hs = await client.healthStatus();
    expect(hs.reachable).toBe(true);
    expect(hs.status).toBe("degraded");
    expect(hs.integrityOk).toBe(false);
  });

  it("healthStatus() unreachable -> reachable=false, status=unknown", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockErrorResponse(503, "unavailable");
    const hs = await client.healthStatus();
    expect(hs.reachable).toBe(false);
    expect(hs.status).toBe("unknown");
  });

  it("healthStatus() reads integrity from the admin nested shape", async () => {
    const client = createTestClient();
    mockTokenResponse();
    mockJsonResponse({
      status: "ok",
      integrity: { healthy: true, manifest_load_failed: [] },
    });
    const hs = await client.healthStatus();
    expect(hs.status).toBe("ok");
    expect(hs.integrityOk).toBe(true);
  });

  it("parseHealthStatus fails safe to degraded on a missing status", () => {
    const hs = parseHealthStatus({ integrity_ok: true });
    expect(hs.reachable).toBe(true);
    expect(hs.status).toBe("degraded");
  });

  it("parseHealthStatus yields an unknown snapshot for a non-object body", () => {
    const hs = parseHealthStatus("not json");
    expect(hs.reachable).toBe(false);
    expect(hs.status).toBe("unknown");
  });

  it("JSON serialization is a safe summary that excludes detail", () => {
    const hs = parseHealthStatus({
      status: "degraded",
      integrity: {
        healthy: false,
        manifest_load_failed: ["secret_collection"],
      },
    });
    const json = JSON.stringify(hs);
    expect(json).not.toContain("detail");
    expect(json).not.toContain("secret_collection");
    const parsed = JSON.parse(json);
    expect(parsed).toEqual({
      reachable: true,
      status: "degraded",
      integrity_ok: false,
    });
    // detail is still readable in-process
    expect(hs.detail).toBeDefined();
  });

  it("parseHealthStatus preserves a raw off-contract status (matches Go)", () => {
    expect(parseHealthStatus({ status: "healthy" }).status).toBe("healthy");
    expect(parseHealthStatus({ status: "ok" }).status).toBe("ok");
    expect(parseHealthStatus({ status: "degraded" }).status).toBe("degraded");
  });

  it("parseHealthStatus fails safe to degraded on a non-string status", () => {
    expect(parseHealthStatus({ status: { nested: 1 } }).status).toBe(
      "degraded",
    );
  });

  it("parseHealthStatus treats a non-object (array) body as unknown", () => {
    expect(parseHealthStatus([1, 2, 3]).reachable).toBe(false);
    expect(parseHealthStatus([1, 2, 3]).status).toBe("unknown");
  });
});

describe("EkoDBClient MessagePack error bodies (#408)", () => {
  function msgpackClient(): EkoDBClient {
    return new EkoDBClient({
      baseURL: "http://localhost:8080",
      apiKey: "test-api-key",
      format: SerializationFormat.MessagePack,
      shouldRetry: false,
    });
  }

  it("decodes a MessagePack error body into the server's message", async () => {
    const client = msgpackClient();
    mockTokenResponse();
    const body = encode({ error: "Field 'age' must be an Integer" });
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 400,
      text: async () => new TextDecoder().decode(body),
      arrayBuffer: async () =>
        body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength),
      headers: new Headers({ "content-type": "application/msgpack" }),
    });

    const error = (await client
      .insert("users", { name: "Ada" })
      .catch((e: unknown) => e)) as EkoDBApiError;
    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error.status).toBe(400);
    expect(JSON.parse(error.body)).toEqual({
      error: "Field 'age' must be an Integer",
    });
    expect(error.message).toContain("Field 'age' must be an Integer");
  });

  function mockFailure(
    status: number,
    body: Uint8Array,
    contentType: string,
  ): void {
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status,
      text: async () => new TextDecoder().decode(body),
      arrayBuffer: async () =>
        body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength),
      headers: new Headers({ "content-type": contentType }),
    });
  }

  async function failedInsert(): Promise<EkoDBApiError> {
    return (await msgpackClient()
      .insert("users", { name: "Ada" })
      .catch((e: unknown) => e)) as EkoDBApiError;
  }

  it("matches the MessagePack content type in any letter case and with parameters", async () => {
    mockTokenResponse();
    mockFailure(
      400,
      encode({ error: "bad filter" }),
      "Application/X-MsgPack; charset=binary",
    );
    const error = await failedInsert();
    expect(JSON.parse(error.body)).toEqual({ error: "bad filter" });
  });

  it("keeps the bytes as text for a MessagePack content type with an invalid body", async () => {
    mockTokenResponse();
    const invalid = new Uint8Array([0xc1, 0xff]);
    mockFailure(500, invalid, "application/msgpack");
    const error = await failedInsert();
    expect(error.body).toBe(new TextDecoder().decode(invalid));
  });

  it("keeps the bytes as text for a MessagePack body that is not a map", async () => {
    // A binary value decodes to a Uint8Array, a timestamp to a Date, a string to a string:
    // none is an error object.
    for (const value of [
      new Uint8Array([0x41, 0x42]),
      new Date(0),
      "just a string",
    ]) {
      const bytes = encode(value);
      mockTokenResponse(); // each failedInsert builds a client, which exchanges its key
      mockFailure(500, bytes, "application/msgpack");
      const error = await failedInsert();
      expect(error.body).toBe(new TextDecoder().decode(bytes));
    }
  });

  it("keeps a JSON error body as its text", async () => {
    const client = msgpackClient();
    mockTokenResponse();
    mockFetch.mockResolvedValueOnce({
      ok: false,
      status: 400,
      text: async () => '{"error":"bad filter"}',
      headers: new Headers({ "content-type": "application/json" }),
    });

    const error = (await client
      .insert("users", { name: "Ada" })
      .catch((e: unknown) => e)) as EkoDBApiError;
    expect(error.body).toBe('{"error":"bad filter"}');
  });
});
