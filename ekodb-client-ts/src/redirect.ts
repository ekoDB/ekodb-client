/**
 * Redirect handling shared by every HTTP and WebSocket call.
 *
 * The token exchange carries the API key in its body and every other call
 * carries a bearer token, so a redirect is followed only where neither can
 * reach a server the caller did not name.
 */

/**
 * What the client does when a server answers a request with a redirect.
 *
 * - `"same-origin"` (default): follow up to 10 redirects that stay on the
 *   origin (scheme, host and port) of the request. A redirect that leaves the
 *   origin is refused.
 * - `"never"`: follow no redirect.
 */
export type RedirectPolicy = "same-origin" | "never";

/** The kind of request, which decides whether its redirect is followed. */
export type RedirectGuard =
  | RedirectPolicy
  | "token-exchange"
  | "admin-token-exchange"
  | "admin";

/** The most redirects one request follows. */
export const MAX_REDIRECTS = 10;

const tokenReason =
  "the token exchange is never redirected; set the base URL to the address the server answers on";

const reasons = {
  "token-exchange": tokenReason,
  "admin-token-exchange": tokenReason,
  admin:
    "admin requests are never redirected; set the base URL to the address the server answers on",
  websocket:
    "a WebSocket upgrade is never redirected; use the address the server answers on",
  never: "the redirect policy follows no redirect",
  origin:
    "the redirect leaves the origin of the request; set the base URL to the address the server answers on",
  count: "too many redirects",
  unreadable: "the server named an address that cannot be read",
  hidden:
    "a browser hides where a redirect points, so none is followed there; set the base URL to the address the server answers on",
};

/** The guards of an admin client, whose refusals name an origin only. */
const originOnly = (guard: RedirectGuard) =>
  guard === "admin" || guard === "admin-token-exchange";

const isRedirect = (status: number) =>
  [301, 302, 303, 307, 308].includes(status);

/** The URL a `Location` header names, or undefined when it cannot be read. */
function resolveLocation(location: string, base: string): URL | undefined {
  try {
    return new URL(location, base);
  } catch {
    return undefined;
  }
}

/**
 * A redirect target as an error may show it: no user information, query or
 * fragment. A target an admin client was given, its token exchange included, is
 * shown as its origin alone, because an admin path can name a key.
 */
function shownTarget(target: URL | undefined, withoutPath = false): string {
  if (!target) return "an unreadable address";
  if (!target.host) return `a ${target.protocol} address`;
  return `${target.protocol}//${target.host}${withoutPath ? "" : target.pathname}`;
}

const refusal = (status: number, target: string, reason: string) =>
  `Refused to follow a redirect (HTTP ${status}) to ${target}: ${reason}`;

/**
 * The message for a WebSocket upgrade answered with a redirect, or undefined
 * when the answer is something else.
 */
export function upgradeRefusal(
  url: string,
  status: number,
  location: string | undefined,
): string | undefined {
  if (!isRedirect(status) || location === undefined) return undefined;
  return refusal(
    status,
    shownTarget(resolveLocation(location, url)),
    reasons.websocket,
  );
}

/**
 * `fetch` under a redirect guard. Redirects are read and followed here, so that
 * none leaves the origin of the request. A refused redirect throws
 * `refused(status, message)`.
 *
 * A browser hides the status and target of a redirect from the page, so none can
 * be checked there: every redirect is refused, with status 0, and nothing is
 * sent a second time.
 */
export async function fetchGuarded(
  url: string,
  init: RequestInit,
  guard: RedirectGuard,
  refused: (status: number, message: string) => Error,
): Promise<Response> {
  let target = url;
  let options = init;
  for (let followed = 0; ; followed++) {
    const response = await fetch(target, { ...options, redirect: "manual" });
    if (response.type === "opaqueredirect") {
      const reason = guard === "same-origin" ? reasons.hidden : reasons[guard];
      throw refused(0, refusal(0, "an address this environment hides", reason));
    }
    if (!isRedirect(response.status)) return response;
    const location = response.headers.get("location");
    if (location === null) return response;
    // Free the connection; the redirect's body is not read.
    await response.body?.cancel().catch(() => undefined);

    const next = resolveLocation(location, target);
    const reason =
      guard !== "same-origin"
        ? reasons[guard]
        : next === undefined
          ? reasons.unreadable
          : next.origin !== new URL(url).origin
            ? reasons.origin
            : followed >= MAX_REDIRECTS
              ? reasons.count
              : undefined;
    if (next === undefined || reason !== undefined)
      throw refused(
        response.status,
        refusal(
          response.status,
          shownTarget(next, originOnly(guard)),
          reason ?? reasons.unreadable,
        ),
      );

    next.username = "";
    next.password = "";
    target = next.href;
    options = redirected(options, response.status);
  }
}

/** The request a followed redirect sends, as `fetch` itself would build it. */
function redirected(init: RequestInit, status: number): RequestInit {
  const method = (init.method ?? "GET").toUpperCase();
  const becomesGet =
    (status === 303 && method !== "GET" && method !== "HEAD") ||
    ((status === 301 || status === 302) && method === "POST");
  if (!becomesGet) return init;
  const headers = new Headers(init.headers);
  headers.delete("content-type");
  headers.delete("content-length");
  return {
    ...init,
    method: "GET",
    body: undefined,
    headers: Object.fromEntries(headers.entries()),
  };
}
