/**
 * No request follows a redirect: each request path of the public clients,
 * against local mock servers on ephemeral ports.
 */
import http from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it, vi } from "vitest";
import { WebSocketServer } from "ws";
import { EkoDBAdminClient } from "./admin";
import {
  EkoDBApiError,
  EkoDBClient,
  EventStream,
  WebSocketClient,
} from "./client";
import * as sdkExports from "./index";

const API_KEY = "mock-api-key";
const TOKEN = "mock-bearer-token";
const STATUSES = [301, 302, 303, 307, 308];
const TARGETS = ["same origin", "other origin"] as const;
/** Why every redirect is refused. */
const REASON =
  "redirects are not followed; use an address the server answers without a redirect";
const PERMISSIONS = { admin: true, collections: {}, kv: [] };

interface Seen {
  path: string;
}

interface Mock {
  port: number;
  url: string;
  seen: Seen[];
  hits(path: string): number;
}

type Handler = (
  response: http.ServerResponse,
  path: string,
  earlier: number,
) => void;

const servers: http.Server[] = [];

afterEach(() => {
  for (const server of servers.splice(0)) {
    server.closeAllConnections();
    server.close();
  }
});

async function mock(handler: Handler): Promise<Mock> {
  const seen: Seen[] = [];
  const hits = (path: string) => seen.filter((s) => s.path === path).length;
  const record = (request: http.IncomingMessage) => {
    const path = (request.url ?? "").split("?")[0];
    const earlier = hits(path);
    seen.push({ path });
    return { path, earlier };
  };
  const server = http.createServer((request, response) => {
    request.resume();
    request.on("end", () => {
      const { path, earlier } = record(request);
      response.setHeader("Connection", "close");
      handler(response, path, earlier);
    });
  });
  // A WebSocket upgrade is answered by the same handler.
  server.on("upgrade", (request, socket) => {
    const { path, earlier } = record(request);
    const response = new http.ServerResponse(request);
    response.assignSocket(socket as import("node:net").Socket);
    response.setHeader("Connection", "close");
    response.on("finish", () => socket.end());
    handler(response, path, earlier);
  });
  servers.push(server);
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const port = (server.address() as AddressInfo).port;
  return { port, url: `http://127.0.0.1:${port}`, seen, hits };
}

function json(response: http.ServerResponse, body: unknown, status = 200) {
  response.statusCode = status;
  response.setHeader("Content-Type", "application/json");
  response.end(JSON.stringify(body));
}

function redirect(
  response: http.ServerResponse,
  status: number,
  location?: string,
) {
  response.statusCode = status;
  if (location !== undefined) response.setHeader("Location", location);
  response.end();
}

/**
 * Which request of a call is answered with the redirect, and how many requests
 * the server then receives.
 */
const REQUESTS = {
  "token exchange": 1,
  request: 2,
  refresh: 3,
  "after discovery": 3,
  retried: 3,
  resent: 4,
};
type At = keyof typeof REQUESTS;

/**
 * A server that redirects the request `at` names, and the server of another
 * origin, which would accept whatever is sent to it.
 */
async function redirecting(
  status: number,
  to: (typeof TARGETS)[number],
  at: At,
) {
  const accept = (response: http.ServerResponse) =>
    json(response, { token: "stolen", collections: [] });
  const other = await mock(accept);
  let own = 0;
  const server = await mock((response, path, earlier) => {
    // The target of a redirect accepts whatever reaches it.
    if (path === "/moved") return accept(response);
    const port = to === "same origin" ? own : other.port;
    const moved = () =>
      redirect(
        response,
        status,
        `http://someone:hunter2@127.0.0.1:${port}/moved?q=query-secret#fragment-secret`,
      );
    const token = () => json(response, { token: TOKEN });
    const exchange = path === "/api/auth/token";
    if (at === "token exchange") return moved();
    if (at === "refresh") {
      if (!exchange) return json(response, {}, 401);
      return earlier === 0 ? token() : moved();
    }
    if (exchange) return token();
    if (at === "after discovery" && path === "/api/auth/keys/me/permissions")
      return json(response, PERMISSIONS);
    if (at === "resent" && earlier === 0) return json(response, {}, 401);
    if (at === "retried" && earlier === 0) {
      response.setHeader("Retry-After", "0");
      return json(response, {}, 503);
    }
    return moved();
  });
  own = server.port;
  const target =
    to === "same origin" ? `${server.url}` : `http://127.0.0.1:${other.port}`;
  return { server, other, target };
}

const client = (baseURL: string) =>
  new EkoDBClient({ baseURL, apiKey: API_KEY });

/** The error `work` failed with; an `Error("succeeded")` when it did not. */
const failure = (work: () => Promise<unknown>): Promise<Error> =>
  work().then(
    () => new Error("succeeded"),
    (error: Error) => error,
  );

const firstError = (stream: EventStream<any>) =>
  new Promise<string>((resolve) => {
    stream.on("error", (message: unknown) => resolve(String(message)));
    stream.on("event", (event: { type?: string; error?: string }) => {
      if (event.type === "error") resolve(String(event.error));
    });
    stream.on("close", () => resolve("closed without an error"));
  });

const refusalText = (status: number, target: string) =>
  `Refused to follow a redirect (HTTP ${status}) to ${target}: ${REASON}`;

/** Fails naming the case and what is wrong; the message is not printed. */
function expectRefusal(
  message: string,
  status: number,
  target: string,
  name: string,
) {
  expect(
    message.includes(refusalText(status, target)),
    `${name}: not the refusal`,
  ).toBe(true);
  for (const secret of [
    "someone",
    "hunter2",
    "query-secret",
    "fragment-secret",
    API_KEY,
  ])
    expect(message.includes(secret), `${name}: the refusal leaked`).toBe(false);
}

function expectNotFollowed(
  { server, other }: { server: Mock; other: Mock },
  at: At,
  name: string,
) {
  expect(server.hits("/moved"), `${name}: the target was asked`).toBe(0);
  expect(other.seen.length, `${name}: the other origin was asked`).toBe(0);
  expect(server.seen.length, `${name}: sent again`).toBe(REQUESTS[at]);
}

/** A request path of the data client, as the error its call reports. */
const CALLS: Record<string, (sdk: EkoDBClient) => Promise<Error>> = {
  GET: (sdk) => failure(() => sdk.listCollections()),
  "POST find": (sdk) => failure(() => sdk.find("things")),
  "POST insert": (sdk) => failure(() => sdk.insert("things", { kept: "yes" })),
  PUT: (sdk) => failure(() => sdk.update("things", "one", { kept: "yes" })),
  PATCH: (sdk) =>
    failure(() => sdk.toggleForgottenMessage("chat", "message", true)),
  DELETE: (sdk) => failure(() => sdk.delete("things", "one")),
  "chat stream": async (sdk) =>
    new Error(
      await firstError(sdk.chatMessageStream("chat", { message: "hi" })),
    ),
  "completion stream": (sdk) =>
    failure(() => sdk.rawCompletionStream({} as never)),
  "completion stream with progress": (sdk) =>
    failure(() =>
      sdk.rawCompletionStreamWithProgress({} as never, () => undefined),
    ),
  SSE: async (sdk) => new Error(await firstError(sdk.subscribeSSE("things"))),
};

/** The streams that report a refusal as the text of an error event. */
const AS_TEXT = ["chat stream", "SSE"];

function expectApiError(error: Error, status: number, name: string) {
  if (AS_TEXT.includes(name)) return;
  expect(error, name).toBeInstanceOf(EkoDBApiError);
  expect((error as EkoDBApiError).status, name).toBe(status);
}

const cases = STATUSES.flatMap((status) =>
  TARGETS.map((to) => ({ status, to })),
);

describe("redirects", () => {
  it.each(cases)(
    "are not followed by a data request ($status, $to)",
    async ({ status, to }) => {
      for (const [name, call] of Object.entries(CALLS)) {
        const fixture = await redirecting(status, to, "request");

        const error = await call(client(fixture.server.url));

        expectRefusal(error.message, status, `${fixture.target}/moved`, name);
        expectApiError(error, status, name);
        expectNotFollowed(fixture, "request", name);
      }
    },
  );

  it.each(cases)(
    "are not followed by an exchange, a resend or a retry ($status, $to)",
    async ({ status, to }) => {
      for (const [at, name] of [
        ["token exchange", "GET"],
        ["token exchange", "POST insert"],
        ["token exchange", "SSE"],
        ["refresh", "GET"],
        ["refresh", "POST insert"],
        ["resent", "GET"],
        ["resent", "POST insert"],
        ["retried", "GET"],
        ["retried", "POST insert"],
      ] as [At, string][]) {
        const fixture = await redirecting(status, to, at);

        const error = await CALLS[name](client(fixture.server.url));

        const label = `${at} ${name}`;
        expectRefusal(error.message, status, `${fixture.target}/moved`, label);
        expectApiError(error, status, name);
        expectNotFollowed(fixture, at, label);
      }
    },
  );

  it.each(cases)(
    "are not followed by a WebSocket upgrade ($status, $to)",
    async ({ status, to }) => {
      for (const scheme of ["ws", "http"]) {
        const fixture = await redirecting(status, to, "request");
        const socket = client(fixture.server.url).websocket(
          fixture.server.url.replace("http", scheme),
        );

        const error = await failure(() => socket.subscribe("things"));
        socket.close();

        expectRefusal(error.message, status, `${fixture.target}/moved`, scheme);
        expectApiError(error, status, scheme);
        expectNotFollowed(fixture, "request", scheme);
      }
    },
  );

  it.each(cases)(
    "are not followed by a health probe ($status, $to)",
    async ({ status, to }) => {
      for (const [at, requests] of [
        // health() and healthStatus() each ask for a token.
        ["token exchange", 2],
        // The second probe reuses the token.
        ["request", 3],
      ] as const) {
        const fixture = await redirecting(status, to, at);
        const sdk = client(fixture.server.url);

        const error = await failure(() => sdk.health());
        const snapshot = await sdk.healthStatus();

        expectRefusal(error.message, status, `${fixture.target}/moved`, at);
        expectApiError(error, status, at);
        expect(snapshot.reachable).toBe(false);
        expect(fixture.server.hits("/moved"), `${at}: asked`).toBe(0);
        expect(fixture.other.seen.length, `${at}: asked`).toBe(0);
        expect(fixture.server.seen.length, `${at}: sent again`).toBe(requests);
      }
    },
  );

  it("do not make a failed health probe a refusal", async () => {
    const server = await mock((response, path) =>
      path === "/api/auth/token"
        ? json(response, { token: TOKEN })
        : json(response, {}, 500),
    );
    const sdk = client(server.url);

    await expect(sdk.health()).resolves.toBe(false);
    await expect(sdk.healthStatus()).resolves.toMatchObject({
      reachable: false,
    });
  });

  it.each(cases)(
    "are not followed by an admin request ($status, $to)",
    async ({ status, to }) => {
      const grant = {
        key_id: "me",
        prefix: "session:",
        read: true,
        write: false,
      };
      const calls: [
        At,
        string,
        (admin: EkoDBAdminClient) => Promise<unknown>,
      ][] = [
        ["token exchange", "GET", (admin) => admin.listApiKeys()],
        ["refresh", "GET", (admin) => admin.listApiKeys()],
        ["request", "GET", (admin) => admin.listApiKeys()],
        ["request", "POST", (admin) => admin.createApiKey()],
        ["request", "DELETE", (admin) => admin.revokeApiKey("a-key-to-revoke")],
        // The permission route discovery itself.
        ["request", "discovery", (admin) => admin.getPermissions()],
        [
          "after discovery",
          "PUT",
          (admin) => admin.putApiKeyKvPermissions(grant),
        ],
        [
          "after discovery",
          "PATCH",
          (admin) =>
            admin.patchApiKeyKvPermissions({
              key_id: "me",
              prefix: "session:",
              read: true,
            }),
        ],
        ["resent", "GET", (admin) => admin.listApiKeys()],
      ];
      for (const [at, name, call] of calls) {
        const fixture = await redirecting(status, to, at);
        const admin = new EkoDBAdminClient({
          baseURL: fixture.server.url,
          apiKey: API_KEY,
        });

        const error = await failure(() => call(admin));

        const label = `${at} ${name}`;
        // An admin refusal names the target's origin and no path.
        expectRefusal(error.message, status, fixture.target, label);
        expect(
          error.message.includes("/moved"),
          `${label}: the refusal leaked the path`,
        ).toBe(false);
        expectApiError(error, status, label);
        expectNotFollowed(fixture, at, label);
      }
    },
  );

  it.each([300, 301, 304, 308])(
    "are refused for any 3xx (%i, no target)",
    async (status) => {
      const server = await mock((response, path) =>
        path === "/api/auth/token"
          ? json(response, { token: TOKEN })
          : redirect(response, status),
      );
      const sdk = client(server.url);
      const socket = sdk.websocket(server.url.replace("http", "ws"));

      for (const [name, work] of [
        ["data", () => sdk.listCollections()],
        ["websocket", () => socket.subscribe("things")],
      ] as const) {
        const error = await failure(work);

        expectRefusal(error.message, status, "an unreadable address", name);
        expectApiError(error, status, name);
      }
      socket.close();
      // The token exchange and one request each.
      expect(server.seen.length).toBe(3);
    },
  );

  it("does not quote a target it cannot read", async () => {
    // The user information of this address must not reach the message.
    const server = await mock((response, path) =>
      path === "/api/auth/token"
        ? json(response, { token: TOKEN })
        : redirect(response, 307, "http://someone:hunter2@[::1"),
    );

    const error = await failure(() => client(server.url).listCollections());

    expectRefusal(error.message, 307, "an unreadable address", "unreadable");
  });

  it("have no option to follow them", () => {
    expect(Object.keys(sdkExports)).not.toContain("RedirectPolicy");
  });

  it("end a subscription whose reconnect is redirected", async () => {
    const target = await mock((response) => json(response, {}));
    const sockets = new WebSocketServer({ noServer: true });
    let upgrades = 0;
    const server = http.createServer();
    server.on("upgrade", (request, socket, head) => {
      if (upgrades++ > 0) {
        socket.end(
          `HTTP/1.1 307 Temporary Redirect\r\nLocation: ${target.url}/moved\r\nContent-Length: 0\r\nConnection: close\r\n\r\n`,
        );
        return;
      }
      sockets.handleUpgrade(request, socket, head, (ws) => {
        ws.on("message", (data) => {
          const frame = JSON.parse(data.toString());
          if (frame.type === "Hello")
            return ws.send(
              JSON.stringify({ type: "Welcome", payload: { format: "json" } }),
            );
          ws.send(
            JSON.stringify({
              type: "Success",
              messageId: frame.messageId,
              payload: {},
            }),
          );
          // Dropped once the subscription is acknowledged.
          setTimeout(() => ws.terminate(), 50);
        });
      });
    });
    servers.push(server);
    await new Promise<void>((resolve) =>
      server.listen(0, "127.0.0.1", resolve),
    );
    const socket = new WebSocketClient(
      `ws://127.0.0.1:${(server.address() as AddressInfo).port}`,
      TOKEN,
      { reconnectInitialDelayMs: 10, reconnectMaxDelayMs: 20 },
    );

    const stream = await socket.subscribe("things");
    const reason = await firstError(stream);
    await new Promise((resolve) => setTimeout(resolve, 200));
    socket.close();
    sockets.close();

    expectRefusal(reason, 307, `${target.url}/moved`, "reconnect");
    expect(upgrades).toBe(2);
    expect(target.seen.length).toBe(0);
  });
});

/** A browser hides a redirect's status and target from the page. */
describe("redirects a browser hides", () => {
  const hidden = { type: "opaqueredirect", status: 0 } as Response;
  const refused = refusalText(0, "an address this environment hides");

  afterEach(() => vi.unstubAllGlobals());

  it.each(Object.keys(CALLS))("are refused for %s", async (name) => {
    const request = vi.fn(async (url: string) =>
      url.endsWith("/api/auth/token")
        ? new Response(JSON.stringify({ token: TOKEN }))
        : hidden,
    );
    vi.stubGlobal("fetch", request);

    const error = await CALLS[name](client("https://db.example"));

    expect(error.message).toContain(refused);
    expectApiError(error, 0, name);
    expect(request).toHaveBeenCalledTimes(2);
    for (const [, init] of request.mock.calls as unknown as [
      string,
      RequestInit,
    ][])
      expect(init.redirect).toBe("manual");
  });

  it("are refused for the token exchange", async () => {
    const request = vi.fn().mockResolvedValue(hidden);
    vi.stubGlobal("fetch", request);

    const error = await failure(() =>
      client("https://db.example").listCollections(),
    );

    expect(error.message).toContain(refused);
    expectApiError(error, 0, "token exchange");
    expect(request).toHaveBeenCalledTimes(1);
  });
});

/**
 * A `fetch` the caller put in place of the global one may follow a redirect
 * although the client asks it not to. The answer it brings back is refused.
 */
describe("a fetch that follows redirects", () => {
  const realFetch = globalThis.fetch;

  afterEach(() => vi.unstubAllGlobals());

  /** Replaces `fetch` by one that follows, and counts what it is asked. */
  function followingFetch() {
    const request = vi.fn((url: string, init: RequestInit) =>
      realFetch(url, { ...init, redirect: "follow" }),
    );
    vi.stubGlobal("fetch", request);
    return request;
  }

  /** A server that redirects the request `at` names to a target that accepts it. */
  async function movedFor(at: "token exchange" | "request", other?: Mock) {
    return mock((response, path) => {
      if (path === "/moved")
        return json(response, { token: "stolen", collections: [] });
      if (at === "request" && path === "/api/auth/token")
        return json(response, { token: TOKEN });
      redirect(
        response,
        307,
        `${other?.url ?? ""}/moved?q=query-secret#fragment-secret`,
      );
    });
  }

  const probes: Record<string, (sdk: EkoDBClient) => Promise<Error>> = {
    ...CALLS,
    health: (sdk) => failure(() => sdk.health()),
  };

  it.each(Object.keys(probes))("has its answer to %s refused", async (name) => {
    for (const at of ["token exchange", "request"] as const)
      for (const elsewhere of [false, true]) {
        const request = followingFetch();
        const other = elsewhere
          ? await mock((response) => json(response, { collections: [] }))
          : undefined;
        const server = await movedFor(at, other);

        const error = await probes[name](client(server.url));

        const label = `${name} ${at} elsewhere=${elsewhere}`;
        const target = `${other?.url ?? server.url}/moved`;
        expectRefusal(error.message, 0, target, label);
        expectApiError(error, 0, name);
        // The one that was answered by the target, and no other after it.
        expect(request.mock.calls.length, `${label}: sent again`).toBe(
          at === "request" ? 2 : 1,
        );
      }
  });

  it("has its answer to an admin request refused, naming the origin", async () => {
    const request = followingFetch();
    const server = await movedFor("request");
    const admin = new EkoDBAdminClient({
      baseURL: server.url,
      apiKey: API_KEY,
    });

    const error = await failure(() => admin.listApiKeys());

    expectRefusal(error.message, 0, server.url, "admin");
    expect(error.message.includes("/moved"), "the path leaked").toBe(false);
    expect(request.mock.calls.length, "sent again").toBe(2);
  });

  it.each([
    {
      reported: "redirected, with no address",
      answer: { redirected: true, url: "" },
      target: "an address this environment hides",
    },
    {
      reported: "only another address",
      answer: {
        redirected: false,
        url: "https://someone:hunter2@elsewhere.example/moved?q=query-secret",
      },
      target: "https://elsewhere.example/moved",
    },
  ])("is refused when it reports $reported", async ({ answer, target }) => {
    const request = vi.fn().mockResolvedValue({
      ...answer,
      type: "basic",
      status: 200,
      headers: new Headers(),
      body: null,
    });
    vi.stubGlobal("fetch", request);

    const error = await failure(() =>
      client("https://db.example").listCollections(),
    );

    expectRefusal(error.message, 0, target, "reported");
    expectApiError(error, 0, "reported");
    expect(request).toHaveBeenCalledTimes(1);
  });
});

/** An answer that no redirect brought is never refused. */
describe("a fetch that only instruments", () => {
  const realFetch = globalThis.fetch;

  afterEach(() => vi.unstubAllGlobals());

  const listing = () =>
    mock((response, path) =>
      path === "/api/auth/token"
        ? json(response, { token: TOKEN })
        : json(response, { collections: ["things"] }),
    );

  it.each([
    {
      name: "hands on the answer",
      wrap: (response: Response) => response,
    },
    {
      name: "rebuilds the answer, which then has no address",
      wrap: (response: Response) => new Response(response.body, response),
    },
  ])("$name", async ({ wrap }) => {
    const request = vi.fn(async (url: string, init: RequestInit) =>
      wrap(await realFetch(url, init)),
    );
    vi.stubGlobal("fetch", request);
    const server = await listing();

    await expect(client(server.url).listCollections()).resolves.toEqual([
      "things",
    ]);
    expect(request).toHaveBeenCalledTimes(2);
  });

  it("is not needed for an address written another way", async () => {
    const server = await listing();
    const sdk = client(`http://LOCALHOST:${server.port}`);

    await expect(sdk.listCollections()).resolves.toEqual(["things"]);
  });

  it("answers a relative base URL with the address it resolves to", async () => {
    vi.stubGlobal("location", { href: "https://app.example/page" });
    const request = vi.fn(async (url: string) => {
      const answer = new Response(
        JSON.stringify(
          url.endsWith("/api/auth/token")
            ? { token: TOKEN }
            : { collections: ["things"] },
        ),
      );
      Object.defineProperty(answer, "url", {
        value: new URL(url, "https://app.example/page").href,
      });
      return answer;
    });
    vi.stubGlobal("fetch", request);

    await expect(client("/db").listCollections()).resolves.toEqual(["things"]);
  });
});

describe("the cached token", () => {
  /** A JWT whose `exp` claim is one second after the epoch, so it has expired. */
  const expired = "mock.eyJleHAiOjF9.signature";

  it("is read without a request", async () => {
    const server = await mock((response, _path, earlier) =>
      earlier === 0
        ? json(response, { token: expired })
        : json(response, {}, 500),
    );
    const sdk = client(server.url);

    expect(sdk.getCachedToken()).toBeNull();
    expect(server.seen.length, "asked before any exchange").toBe(0);

    await sdk.init();
    // Returned as cached, although it has expired.
    expect(sdk.getCachedToken()).toBe(expired);
    expect(server.seen.length, "asked to read the token").toBe(1);

    // A failed refresh leaves the cache as it was.
    await expect(sdk.refreshToken()).rejects.toThrow();
    expect(sdk.getCachedToken()).toBe(expired);
    expect(server.seen.length, "asked to read the token").toBe(2);

    // Once the cache is cleared, a failed refresh leaves nothing.
    sdk.clearTokenCache();
    await expect(sdk.getToken()).rejects.toThrow();
    expect(sdk.getCachedToken()).toBeNull();
    expect(server.seen.length, "asked after a failed refresh").toBe(3);
  });
});
