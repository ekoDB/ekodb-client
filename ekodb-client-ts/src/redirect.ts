/**
 * No HTTP or WebSocket call follows a redirect.
 *
 * The token exchange carries the API key in its body and every other call
 * carries a bearer token, so every 3xx answer is refused, and so is an answer
 * a `fetch` brings back from a redirect it followed.
 */

const reason =
  "redirects are not followed; use an address the server answers without a redirect";

/** Whether an answer is a redirect: any 3xx. */
export const isRedirect = (status: number) => status >= 300 && status < 400;

/** The URL a `Location` header names, or undefined when it cannot be read. */
function resolveLocation(location: string, base?: string): URL | undefined {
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

/** The refusal where the environment does not say what the target was. */
const hiddenRefusal = refusal(0, "an address this environment hides");

/** A URL without its fragment, or undefined when it cannot be read. */
function withoutFragment(url: string, base?: string): URL | undefined {
  const read = resolveLocation(url, base);
  if (read) read.hash = "";
  return read;
}

/**
 * The refusal for an answer a redirect already brought, or undefined for any
 * other answer. A `fetch` other than the platform's may ignore
 * `redirect: "manual"`; it shows by `redirected`, or by the answer's address,
 * where it reports either.
 */
function followedRefusal(
  url: string,
  response: Response,
  originOnly: boolean,
): string | undefined {
  // A relative `url` resolves against the page, where there is one.
  const page = (globalThis as { location?: { href: string } }).location?.href;
  const asked = withoutFragment(url, page);
  const answered = response.url ? withoutFragment(response.url) : undefined;
  const elsewhere = asked && answered && asked.href !== answered.href;
  if (response.redirected !== true && !elsewhere) return undefined;
  return answered
    ? refusal(0, shownTarget(answered, originOnly))
    : hiddenRefusal;
}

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
 * the refusal has status 0 and names no target. An answer that arrives already
 * redirected throws too, with status 0: the redirected request has been sent by
 * then, and refusing the answer cannot un-send it.
 */
export async function fetchUnredirected(
  url: string,
  init: RequestInit,
  originOnly: boolean,
  refused: (status: number, message: string) => Error,
): Promise<Response> {
  const response = await fetch(url, { ...init, redirect: "manual" });
  if (response.type === "opaqueredirect") throw refused(0, hiddenRefusal);
  let status = 0;
  let message = followedRefusal(url, response, originOnly);
  if (message === undefined) {
    if (!isRedirect(response.status)) return response;
    status = response.status;
    message = redirectRefusal(
      url,
      status,
      response.headers.get("location"),
      originOnly,
    );
  }
  // Free the connection; the refused answer's body is not read.
  await response.body?.cancel().catch(() => undefined);
  throw refused(status, message);
}
