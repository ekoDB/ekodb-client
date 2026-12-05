/**
 * The TLS handshake of the SDK's own connections, observed from a loopback
 * peer (#467). The SDK configures no TLS: the groups offered are the executing
 * Node's, which prefers hybrid X25519MLKEM768 from OpenSSL 3.5 on.
 */
import net from "node:net";
import { describe, expect, it } from "vitest";

import { EkoDBClient } from "./client";

const X25519MLKEM768 = 0x11ec;
const X25519 = 0x001d;
const SECP256R1 = 0x0017;
const SUPPORTED_GROUPS = 10;

const [major, minor] = process.versions.openssl.split(".").map(Number);
const hybridRuntime = major > 3 || (major === 3 && minor >= 5);

/** The groups a ClientHello record body offers in supported_groups. */
function offeredGroups(record: Buffer): number[] {
  expect(record[0], "not a ClientHello").toBe(1);
  let at = 4 + 2 + 32; // handshake header, version, random
  at += 1 + record.readUInt8(at); // session id
  at += 2 + record.readUInt16BE(at); // cipher suites
  at += 1 + record.readUInt8(at); // compression methods
  const end = at + 2 + record.readUInt16BE(at);
  at += 2;
  while (at < end) {
    const length = record.readUInt16BE(at + 2);
    if (record.readUInt16BE(at) === SUPPORTED_GROUPS) {
      const groups: number[] = [];
      for (let i = at + 6; i < at + 4 + length; i += 2) {
        groups.push(record.readUInt16BE(i));
      }
      return groups;
    }
    at += 4 + length;
  }
  return [];
}

/** Make `call` against a peer that reads one ClientHello and hangs up. */
async function captureGroups(
  call: (port: number) => Promise<unknown>,
): Promise<number[]> {
  let capture: (record: Buffer) => void;
  const hello = new Promise<Buffer>((resolve) => (capture = resolve));
  const server = net.createServer((socket) => {
    let received = Buffer.alloc(0);
    socket.on("error", () => {});
    socket.on("data", (chunk: Buffer) => {
      received = Buffer.concat([received, chunk]);
      if (received.length < 5) return;
      const length = received.readUInt16BE(3);
      if (received.length < 5 + length) return;
      expect(received[0], "not a TLS handshake record").toBe(22);
      capture(received.subarray(5, 5 + length));
      socket.destroy();
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "localhost", resolve));
  try {
    const { port } = server.address() as net.AddressInfo;
    const outcome = call(port).then(
      () => "succeeded",
      () => "failed",
    );
    const record = await hello;
    expect(await outcome).toBe("failed");
    return offeredGroups(record);
  } finally {
    server.close();
  }
}

function client(baseURL: string) {
  return new EkoDBClient({
    baseURL,
    tokenSource: async () => "synthetic-token",
    shouldRetry: false,
    timeout: 5000,
  });
}

const connections: [string, (port: number) => Promise<unknown>][] = [
  [
    "HTTP",
    (port) => client(`https://localhost:${port}`).findById("fixture", "record"),
  ],
  [
    "WebSocket",
    async (port) => {
      const socket = client(`https://localhost:${port}`).websocket(
        `wss://localhost:${port}`,
      );
      try {
        await socket.findAll("fixture");
      } finally {
        socket.close();
      }
    },
  ],
];

describe("default TLS handshake", () => {
  it.each(connections)(
    "%s offers the runtime's groups, hybrid first from OpenSSL 3.5",
    async (_, call) => {
      const groups = await captureGroups(call);
      expect(groups).toContain(X25519);
      expect(groups).toContain(SECP256R1);
      if (hybridRuntime) {
        expect(groups[0]).toBe(X25519MLKEM768);
      } else {
        expect(groups).not.toContain(X25519MLKEM768);
      }
    },
  );
});
