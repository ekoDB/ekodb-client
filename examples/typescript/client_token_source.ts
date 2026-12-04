/**
 * Token Source Example
 *
 * Authenticates with tokens from a function of your own instead of an API key.
 * The client never holds the key and never requests /api/auth/token itself: it
 * calls the function when it has no token, when the cached one is about to
 * expire, and once after a 401.
 *
 * In production the token comes from a service that keeps the API key. Here the
 * example plays that service, by exchanging the key itself.
 *
 * Run with: npx ts-node client_token_source.ts
 */

import * as dotenv from "dotenv";
import * as path from "path";
import { fileURLToPath } from "url";
import { EkoDBClient } from "@ekodb/ekodb-client";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
dotenv.config({ path: path.resolve(__dirname, "../.env") });

const baseURL = process.env.API_BASE_URL ?? "http://localhost:8080";

/** Stand in for the service that issues tokens: exchange the API key. */
async function issueToken(): Promise<string> {
  const apiKey =
    process.env.API_BASE_KEY ?? "a-test-api-key-from-ekodb-0123456789";
  const response = await fetch(`${baseURL}/api/auth/token`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ api_key: apiKey }),
  });
  if (!response.ok) throw new Error(`token issue failed (${response.status})`);
  const { token } = (await response.json()) as { token: string };
  return token;
}

async function main() {
  console.log("=== Token Source Example ===\n");

  // No apiKey: the client asks issueToken for every token it needs.
  const client = new EkoDBClient({ baseURL, tokenSource: issueToken });

  const collections = await client.listCollections();
  console.log(
    `✓ Listed ${collections.length} collections with a token from the source`,
  );

  // The source is asked again once the cache is cleared.
  client.clearTokenCache();
  await client.listCollections();
  console.log("✓ Asked the source for a new token after clearing the cache");

  console.log("\n✓ Token source example complete");
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
