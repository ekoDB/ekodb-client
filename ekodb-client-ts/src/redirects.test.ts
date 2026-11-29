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

const client = (baseURL: string) =>
  new EkoDBClient({ baseURL, apiKey: API_KEY });

/** The error `work` failed with; an `Error("succeeded")` when it did not. */
const failure = (work: () => Promise<unknown>): Promise<Error> =>
  work().then(
    () => new Error("succeeded"),
    (error: Error) => error,
  );

function expectRefused(error: Error, status: number, target: Mock) {
  expect(error.message).toContain(String(status));
  expect(error.message).toContain(`${target.url}/moved`);
  for (const secret of [
    "someone",
    "hunter2",
    "query-secret",
    "fragment-secret",
    API_KEY,
  ])
    expect(error.message).not.toContain(secret);
}

/**
 * An admin refusal names the target's origin and no path: an admin path can
 * name a key.
 */
function expectRefusedAdmin(error: Error, status: number, target: Mock) {
  expect(error).toBeInstanceOf(EkoDBApiError);
  expect((error as EkoDBApiError).status).toBe(status);
  expect(error.message).toContain(`${target.url}:`);
  for (const secret of [
    "/moved",
    "someone",
    "hunter2",
    "query-secret",
    "fragment-secret",
    API_KEY,
  ])
    expect(error.message).not.toContain(secret);
}

function expectNoToken(target: Mock) {
  expect(target.seen.map((s) => s.authorization).filter(Boolean)).toEqual([]);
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

      expect(target.seen).toEqual([]);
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

      expect(target.seen).toEqual([]);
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

      await client(server.url)
        .listCollections()
        .catch(() => undefined);

      expectNoToken(target);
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

    expectNoToken(target);
    for (const message of messages) {
      expect(message).toContain("307");
      expect(message).toContain(`${target.url}/moved`);
    }
  });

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

      expect(target.seen).toEqual([]);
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

      expect(target.seen).toEqual([]);
      expectRefused(error, status, target);
      expect(server.hits("/api/auth/token")).toBe(1);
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

      expect(target.seen).toEqual([]);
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

  it.each([
    { status: 301, method: "GET", body: "" },
    { status: 302, method: "GET", body: "" },
    { status: 303, method: "GET", body: "" },
    { status: 307, method: "POST", body: '{"name":"kept"}' },
    { status: 308, method: "POST", body: '{"name":"kept"}' },
  ])(
    "sends $method after a same-origin $status answers a POST",
    async ({ status, method, body }) => {
      const server = await mock((response, path) =>
        path === "/moved"
          ? json(response, {})
          : redirect(response, status, "/moved"),
      );

      await fetchGuarded(
        `${server.url}/start`,
        {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: '{"name":"kept"}',
        },
        "same-origin",
        (_status, message) => new Error(message),
      );

      const moved = server.seen.find((s) => s.path === "/moved");
      expect(moved).toMatchObject({ method, body });
    },
  );

  it.each([301, 302, 303, 307, 308])(
    "refuses a %i to another origin by name, once",
    async (status) => {
      const target = await other();
      const server = await redirectingData(status, targetWithSecrets(target));

      const error = await failure(() => client(server.url).listCollections());

      expect(target.seen).toEqual([]);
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
      expect(message).toContain("307");
      expect(message).toContain(`${server.url}/moved`);
      expect(message).toContain("the redirect policy follows no redirect");
    }
    expect(server.hits("/moved")).toBe(0);
  });

  it("stops a redirect loop after ten", async () => {
    const server = await redirectingData(307, "/api/collections");

    const error = await failure(() => client(server.url).listCollections());

    expect(error.message).toContain("too many redirects");
    expect(server.hits("/api/collections")).toBe(11);
  });

  it("does not quote a target it cannot read", async () => {
    const server = await mock((response) =>
      redirect(response, 307, "http://someone:hunter2@[::1"),
    );

    const error = await failure(() => client(server.url).listCollections());

    expect(error.message).toContain("an unreadable address");
    expect(error.message).not.toContain("hunter2");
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

    expect(error.message).toContain("307");
    expect(error.message).not.toContain("a-key-to-revoke");
    expect(target.seen).toEqual([]);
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
    expect(target.seen).toEqual([]);
  });
});

/** A browser hides a redirect's status and target from the page. */
describe("redirects a browser hides", () => {
  const hidden = { type: "opaqueredirect", status: 0 } as Response;
  const refused = (_status: number, message: string) => new Error(message);
  const answer = (url: string) =>
    ({ type: "basic", status: 200, url }) as Response;

  afterEach(() => vi.unstubAllGlobals());

  it.each(["token-exchange", "admin", "never"] as const)(
    "refuses one under the %s guard without asking again",
    async (guard) => {
      const request = vi.fn().mockResolvedValue(hidden);
      vi.stubGlobal("fetch", request);

      await expect(
        fetchGuarded("https://db.example/api", {}, guard, refused),
      ).rejects.toThrow("Refused to follow a redirect (HTTP 0)");

      expect(request).toHaveBeenCalledTimes(1);
    },
  );

  it("takes an answer from the same origin", async () => {
    const request = vi
      .fn()
      .mockResolvedValueOnce(hidden)
      .mockResolvedValueOnce(answer("https://db.example/moved"));
    vi.stubGlobal("fetch", request);

    await expect(
      fetchGuarded("https://db.example/api", {}, "same-origin", refused),
    ).resolves.toMatchObject({ status: 200 });

    expect(request.mock.calls.map(([, init]) => init.redirect)).toEqual([
      "manual",
      "follow",
    ]);
  });

  it("refuses an answer from another origin", async () => {
    const request = vi
      .fn()
      .mockResolvedValueOnce(hidden)
      .mockResolvedValueOnce(answer("https://other.example/moved?q=secret"));
    vi.stubGlobal("fetch", request);

    await expect(
      fetchGuarded("https://db.example/api", {}, "same-origin", refused),
    ).rejects.toThrow("to https://other.example/moved: the redirect leaves");
  });
});
