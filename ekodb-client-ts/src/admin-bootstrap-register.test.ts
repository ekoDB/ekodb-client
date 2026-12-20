import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { registerBootstrapApiKey } from "./admin";
import type { ApiKey, CreateApiKeyRequest } from "./admin";
import { RateLimitError } from "./client";

const BOOTSTRAP_KEY = "bootstrap-test-key-0001";
const config = { baseURL: "https://example.test/", apiKey: BOOTSTRAP_KEY };

const request = vi.fn<typeof fetch>();

const registered = {
  key: "registered-test-key-0002",
  label: "first-admin",
  description: null,
  is_admin: false,
  collection_permissions: { users: { read: true, write: false } },
  kv_permissions: [],
  created_at: 1,
  expires_at: null,
  ripple_warning: "Propagation incomplete",
};

function response(body: unknown, status = 200) {
  return new Response(status === 204 ? null : JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function register(body?: CreateApiKeyRequest): Promise<ApiKey> {
  return registerBootstrapApiKey(config, body);
}

/** Every failure is caught once so its message and type can be asserted. */
async function failureOf(promise: Promise<unknown>): Promise<unknown> {
  try {
    await promise;
  } catch (error) {
    return error;
  }
  throw new Error("expected the call to fail");
}

beforeEach(() => {
  vi.stubGlobal(
    "fetch",
    (input: Parameters<typeof fetch>[0], init?: RequestInit) =>
      request(input, init),
  );
  request.mockReset();
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("registerBootstrapApiKey wire contract", () => {
  it("posts the registration with the bootstrap key in the body and no token exchange", async () => {
    request.mockResolvedValueOnce(response(registered));

    await register({
      label: "first-admin",
      collection_permissions: { users: ["read"] },
    });

    expect(request).toHaveBeenCalledTimes(1);
    const [url, options] = request.mock.calls[0];
    expect(url).toBe("https://example.test/api/auth/register");
    expect(String(url)).not.toContain("/api/auth/token");
    expect(options).toMatchObject({
      method: "POST",
      redirect: "manual",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
    });
    expect(options!.signal).toBeInstanceOf(AbortSignal);
    expect(JSON.parse(options!.body as string)).toEqual({
      api_key: BOOTSTRAP_KEY,
      label: "first-admin",
      is_admin: false,
      collection_permissions: { users: ["read"] },
    });
  });

  it("sends no Authorization header", async () => {
    request.mockResolvedValueOnce(response(registered));

    await register();

    const headers = request.mock.calls[0][1]!.headers as Record<string, string>;
    expect(
      Object.keys(headers).map((name) => name.toLowerCase()),
    ).not.toContain("authorization");
  });

  it("omits function_permissions when none are given and sends them when given", async () => {
    request.mockResolvedValueOnce(response(registered));
    await register({ function_permissions: {} });
    expect(
      JSON.parse(request.mock.calls[0][1]!.body as string),
    ).not.toHaveProperty("function_permissions");

    request.mockResolvedValueOnce(response(registered));
    await register({ function_permissions: { "reports-*": ["call"] } });
    expect(JSON.parse(request.mock.calls[1][1]!.body as string)).toMatchObject({
      function_permissions: { "reports-*": ["call"] },
    });
  });

  it("sends the same body defaults as createApiKey for an empty request", async () => {
    request.mockResolvedValueOnce(response(registered));

    await register();

    expect(JSON.parse(request.mock.calls[0][1]!.body as string)).toEqual({
      api_key: BOOTSTRAP_KEY,
      is_admin: false,
      collection_permissions: {},
    });
  });

  it("parses the response with the same key parser as the admin client", async () => {
    request.mockResolvedValueOnce(
      response({
        ...registered,
        function_permissions: [{ pattern: "reports-*" }],
      }),
    );

    await expect(register()).resolves.toEqual({
      ...registered,
      function_permissions: [{ pattern: "reports-*" }],
    });
  });

  it("is sent once: a rate limit, service unavailable or network failure is not replayed", async () => {
    request.mockResolvedValueOnce(response({ error: BOOTSTRAP_KEY }, 429));
    expect(await failureOf(register())).toBeInstanceOf(RateLimitError);
    expect(request).toHaveBeenCalledTimes(1);

    request.mockReset();
    request.mockResolvedValueOnce(response({ error: BOOTSTRAP_KEY }, 503));
    await failureOf(register());
    expect(request).toHaveBeenCalledTimes(1);

    request.mockReset();
    request.mockRejectedValueOnce(new TypeError(BOOTSTRAP_KEY));
    await failureOf(register());
    expect(request).toHaveBeenCalledTimes(1);
  });

  it("does not refresh a 401 with a token exchange", async () => {
    request.mockResolvedValueOnce(response({ error: "Invalid api key" }, 401));

    const failure = await failureOf(register());

    expect(failure).toBeInstanceOf(Error);
    expect(request).toHaveBeenCalledTimes(1);
    expect(String(request.mock.calls[0][0])).toBe(
      "https://example.test/api/auth/register",
    );
  });
});

describe("registerBootstrapApiKey errors", () => {
  it.each([400, 401, 403, 500])(
    "throws the redacted admin error for HTTP %s without the body or key",
    async (status) => {
      request.mockResolvedValueOnce(
        response(
          { error: `${BOOTSTRAP_KEY} rejected for the first admin` },
          status,
        ),
      );

      const failure = await failureOf(register());

      expect(failure).toBeInstanceOf(Error);
      expect((failure as Error).message).toBe(
        `Admin request failed (HTTP ${status})`,
      );
      expect(String(failure)).not.toContain(BOOTSTRAP_KEY);
      expect((failure as { body?: string }).body).toBe("");
      expect(request).toHaveBeenCalledTimes(1);
    },
  );

  it("does not include the bootstrap key in a thrown error from a transport failure", async () => {
    request.mockRejectedValueOnce(
      Object.assign(new TypeError(`fetch failed for ${BOOTSTRAP_KEY}`), {
        cause: BOOTSTRAP_KEY,
      }),
    );

    const failure = await failureOf(register());

    expect((failure as Error).message).toBe("Admin request failed");
    expect(String(failure)).not.toContain(BOOTSTRAP_KEY);
    expect(JSON.stringify(failure)).not.toContain(BOOTSTRAP_KEY);
    expect((failure as { cause?: unknown }).cause).toBeUndefined();
  });

  it("refuses a redirect without following it", async () => {
    request.mockResolvedValueOnce(
      new Response(null, {
        status: 307,
        headers: { Location: "https://elsewhere.test/api/auth/register" },
      }),
    );

    await expect(register()).rejects.toThrow("HTTP 307");
    expect(
      request.mock.calls.every(([, options]) => options?.redirect === "manual"),
    ).toBe(true);
    expect(request).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["a relative URL", { baseURL: "/relative", apiKey: BOOTSTRAP_KEY }],
    ["a blank URL", { baseURL: "   ", apiKey: BOOTSTRAP_KEY }],
    [
      "a non-http scheme",
      { baseURL: "ftp://example.test", apiKey: BOOTSTRAP_KEY },
    ],
    [
      "embedded credentials",
      { baseURL: "https://user:secret@example.test", apiKey: BOOTSTRAP_KEY },
    ],
    ["a zero timeout", { ...config, timeout: 0 }],
    ["a NaN timeout", { ...config, timeout: Number.NaN }],
    ["an infinite timeout", { ...config, timeout: Number.POSITIVE_INFINITY }],
  ])("refuses %s before any request", async (_name, bad) => {
    const failure = await failureOf(registerBootstrapApiKey(bad));
    expect(failure).toBeInstanceOf(Error);
    expect(String(failure)).not.toContain("secret");
    expect(request).not.toHaveBeenCalled();
  });

  it("refuses a blank bootstrap key before any request", async () => {
    await expect(
      registerBootstrapApiKey({ ...config, apiKey: "   " }),
    ).rejects.toThrow("A bootstrap API key is required");
    expect(request).not.toHaveBeenCalled();
  });

  it.each([
    [
      "non-boolean is_admin",
      { is_admin: "yes" as unknown as boolean },
      "Invalid admin key request",
    ],
    [
      "object collection grants",
      {
        // Registration takes action arrays only; object grants are refused.
        collection_permissions: {
          users: { read: true, select_fields: ["name"] },
        },
      },
      "Registration requires read/write action arrays",
    ],
    [
      "unknown collection action",
      {
        collection_permissions: {
          users: ["delete" as unknown as "read"],
        },
      },
      "Registration requires read/write action arrays",
    ],
    [
      "non-call function right",
      {
        function_permissions: {
          "reports-*": ["write" as unknown as "call"],
        },
      },
      "Registration requires call action arrays",
    ],
    [
      "function pattern with a star before the end",
      { function_permissions: { "re*ports": ["call"] } },
      "Invalid function pattern",
    ],
    [
      "function pattern over the byte limit",
      { function_permissions: { ["f".repeat(257)]: ["call"] } },
      "Invalid function pattern",
    ],
  ])("rejects %s before sending anything", async (_name, body, message) => {
    await expect(register(body as CreateApiKeyRequest)).rejects.toThrow(
      message,
    );
    expect(request).not.toHaveBeenCalled();
  });

  it("keeps the bootstrap key out of validation errors", async () => {
    const failure = await failureOf(
      register({
        collection_permissions: {
          users: ["delete" as unknown as "read"],
        },
      }),
    );

    expect(String(failure)).not.toContain(BOOTSTRAP_KEY);
    expect(request).not.toHaveBeenCalled();
  });
});
