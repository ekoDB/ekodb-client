/**
 * Redirect handling at the HTTP and WebSocket boundary, against local mock
 * servers on ephemeral ports.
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
import { fetchGuarded } from "./redirect";

const API_KEY = "mock-api-key";
const TOKEN = "mock-bearer-token";

interface Seen {
  method: string;
  path: string;
  authorization?: string;
  body: string;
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
  const record = (request: http.IncomingMessage, body: string) => {
    const path = (request.url ?? "").split("?")[0];
    const earlier = hits(path);
    seen.push({
      method: request.method ?? "",
      path,
      authorization: request.headers.authorization,
      body,
    });
    return { path, earlier };
  };
  const server = http.createServer((request, response) => {
    let body = "";
    request.on("data", (chunk) => (body += chunk));
    request.on("end", () => {
      const { path, earlier } = record(request, body);
      response.setHeader("Connection", "close");
      handler(response, path, earlier);
    });
  });
  // A WebSocket upgrade is answered by the same handler.
  server.on("upgrade", (request, socket) => {
    const { path, earlier } = record(request, "");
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
  location: string,
) {
  response.statusCode = status;
  response.setHeader("Location", location);
  response.end();
}

/** A second server that would accept whatever is sent to it. */
const other = () =>
  mock((response) => json(response, { token: "stolen", collections: [] }));

const targetWithSecrets = (target: Mock) =>
  `http://someone:hunter2@127.0.0.1:${target.port}/moved?q=query-secret#fragment-secret`;

/** Serves a token and redirects every other route. */
const redirectingData = (status: number, location: string) =>
  mock((response, path) =>
    path === "/api/auth/token"
      ? json(response, { token: TOKEN })
      : redirect(response, status, location),
  );

/** An address no URL parser reads, carrying user information. */
const unreadable = "http://someone:hunter2@[::1";

const client = (baseURL: string) =>
  new EkoDBClient({ baseURL, apiKey: API_KEY });

/** The error `work` failed with; an `Error("succeeded")` when it did not. */
const failure = (work: () => Promise<unknown>): Promise<Error> =>
  work().then(
    () => new Error("succeeded"),
    (error: Error) => error,
  );

function expectNames(message: string, status: number, target: string) {
  expect(
    message.includes(String(status)),
    `the refusal does not name status ${status}`,
  ).toBe(true);
  expect(message.includes(target), "the refusal does not name the target").toBe(
    true,
  );
}

/** Fails naming the kind of a leak; every failure text is a literal. */
function expectNoLeak(message: string, pathToo = false) {
  expect(message.includes("someone"), "the refusal leaked the user name").toBe(
    false,
  );
  expect(
    message.includes("hunter2"),
    "the refusal leaked the user information",
  ).toBe(false);
  expect(message.includes("query-secret"), "the refusal leaked the query").toBe(
    false,
  );
  expect(
    message.includes("fragment-secret"),
    "the refusal leaked the fragment",
  ).toBe(false);
  expect(message.includes(API_KEY), "the refusal leaked the API key").toBe(
    false,
  );
  expect(
    pathToo && message.includes("/moved"),
    "the refusal leaked the path",
  ).toBe(false);
}

function expectRefused(error: Error, status: number, target: Mock) {
  expectNames(error.message, status, `${target.url}/moved`);
  expectNoLeak(error.message);
}

/**
 * An admin refusal names the target's origin and no path: an admin path can
 * name a key.
 */
function expectRefusedAdmin(error: Error, status: number, target: Mock) {
  expect(error).toBeInstanceOf(EkoDBApiError);
  expect((error as EkoDBApiError).status).toBe(status);
  expectNames(error.message, status, `${target.url}:`);
  expectNoLeak(error.message, true);
}

/** Fails when the target was asked at all, printing no request. */
function expectNothingReceived(target: Mock) {
  expect(target.seen.length, "the target was asked").toBe(0);
}

const firstError = (stream: EventStream<any>) =>
  new Promise<string>((resolve) => {
    stream.on("error", (message: unknown) => resolve(String(message)));
    stream.on("event", (event: { type?: string; error?: string }) => {
      if (event.type === "error") resolve(String(event.error));
    });
    stream.on("close", () => resolve("closed without an error"));
  });

describe("redirects", () => {
  it.each(
    [301, 302, 303, 307, 308].flatMap((status) => [
      { status, location: targetWithSecrets },
      { status, location: (target: Mock) => `${target.url}/moved` },
    ]),
  )(
    "never follows a $status on the token exchange",
    async ({ status, location }) => {
      const target = await other();
      const server = await mock((response) =>
        redirect(response, status, location(target)),
      );

      const error = await failure(() => client(server.url).listCollections());

      expectNothingReceived(target);
      expectRefused(error, status, target);
      expect(server.hits("/api/auth/token")).toBe(1);
    },
  );

  it.each([307, 308])(
    "never follows a %i when refreshing after a 401",
    async (status) => {
      const target = await other();
      const server = await mock((response, path, earlier) => {
        if (path !== "/api/auth/token") return json(response, {}, 401);
        if (earlier === 0) return json(response, { token: TOKEN });
        redirect(response, status, targetWithSecrets(target));
      });

      const error = await failure(() => client(server.url).listCollections());

      expectNothingReceived(target);
      expectRefused(error, status, target);
      expect(server.hits("/api/auth/token")).toBe(2);
    },
  );

  it.each(["127.0.0.1", "localhost"])(
    "never carries the token to another origin (%s)",
    async (host) => {
      const target = await mock((response, path) =>
        path === "/moved"
          ? redirect(response, 307, "/again")
          : json(response, { collections: [] }),
      );
      const server = await redirectingData(
        307,
        `http://${host}:${target.port}/moved`,
      );

      const error = await failure(() => client(server.url).listCollections());

      expectNames(error.message, 307, `http://${host}:${target.port}/moved`);
      expectNothingReceived(target);
    },
  );

  it("never carries the token across origins on a stream", async () => {
    const target = await other();
    const server = await redirectingData(307, `${target.url}/moved`);
    const sdk = client(server.url);

    const messages = [
      await firstError(sdk.subscribeSSE("things")),
      await firstError(sdk.chatMessageStream("chat", { message: "hi" })),
      (await failure(() => sdk.rawCompletionStream({} as never))).message,
      (
        await failure(() =>
          sdk.rawCompletionStreamWithProgress({} as never, () => undefined),
        )
      ).message,
    ];

    for (const message of messages)
      expectNames(message, 307, `${target.url}/moved`);
    expectNothingReceived(target);
  });

  /** An upgrade is an upgrade whatever scheme the address was given with. */
  it.each([301, 302, 303, 307, 308])(
    "never follows a same-origin %i on an upgrade to an http address",
    async (status) => {
      const server = await redirectingData(status, "/moved");
      const socket = client(server.url).websocket(server.url);

      const error = await failure(() => socket.subscribe("things"));
      socket.close();

      expect(server.hits("/moved"), "the target was asked").toBe(0);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect((error as EkoDBApiError).status).toBe(status);
      expectNames(error.message, status, `${server.url}/moved`);
      expect(
        error.message.includes("a WebSocket upgrade is never redirected"),
        "the refusal does not say why",
      ).toBe(true);
      expect(server.hits("/api/ws")).toBe(1);
    },
  );

  it.each([307, 308])(
    "never follows a %i on the WebSocket upgrade",
    async (status) => {
      const target = await other();
      const server = await redirectingData(status, targetWithSecrets(target));
      const socket = client(server.url).websocket(
        server.url.replace("http://", "ws://"),
      );

      const error = await failure(() => socket.subscribe("things"));
      socket.close();

      expectNothingReceived(target);
      expectRefused(error, status, target);
      expect(server.hits("/api/ws")).toBe(1);
    },
  );

  it.each([307, 308])(
    "never follows a %i on the admin token exchange",
    async (status) => {
      const target = await other();
      const server = await mock((response) =>
        redirect(response, status, targetWithSecrets(target)),
      );
      const admin = new EkoDBAdminClient({
        baseURL: server.url,
        apiKey: API_KEY,
      });

      const error = await failure(() => admin.listApiKeys());

      expectNothingReceived(target);
      expectRefusedAdmin(error, status, target);
      expect(server.hits("/api/auth/token")).toBe(1);
    },
  );

  it.each([307, 308])(
    "names the origin only when an admin refresh answers %i",
    async (status) => {
      const target = await other();
      const server = await mock((response, path, earlier) => {
        if (path !== "/api/auth/token") return json(response, {}, 401);
        if (earlier === 0) return json(response, { token: TOKEN });
        redirect(response, status, targetWithSecrets(target));
      });
      const admin = new EkoDBAdminClient({
        baseURL: server.url,
        apiKey: API_KEY,
      });

      const error = await failure(() => admin.listApiKeys());

      expectNothingReceived(target);
      expectRefusedAdmin(error, status, target);
      expect(server.hits("/api/auth/token")).toBe(2);
    },
  );

  it.each([307, 308])(
    "never re-sends the key when registration answers %i",
    async (status) => {
      const target = await other();
      const server = await redirectingData(status, targetWithSecrets(target));
      const admin = new EkoDBAdminClient({
        baseURL: server.url,
        apiKey: API_KEY,
      });

      const error = await failure(() => admin.createApiKey());

      expectNothingReceived(target);
      expectRefusedAdmin(error, status, target);
      expect(server.hits("/api/auth/register")).toBe(1);
    },
  );

  it.each([301, 302, 303, 307, 308])(
    "follows a %i on the same origin with the token",
    async (status) => {
      const server = await mock((response, path) => {
        if (path === "/api/auth/token") return json(response, { token: TOKEN });
        if (path === "/moved")
          return json(response, { collections: ["things"] });
        redirect(response, status, "/moved");
      });

      await expect(client(server.url).listCollections()).resolves.toEqual([
        "things",
      ]);

      const moved = server.seen.filter((s) => s.path === "/moved");
      expect(moved.map((s) => s.authorization)).toEqual([`Bearer ${TOKEN}`]);
    },
  );

  /**
   * A request of each method other than GET the client sends, a POST that reads
   * and one that streams its answer included. Each resolves with its error.
   */
  const changingRequests = (sdk: EkoDBClient) => [
    { name: "POST find", run: () => failure(() => sdk.find("things")) },
    {
      name: "POST insert",
      run: () => failure(() => sdk.insert("things", { kept: "yes" })),
    },
    {
      name: "PUT",
      run: () => failure(() => sdk.update("things", "one", { kept: "yes" })),
    },
    {
      name: "PATCH",
      run: () =>
        failure(() => sdk.toggleForgottenMessage("chat", "message", true)),
    },
    { name: "DELETE", run: () => failure(() => sdk.delete("things", "one")) },
    {
      name: "POST stream",
      run: async () =>
        new Error(
          await firstError(sdk.chatMessageStream("chat", { message: "hi" })),
        ),
    },
  ];

  /** The reason of a refused redirect that would change the request. */
  const wouldChange =
    "the redirect would change the request to a GET without its body; the server or a proxy in front of it must answer this address without that redirect";

  /** Redirects every route but the token exchange to `/moved` on its origin. */
  const movedWithin = (status: number) =>
    mock((response, path) => {
      if (path === "/api/auth/token") return json(response, { token: TOKEN });
      if (path === "/moved") return json(response, {});
      redirect(response, status, "/moved");
    });

  it.each([301, 302, 303])(
    "refuses a same-origin %i that would change the request",
    async (status) => {
      const server = await movedWithin(status);
      const requests = changingRequests(client(server.url));

      for (const { name, run } of requests) {
        const error = await run();

        expectNames(error.message, status, `${server.url}/moved`);
        expect(
          error.message.includes(wouldChange),
          `${name}: the refusal does not say why`,
        ).toBe(true);
        if (name !== "POST stream") {
          expect(error, name).toBeInstanceOf(EkoDBApiError);
          expect((error as EkoDBApiError).status, name).toBe(status);
        }
      }

      expect(server.hits("/moved"), "the target was asked").toBe(0);
      // Each request is sent once, beside the token exchanges.
      expect(
        server.seen.filter((s) => s.path !== "/api/auth/token"),
        "retried",
      ).toHaveLength(requests.length);
    },
  );

  it.each([307, 308])(
    "keeps the method and body across a same-origin %i",
    async (status) => {
      const server = await movedWithin(status);

      // The answers are not read: what the target received is asserted.
      const requests = changingRequests(client(server.url));
      for (const { run } of requests) await run();

      const asked = server.seen.filter(
        (s) => s.path !== "/moved" && s.path !== "/api/auth/token",
      );
      const moved = server.seen.filter((s) => s.path === "/moved");
      expect(asked).toHaveLength(requests.length);
      expect(moved).toHaveLength(requests.length);
      asked.forEach((first, index) => {
        // A DELETE has no body; every other request here has one.
        expect(first.body === "", first.method).toBe(first.method === "DELETE");
        expect(moved[index]).toMatchObject({
          method: first.method,
          body: first.body,
          authorization: `Bearer ${TOKEN}`,
        });
      });
    },
  );

  it.each([301, 302, 303])(
    "follows a same-origin %i of a HEAD as a HEAD",
    async (status) => {
      const server = await movedWithin(status);

      await fetchGuarded(
        `${server.url}/start`,
        { method: "HEAD" },
        "same-origin",
        (_status, message) => new Error(message),
      );

      expect(server.seen.find((s) => s.path === "/moved")?.method).toBe("HEAD");
    },
  );

  it.each([301, 302, 303, 307, 308])(
    "refuses a %i to another origin by name, once",
    async (status) => {
      const target = await other();
      const server = await redirectingData(status, targetWithSecrets(target));

      const error = await failure(() => client(server.url).listCollections());

      expectNothingReceived(target);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect((error as EkoDBApiError).status).toBe(status);
      expectRefused(error, status, target);
      expect(server.hits("/api/collections")).toBe(1);
    },
  );

  it("follows nothing under the never policy", async () => {
    const server = await redirectingData(307, "/moved");
    const sdk = new EkoDBClient({
      baseURL: server.url,
      apiKey: API_KEY,
      redirectPolicy: "never",
    });

    const messages = [
      (await failure(() => sdk.listCollections())).message,
      await firstError(sdk.subscribeSSE("things")),
    ];

    for (const message of messages) {
      expectNames(message, 307, `${server.url}/moved`);
      expect(
        message.includes("the redirect policy follows no redirect"),
        "the refusal does not say why",
      ).toBe(true);
    }
    expect(server.hits("/moved")).toBe(0);
  });

  it("refuses a data redirect from http to https", async () => {
    let location = "";
    const server = await mock((response, path) =>
      path === "/api/auth/token"
        ? json(response, { token: TOKEN })
        : redirect(response, 307, location),
    );
    location = `https://127.0.0.1:${server.port}/moved`;

    const error = await failure(() => client(server.url).listCollections());

    expectNames(error.message, 307, location);
    expect(server.hits("/moved"), "followed").toBe(0);
  });

  it("stops a redirect loop after ten", async () => {
    const server = await redirectingData(307, "/api/collections");

    const error = await failure(() => client(server.url).listCollections());

    expect(
      error.message.includes("too many redirects"),
      "the refusal does not say the limit was reached",
    ).toBe(true);
    expect(server.hits("/api/collections")).toBe(11);
  });

  it("does not quote a target it cannot read", async () => {
    // The user information of this address must not reach the message.
    const server = await redirectingData(307, unreadable);

    const error = await failure(() => client(server.url).listCollections());

    for (const part of [
      "an unreadable address",
      "the server named an address that cannot be read",
    ])
      expect(
        error.message.includes(part),
        `the refusal does not say: ${part}`,
      ).toBe(true);
    expectNoLeak(error.message);
  });

  it("does not name the key in an admin refusal", async () => {
    const target = await other();
    const server = await redirectingData(
      307,
      `${target.url}/api/auth/keys/a-key-to-revoke`,
    );
    const admin = new EkoDBAdminClient({
      baseURL: server.url,
      apiKey: API_KEY,
    });

    const error = await failure(() => admin.revokeApiKey("a-key-to-revoke"));

    expect(
      error.message.includes("307"),
      "the refusal does not name the status",
    ).toBe(true);
    expect(
      error.message.includes("a-key-to-revoke"),
      "the refusal leaked the key",
    ).toBe(false);
    expectNothingReceived(target);
  });

  it("ends a subscription whose reconnect is redirected", async () => {
    const target = await other();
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

    expect(reason).toContain("307");
    expect(reason).toContain(`${target.url}/moved`);
    expect(upgrades).toBe(2);
    expectNothingReceived(target);
  });
});

/** A browser hides a redirect's status and target from the page. */
describe("redirects a browser hides", () => {
  const hidden = { type: "opaqueredirect", status: 0 } as Response;
  const refused = (_status: number, message: string) => new Error(message);

  afterEach(() => vi.unstubAllGlobals());

  it.each(
    (
      [
        "token-exchange",
        "admin-token-exchange",
        "admin",
        "never",
        "same-origin",
      ] as const
    ).flatMap((guard) => [
      { guard, method: "GET" },
      { guard, method: "POST" },
    ]),
  )(
    "refuses a $method under the $guard guard after one request",
    async ({ guard, method }) => {
      const request = vi.fn().mockResolvedValue(hidden);
      vi.stubGlobal("fetch", request);

      await expect(
        fetchGuarded("https://db.example/api", { method }, guard, refused),
      ).rejects.toThrow(
        "Refused to follow a redirect (HTTP 0) to an address this environment hides",
      );

      expect(request).toHaveBeenCalledTimes(1);
    },
  );

  it("reaches the caller as an API error with status 0", async () => {
    const request = vi.fn().mockResolvedValue(hidden);
    vi.stubGlobal("fetch", request);

    const error = await failure(() =>
      client("https://db.example").listCollections(),
    );

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect((error as EkoDBApiError).status).toBe(0);
    expect(request).toHaveBeenCalledTimes(1);
  });
});

/** Which spellings of an address are the origin of the request. */
describe("the origin of a redirect", () => {
  const refused = (_status: number, message: string) => new Error(message);
  const answers = (location: string) =>
    vi
      .fn()
      .mockResolvedValueOnce({
        status: 307,
        headers: new Headers({ location }),
        body: null,
      })
      .mockResolvedValue({ status: 200 });

  afterEach(() => vi.unstubAllGlobals());

  it.each([
    ["http://db.example/a", "http://db.example:80/moved"],
    ["https://db.example:443/a", "https://db.example/moved"],
    ["https://db.example/a", "https://DB.Example:443/moved"],
    ["https://db.example/a", "HTTPS://db.example/moved"],
    ["http://[::1]/a", "http://[::1]:80/moved"],
    ["http://[::1]:8080/a", "http://[0:0:0:0:0:0:0:1]:8080/moved"],
    ["https://[2001:db8::a]/a", "https://[2001:DB8::A]:443/moved"],
  ])("follows %s to %s", async (asked, location) => {
    const request = answers(location);
    vi.stubGlobal("fetch", request);

    await expect(
      fetchGuarded(asked, {}, "same-origin", refused),
    ).resolves.toMatchObject({ status: 200 });

    expect(request).toHaveBeenCalledTimes(2);
  });

  it.each([
    ["http://db.example/a", "https://db.example/moved"],
    ["https://db.example/a", "http://db.example/moved"],
    ["https://db.example:8443/a", "http://db.example:8443/moved"],
    ["http://db.example/a", "http://db.example:443/moved"],
    ["https://db.example/a", "https://db.example:8443/moved"],
    ["http://[::1]:8080/a", "http://[::2]:8080/moved"],
    ["https://db.example/a", "https://a.db.example/moved"],
  ])("refuses %s to %s", async (asked, location) => {
    const request = answers(location);
    vi.stubGlobal("fetch", request);

    await expect(
      fetchGuarded(asked, {}, "same-origin", refused),
    ).rejects.toThrow("the redirect leaves the origin of the request");

    expect(request).toHaveBeenCalledTimes(1);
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
