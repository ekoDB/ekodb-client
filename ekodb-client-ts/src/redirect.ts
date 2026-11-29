/**
 * No HTTP or WebSocket call follows a redirect.
 *
 * The token exchange carries the API key in its body and every other call
 * carries a bearer token, so every 3xx answer is refused.
 */

const reason =
  "redirects are not followed; use an address the server answers without a redirect";

/** Whether an answer is a redirect: any 3xx. */
export const isRedirect = (status: number) => status >= 300 && status < 400;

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
 * fragment. With `originOnly` it is the origin alone, for an admin client,
 * because an admin path can name a key.
 */
function shownTarget(target: URL | undefined, originOnly: boolean): string {
  if (!target) return "an unreadable address";
  if (!target.host) return `a ${target.protocol} address`;
  return `${target.protocol}//${target.host}${originOnly ? "" : target.pathname}`;
}

const refusal = (status: number, target: string) =>
  `Refused to follow a redirect (HTTP ${status}) to ${target}: ${reason}`;

/** The message for a redirect that answered a request to `url`. */
export function redirectRefusal(
  url: string,
  status: number,
  location: string | null | undefined,
  originOnly = false,
): string {
  const target =
    location === null || location === undefined
      ? undefined
      : resolveLocation(location, url);
  return refusal(status, shownTarget(target, originOnly));
}

/**
 * `fetch` that follows no redirect: a 3xx answer throws
 * `refused(status, message)`.
 *
 * A browser hides the status and target of a redirect from the page, so there
 * the refusal has status 0 and names no target.
 */
export async function fetchUnredirected(
  url: string,
  init: RequestInit,
  originOnly: boolean,
  refused: (status: number, message: string) => Error,
): Promise<Response> {
  const response = await fetch(url, { ...init, redirect: "manual" });
  if (response.type === "opaqueredirect")
    throw refused(0, refusal(0, "an address this environment hides"));
  if (!isRedirect(response.status)) return response;
  const message = redirectRefusal(
    url,
    response.status,
    response.headers.get("location"),
    originOnly,
  );
  // Free the connection; the redirect's body is not read.
  await response.body?.cancel().catch(() => undefined);
  throw refused(response.status, message);
}
