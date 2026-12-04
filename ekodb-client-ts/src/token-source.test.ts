/**
 * A client that takes its tokens from a caller's source, not an API key.
 *
 * Every test goes through the client's real HTTP and WebSocket boundary: a
 * server on an ephemeral port records the path and the `Authorization` header
 * of each request it receives, and answers as the test says.
 */
import http from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { WebSocketServer } from "ws";
import { EkoDBApiError, EkoDBClient, WebSocketClient } from "./client";
import type { TokenSource } from "./index";

const EXCHANGE = "/api/auth/token";
const COLLECTIONS = "/api/collections";
const STREAM = 'data: {"token": "Hel"}\n\ndata: {"token": "lo"}\n\n';

/** A token shaped like a JWT whose `exp` is `expiresIn` seconds away. */
function jwt(label: string, expiresIn = 3600): string {
  const claims = { exp: Math.floor(Date.now() / 1000) + expiresIn, label };
  const body = Buffer.from(JSON.stringify(claims)).toString("base64url");
  return `header.${body}.signature-${label}`;
}

const bearer = (token: string) => `Bearer ${token}`;

/** A token source that hands out `answers` in order and counts its calls. */
function source(...answers: unknown[]) {
  const state = { asked: 0 };
  const ask = (() => {
    state.asked += 1;
    const answer = answers[Math.min(state.asked, answers.length) - 1];
    if (answer instanceof Error) throw answer;
    return answer;
  }) as TokenSource;
  return { ask, state };
}

interface Seen {
  path: string;
  authorization: string | undefined;
}

type Answer = (seen: Seen) => { status: number; body?: string };

const servers: http.Server[] = [];

beforeEach(() => {
  // The client logs its 401 handling.
  vi.spyOn(console, "log").mockImplementation(() => {});
});

afterEach(() => {
  vi.restoreAllMocks();
  for (const server of servers.splice(0)) {
    server.closeAllConnections();
    server.close();
  }
});

/**
 * Serve `answer` over HTTP. A WebSocket upgrade is answered by the same
 * function: any status but 200 refuses it, and 200 accepts it.
 */
async function serve(answer: Answer) {
  const seen: Seen[] = [];
  const record = (request: http.IncomingMessage): Seen => {
    const entry = {
      path: (request.url ?? "").split("?")[0],
      authorization: request.headers.authorization,
    };
    seen.push(entry);
    return entry;
  };
  const server = http.createServer((request, response) => {
    request.resume();
    request.on("end", () => {
      const { status, body = "" } = answer(record(request));
      response.statusCode = status;
      response.setHeader("Connection", "close");
      response.setHeader(
        "Content-Type",
        body === STREAM ? "text/event-stream" : "application/json",
      );
      response.end(body);
    });
  });
  const sockets = new WebSocketServer({ noServer: true });
  server.on("upgrade", (request, socket, head) => {
    const { status } = answer(record(request));
    if (status !== 200) {
      socket.end(`HTTP/1.1 ${status} Refused\r\nContent-Length: 0\r\n\r\n`);
      return;
    }
    sockets.handleUpgrade(request, socket, head, (connection) => {
      connection.on("message", (data) => {
        const message = JSON.parse(data.toString());
        connection.send(
          message.type === "Hello"
            ? JSON.stringify({ type: "Welcome", payload: { format: "json" } })
            : JSON.stringify({
                type: "Success",
                messageId: message.messageId,
                payload: { data: ["things"] },
              }),
        );
      });
    });
  });
  servers.push(server);
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const port = (server.address() as AddressInfo).port;
  return {
    url: `http://127.0.0.1:${port}`,
    wsURL: `ws://127.0.0.1:${port}`,
    seen,
    sent: () => seen.map((entry) => entry.authorization),
  };
}

/** Answer 200 to a request carrying one of `tokens`, and 401 to any other. */
function accepting(tokens: string[], body = '{"collections":[]}'): Answer {
  const accepted = new Set(tokens.map(bearer));
  return ({ authorization }) =>
    accepted.has(authorization ?? "") ? { status: 200, body } : { status: 401 };
}

function client(url: string, tokenSource: TokenSource) {
  return new EkoDBClient({ baseURL: url, tokenSource, shouldRetry: false });
}

describe("a client with a token source", () => {
  it("sends the source's token and never requests the exchange", async () => {
    const token = jwt("only");
    const { ask, state } = source(token);
    const server = await serve(accepting([token]));
    const sdk = client(server.url, ask);

    expect(await sdk.listCollections()).toEqual([]);
    expect(await sdk.listCollections()).toEqual([]);

    expect(server.seen).toEqual([
      { path: COLLECTIONS, authorization: bearer(token) },
      { path: COLLECTIONS, authorization: bearer(token) },
    ]);
    expect(server.seen.some((entry) => entry.path === EXCHANGE)).toBe(false);
    // One token serves both requests.
    expect(state.asked).toBe(1);
    expect(sdk.getCachedToken()).toBe(token);
  });

  it("awaits a source that returns a promise", async () => {
    const token = jwt("awaited");
    const server = await serve(accepting([token]));

    await client(server.url, async () => token).listCollections();

    expect(server.sent()).toEqual([bearer(token)]);
  });

  it("asks the source once after a 401 and sends the request once more", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second);
    const server = await serve(accepting([second]));

    expect(await client(server.url, ask).listCollections()).toEqual([]);

    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(2);
  });

  it("returns a second 401 after exactly two sends", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second, jwt("third"));
    const server = await serve(accepting([]));

    const error = await client(server.url, ask)
      .listCollections()
      .catch((caught) => caught);

    expect(error).toBeInstanceOf(EkoDBApiError);
    expect(error.status).toBe(401);
    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(2);
    expect(String(error)).not.toContain(first);
    expect(String(error)).not.toContain(second);
    // The 401 was logged, without either token.
    const logged = JSON.stringify(vi.mocked(console.log).mock.calls);
    expect(logged).toContain("Authentication failed");
    expect(logged).not.toContain(first);
    expect(logged).not.toContain(second);
  });

  it("shares one replacement between requests rejected together", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second);
    const server = await serve(accepting([second]));
    const sdk = client(server.url, ask);
    // Every request below starts with the first token already cached.
    await sdk.refreshToken();

    await Promise.all(Array.from({ length: 8 }, () => sdk.listCollections()));

    expect(server.sent().filter((sent) => sent === bearer(first))).toHaveLength(
      8,
    );
    expect(
      server.sent().filter((sent) => sent === bearer(second)),
    ).toHaveLength(8);
    // The first ask, and one replacement for all eight.
    expect(state.asked).toBe(2);
  });

  it("asks a source that repeats a rejected token once for each rejected request", async () => {
    const only = jwt("only");
    const { ask, state } = source(only);
    const server = await serve(accepting([]));
    const sdk = client(server.url, ask);

    for (let request = 0; request < 3; request++) {
      const error = await sdk.listCollections().catch((caught) => caught);
      expect(error).toBeInstanceOf(EkoDBApiError);
      expect(error.status).toBe(401);
    }

    // The cached token never differs from the rejected one, so each request
    // asks once and is sent once more: the first ask, then one for each.
    expect(server.sent()).toEqual(Array(6).fill(bearer(only)));
    expect(state.asked).toBe(4);
  });

  it("replaces an expiring token before the next request", async () => {
    // Thirty seconds left is inside the 60-second margin.
    const [expiring, renewed] = [jwt("expiring", 30), jwt("renewed")];
    const { ask, state } = source(expiring, renewed);
    const server = await serve(accepting([expiring, renewed]));
    const sdk = client(server.url, ask);

    await sdk.listCollections();
    await sdk.listCollections();

    expect(server.sent()).toEqual([bearer(expiring), bearer(renewed)]);
    expect(state.asked).toBe(2);
  });

  it("keeps a token with no expiry claim", async () => {
    const { ask, state } = source("opaque-token");
    const server = await serve(accepting(["opaque-token"]));
    const sdk = client(server.url, ask);

    await sdk.listCollections();
    await sdk.listCollections();

    expect(state.asked).toBe(1);
  });

  it.each([
    ["throws", new Error("the issuer is down")],
    ["returns an empty string", ""],
    ["returns a blank string", "   "],
    ["returns null", null],
    ["returns undefined", undefined],
    ["returns a number", 7],
  ])(
    "fails the call and sends nothing when the source %s",
    async (_, answer) => {
      const { ask, state } = source(answer);
      const server = await serve(accepting([]));

      const error = await client(server.url, ask)
        .listCollections()
        .catch((caught) => caught);

      expect(error).toBeInstanceOf(Error);
      expect(error).not.toBeInstanceOf(EkoDBApiError);
      expect(String(error)).toMatch(/^Error: Token source /);
      expect(server.seen).toEqual([]);
      expect(state.asked).toBe(1);
    },
  );

  it("fails the call when the source fails after a 401", async () => {
    const first = jwt("first");
    const { ask } = source(first, new Error("the issuer is down"));
    const server = await serve(accepting([]));

    const error = await client(server.url, ask)
      .listCollections()
      .catch((caught) => caught);

    expect(String(error)).toBe(
      "Error: Token source failed: the issuer is down",
    );
    expect(String(error)).not.toContain(first);
    // The rejected token was sent once: there is no second send without a token.
    expect(server.sent()).toEqual([bearer(first)]);
  });

  it("does not send a rejected token again after the source failed to replace it", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(
      first,
      new Error("the issuer is down"),
      second,
    );
    const server = await serve(accepting([second]));
    const sdk = client(server.url, ask);

    await expect(sdk.listCollections()).rejects.toThrow(
      "Token source failed: the issuer is down",
    );
    expect(sdk.getCachedToken()).toBeNull();

    // The next request asks the source first: the refused token is not sent.
    await sdk.listCollections();
    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(3);
  });

  it("takes exactly one credential", () => {
    const { ask } = source(jwt("unused"));
    const url = "http://127.0.0.1:1";

    expect(
      () => new EkoDBClient({ baseURL: url, apiKey: "key", tokenSource: ask }),
    ).toThrow("apiKey and tokenSource are both set: configure exactly one");
    expect(() => new EkoDBClient({ baseURL: url })).toThrow(
      "apiKey or tokenSource is required",
    );
    expect(() => new EkoDBClient(url)).toThrow(
      "apiKey or tokenSource is required",
    );
    expect(
      () =>
        new EkoDBClient({
          baseURL: url,
          tokenSource: jwt("not a function") as unknown as TokenSource,
        }),
    ).toThrow(new TypeError("tokenSource must be a function"));
    // Either one alone is accepted, in both constructor forms.
    expect(new EkoDBClient(url, "key")).toBeInstanceOf(EkoDBClient);
    expect(new EkoDBClient({ baseURL: url, apiKey: "key" })).toBeInstanceOf(
      EkoDBClient,
    );
    expect(client(url, ask)).toBeInstanceOf(EkoDBClient);
  });

  it("opens streams with the source's token and retries a 401 once", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const request = { system_prompt: "system", message: "hi" };
    const server = await serve(accepting([second], STREAM));

    const plain = source(first, second);
    expect(
      await client(server.url, plain.ask).rawCompletionStream(request),
    ).toEqual({ content: "Hello" });
    expect(plain.state.asked).toBe(2);

    const progress: string[] = [];
    const withProgress = source(first, second);
    expect(
      await client(
        server.url,
        withProgress.ask,
      ).rawCompletionStreamWithProgress(request, (text) => progress.push(text)),
    ).toEqual({ content: "Hello" });
    expect(progress).toEqual(["Hel", "lo"]);

    expect(server.seen).toEqual(
      [first, second, first, second].map((token) => ({
        path: "/api/chat/complete/stream",
        authorization: bearer(token),
      })),
    );
  });

  it("opens a chat stream and a subscription with a replaced token", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const server = await serve(accepting([second], STREAM));

    for (const open of [
      (sdk: EkoDBClient) => sdk.chatMessageStream("chat", { message: "hi" }),
      (sdk: EkoDBClient) => sdk.subscribeSSE("things"),
    ]) {
      const { ask, state } = source(first, second);
      const stream = open(client(server.url, ask));
      await new Promise<void>((resolve) => stream.on("close", () => resolve()));
      expect(state.asked).toBe(2);
    }

    expect(server.seen).toEqual([
      { path: "/api/chat/chat/messages/stream", authorization: bearer(first) },
      { path: "/api/chat/chat/messages/stream", authorization: bearer(second) },
      { path: "/api/subscribe/things", authorization: bearer(first) },
      { path: "/api/subscribe/things", authorization: bearer(second) },
    ]);
  });

  it("refuses a stream rejected twice, after exactly two sends", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second, jwt("third"));
    const server = await serve(accepting([]));

    const error = await client(server.url, ask)
      .rawCompletionStream({ system_prompt: "system", message: "hi" })
      .catch((caught) => caught);

    expect(error.status).toBe(401);
    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(2);
  });
});

describe("a WebSocket opened by a client with a token source", () => {
  const sockets: WebSocketClient[] = [];
  const open = (sdk: EkoDBClient, wsURL: string) => {
    const socket = sdk.websocket(wsURL, { autoReconnect: false });
    sockets.push(socket);
    return socket;
  };

  afterEach(async () => {
    for (const socket of sockets.splice(0)) await socket.close();
  });

  it("authenticates the upgrade with the source's token", async () => {
    const token = jwt("only");
    const { ask, state } = source(token);
    const server = await serve(accepting([token]));

    const socket = open(client(server.url, ask), server.wsURL);

    expect(await socket.listCollections()).toEqual(["things"]);
    expect(server.seen).toEqual([
      { path: "/api/ws", authorization: bearer(token) },
    ]);
    expect(state.asked).toBe(1);
  });

  it("asks the source once after a refused upgrade and connects", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second);
    const server = await serve(accepting([second]));

    const socket = open(client(server.url, ask), server.wsURL);

    expect(await socket.listCollections()).toEqual(["things"]);
    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(2);
  });

  it("returns an upgrade refused twice, after exactly two attempts", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask, state } = source(first, second, jwt("third"));
    const server = await serve(accepting([]));

    const error = await open(client(server.url, ask), server.wsURL)
      .listCollections()
      .catch((caught) => caught);

    expect(String(error)).toBe("Error: Unexpected server response: 401");
    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
    expect(state.asked).toBe(2);
  });

  it("sends the upgrade once more even when the source repeats its token", async () => {
    const token = jwt("repeated");
    const { ask, state } = source(token);
    const server = await serve(accepting([]));

    await expect(
      open(client(server.url, ask), server.wsURL).listCollections(),
    ).rejects.toThrow("Unexpected server response: 401");

    expect(server.sent()).toEqual([bearer(token), bearer(token)]);
    expect(state.asked).toBe(2);
  });

  it("asks the source again when it reconnects", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    const { ask } = source(first, second);
    const server = await serve(accepting([first, second]));
    const sdk = client(server.url, ask);
    const socket = open(sdk, server.wsURL);

    await socket.listCollections();
    await socket.close();
    // The source renews the token; the next connect must carry the new one.
    sdk.clearTokenCache();
    await socket.listCollections();

    expect(server.sent()).toEqual([bearer(first), bearer(second)]);
  });

  it("fails the connect when the source fails, without an upgrade", async () => {
    const { ask } = source(new Error("the issuer is down"));
    const server = await serve(accepting([]));

    await expect(
      open(client(server.url, ask), server.wsURL).listCollections(),
    ).rejects.toThrow("Token source failed: the issuer is down");

    expect(server.seen).toEqual([]);
  });
});

describe("a client with an API key", () => {
  it("still exchanges its key, and shares one exchange after a 401", async () => {
    const [first, second] = [jwt("first"), jwt("second")];
    let exchanges = 0;
    const server = await serve(({ path, authorization }) => {
      if (path === EXCHANGE) {
        exchanges += 1;
        return {
          status: 200,
          body: JSON.stringify({ token: exchanges === 1 ? first : second }),
        };
      }
      return authorization === bearer(second)
        ? { status: 200, body: '{"collections":[]}' }
        : { status: 401 };
    });
    const sdk = new EkoDBClient({
      baseURL: server.url,
      apiKey: "an-api-key",
      shouldRetry: false,
    });
    await sdk.init();

    await Promise.all(Array.from({ length: 4 }, () => sdk.listCollections()));

    expect(server.seen[0]).toEqual({
      path: EXCHANGE,
      authorization: undefined,
    });
    expect(exchanges).toBe(2);
  });

  it("still sends a cached token that is about to expire", async () => {
    // Thirty seconds left: a token source would be asked for another first.
    const expiring = jwt("expiring", 30);
    let exchanges = 0;
    const server = await serve(({ path, authorization }) => {
      if (path === EXCHANGE) {
        exchanges += 1;
        return { status: 200, body: JSON.stringify({ token: expiring }) };
      }
      return authorization === bearer(expiring)
        ? { status: 200, body: '{"collections":[]}' }
        : { status: 401 };
    });
    const sdk = new EkoDBClient({
      baseURL: server.url,
      apiKey: "an-api-key",
      shouldRetry: false,
    });

    await sdk.listCollections();
    await sdk.listCollections();

    expect(server.seen.map((entry) => entry.path)).toEqual([
      EXCHANGE,
      COLLECTIONS,
      COLLECTIONS,
    ]);
    expect(exchanges).toBe(1);
  });

  it("still keeps its token when the exchange fails after a 401", async () => {
    const first = jwt("first");
    let exchanges = 0;
    const server = await serve(({ path }) => {
      if (path !== EXCHANGE) return { status: 401 };
      exchanges += 1;
      return exchanges === 1
        ? { status: 200, body: JSON.stringify({ token: first }) }
        : { status: 500 };
    });
    const sdk = new EkoDBClient({
      baseURL: server.url,
      apiKey: "an-api-key",
      shouldRetry: false,
    });

    await expect(sdk.listCollections()).rejects.toThrow();

    expect(exchanges).toBe(2);
    expect(sdk.getCachedToken()).toBe(first);
  });

  /** Exchanges answer `first` then `second`; only `second` is accepted. */
  async function acceptingTheSecondExchange() {
    const [first, second] = [jwt("first"), jwt("second")];
    const counted = { exchanges: 0 };
    const server = await serve(({ path, authorization }) => {
      if (path === EXCHANGE) {
        counted.exchanges += 1;
        return {
          status: 200,
          body: JSON.stringify({
            token: counted.exchanges === 1 ? first : second,
          }),
        };
      }
      return authorization === bearer(second)
        ? { status: 200, body: STREAM }
        : { status: 401 };
    });
    const sdk = new EkoDBClient({ baseURL: server.url, apiKey: "an-api-key" });
    return { server, sdk, counted, first };
  }

  it("still gets a 401 to a stream open back at once", async () => {
    const { server, sdk, counted, first } = await acceptingTheSecondExchange();

    await expect(
      sdk.rawCompletionStream({ system_prompt: "system", message: "hi" }),
    ).rejects.toThrow("401");

    // One exchange and one open: a second exchange would have been accepted.
    expect(counted.exchanges).toBe(1);
    expect(server.sent()).toEqual([undefined, bearer(first)]);
  });

  it("still does not send a refused upgrade again", async () => {
    const { server, sdk, counted, first } = await acceptingTheSecondExchange();
    const socket = sdk.websocket(server.wsURL, { autoReconnect: false });

    await expect(socket.listCollections()).rejects.toThrow("401");
    await socket.close();

    expect(counted.exchanges).toBe(1);
    expect(server.sent()).toEqual([undefined, bearer(first)]);
  });
});
