import http from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it, vi } from "vitest";
import { EkoDBClient } from "./client";

const client = (
  tokenSource: () => Promise<string> = async () => "fixture-token",
) => new EkoDBClient({ baseURL: "https://example.test", tokenSource });

function observe(stream: ReturnType<EkoDBClient["subscribeSSE"]>) {
  const close = vi.fn();
  const error = vi.fn();
  const event = vi.fn();
  stream.on("close", close).on("error", error).on("event", event);
  return { close, error, event };
}

function fixture() {
  let source!: ReadableStreamDefaultController<Uint8Array>;
  const cancel = vi.fn();
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      source = controller;
    },
    cancel,
  });
  const getReader = body.getReader.bind(body);
  let reader!: ReadableStreamDefaultReader<Uint8Array>;
  vi.spyOn(body, "getReader").mockImplementation(() => {
    reader = getReader();
    vi.spyOn(reader, "cancel");
    vi.spyOn(reader, "releaseLock");
    return reader;
  });
  const fetch = vi.fn().mockResolvedValue(new Response(body));
  vi.stubGlobal("fetch", fetch);
  return { body, source, cancel, fetch, reader: () => reader };
}

const mutation =
  'event: mutation\ndata: {"collection":"orders","event":"insert","record_ids":["r1"],"timestamp":"t1"}\n\n';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("SSE cancellation", () => {
  it("closes an already-aborted subscription without connecting", async () => {
    const fetch = vi.fn();
    vi.stubGlobal("fetch", fetch);
    const controller = new AbortController();
    controller.abort();
    const stream = client().subscribeSSE("orders", {
      signal: controller.signal,
    });
    const seen = observe(stream);
    await vi.waitFor(() => expect(seen.close).toHaveBeenCalledTimes(1));
    stream.close();
    expect(seen.close).toHaveBeenCalledTimes(1);
    expect(seen.error).not.toHaveBeenCalled();
    expect(fetch).not.toHaveBeenCalled();
  });

  it("does not connect when closed during token acquisition", async () => {
    let resolve!: (token: string) => void;
    const token = new Promise<string>((done) => {
      resolve = done;
    });
    const source = vi.fn(() => token);
    const fetch = vi.fn();
    vi.stubGlobal("fetch", fetch);
    const stream = client(source).subscribeSSE("orders");
    const seen = observe(stream);
    await vi.waitFor(() => expect(source).toHaveBeenCalled());
    stream.close();
    resolve("fixture-token");
    await token;
    await new Promise((done) => setTimeout(done, 0));
    expect(fetch).not.toHaveBeenCalled();
    expect(seen.close).toHaveBeenCalledTimes(1);
    expect(seen.error).not.toHaveBeenCalled();
  });

  it("aborts an in-flight connection without an error event", async () => {
    let signal!: AbortSignal;
    const fetch = vi.fn(
      (_url, init: RequestInit) =>
        new Promise<Response>((_resolve, reject) => {
          signal = init.signal!;
          signal.addEventListener("abort", () => reject(signal.reason), {
            once: true,
          });
        }),
    );
    vi.stubGlobal("fetch", fetch);
    const controller = new AbortController();
    const remove = vi.spyOn(controller.signal, "removeEventListener");
    const stream = client().subscribeSSE("orders", {
      signal: controller.signal,
    });
    const seen = observe(stream);
    await vi.waitFor(() => expect(fetch).toHaveBeenCalledTimes(1));
    controller.abort("navigation");
    await vi.waitFor(() => expect(signal.aborted).toBe(true));
    expect(seen.close).toHaveBeenCalledTimes(1);
    expect(seen.error).not.toHaveBeenCalled();
    expect(remove).toHaveBeenCalledWith("abort", expect.any(Function));
  });

  it.each(["idle", "mid-stream", "close"])(
    "cancels the %s reader and releases its lock",
    async (mode) => {
      const f = fixture();
      const controller = new AbortController();
      const remove = vi.spyOn(controller.signal, "removeEventListener");
      const options = { signal: controller.signal };
      const stream = client().subscribeSSE("orders", options);
      const seen = observe(stream);
      await vi.waitFor(() => expect(f.body.locked).toBe(true));
      if (mode === "mid-stream") {
        f.source.enqueue(new TextEncoder().encode(mutation));
        await vi.waitFor(() => expect(seen.event).toHaveBeenCalledTimes(1));
      }
      if (mode === "close") {
        // Reusing the options object must not strand the original listener.
        options.signal = new AbortController().signal;
        stream.close();
      } else controller.abort();
      stream.close();
      controller.abort();
      await vi.waitFor(() => expect(f.body.locked).toBe(false));
      expect(f.reader().cancel).toHaveBeenCalledTimes(1);
      expect(f.reader().releaseLock).toHaveBeenCalledTimes(1);
      expect(f.cancel).toHaveBeenCalledTimes(1);
      expect((f.fetch.mock.calls[0][1] as RequestInit).signal?.aborted).toBe(
        true,
      );
      expect(remove).toHaveBeenCalledWith("abort", expect.any(Function));
      expect(seen.close).toHaveBeenCalledTimes(1);
      expect(seen.error).not.toHaveBeenCalled();
    },
  );

  it("stops buffered events when a listener closes the stream", async () => {
    const f = fixture();
    const stream = client().subscribeSSE("orders");
    const seen = observe(stream);
    stream.on("event", () => stream.close());
    await vi.waitFor(() => expect(f.body.locked).toBe(true));
    f.source.enqueue(new TextEncoder().encode(mutation + mutation));
    await vi.waitFor(() => expect(f.body.locked).toBe(false));
    expect(seen.event).toHaveBeenCalledTimes(1);
    expect(seen.close).toHaveBeenCalledTimes(1);
  });

  it("cancels a response arriving after close", async () => {
    const f = fixture();
    let resolve!: (response: Response) => void;
    f.fetch.mockImplementation(
      () =>
        new Promise<Response>((done) => {
          resolve = done;
        }),
    );
    const stream = client().subscribeSSE("orders");
    const seen = observe(stream);
    await vi.waitFor(() => expect(f.fetch).toHaveBeenCalledTimes(1));
    stream.close();
    resolve(new Response(f.body));
    await vi.waitFor(() => expect(f.cancel).toHaveBeenCalledTimes(1));
    expect(f.body.locked).toBe(false);
    expect(seen.close).toHaveBeenCalledTimes(1);
    expect(seen.error).not.toHaveBeenCalled();
  });

  it.each(["EOF", "read failure"])(
    "releases the reader and abort listener on %s",
    async (mode) => {
      const f = fixture();
      const controller = new AbortController();
      const remove = vi.spyOn(controller.signal, "removeEventListener");
      const stream = client().subscribeSSE("orders", {
        signal: controller.signal,
      });
      const seen = observe(stream);
      await vi.waitFor(() => expect(f.body.locked).toBe(true));
      if (mode === "EOF") f.source.close();
      else f.source.error(new Error("broken stream"));
      await vi.waitFor(() => expect(f.body.locked).toBe(false));
      controller.abort();
      stream.close();
      expect(seen.close).toHaveBeenCalledTimes(1);
      expect(seen.error).toHaveBeenCalledTimes(mode === "EOF" ? 0 : 1);
      expect(f.reader().releaseLock).toHaveBeenCalledTimes(1);
      expect(remove).toHaveBeenCalledWith("abort", expect.any(Function));
    },
  );
});

it.each(["idle", "mid-stream"])(
  "releases the real HTTP connection on %s abort",
  async (mode) => {
    const disconnected = vi.fn();
    let response!: http.ServerResponse;
    const server = http.createServer((_request, res) => {
      response = res;
      res.writeHead(200, { "Content-Type": "text/event-stream" });
      res.flushHeaders();
      res.on("close", disconnected);
    });
    const controller = new AbortController();
    try {
      await new Promise<void>((resolve) =>
        server.listen(0, "127.0.0.1", resolve),
      );
      const sdk = new EkoDBClient({
        baseURL: `http://127.0.0.1:${(server.address() as AddressInfo).port}`,
        tokenSource: async () => "fixture-token",
      });
      const stream = sdk.subscribeSSE("orders", { signal: controller.signal });
      const seen = observe(stream);
      await vi.waitFor(() => expect(response).toBeDefined());
      if (mode === "mid-stream") {
        response.write(mutation);
        await vi.waitFor(() => expect(seen.event).toHaveBeenCalledTimes(1));
      }
      controller.abort();
      await vi.waitFor(() => expect(disconnected).toHaveBeenCalledTimes(1));
      expect(seen.close).toHaveBeenCalledTimes(1);
      expect(seen.error).not.toHaveBeenCalled();
    } finally {
      controller.abort();
      server.closeAllConnections();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  },
);
