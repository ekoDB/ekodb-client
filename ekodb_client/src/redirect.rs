//! Redirect handling shared by every HTTP and WebSocket call.
//!
//! The token exchange carries the API key in its body and every other call
//! carries a bearer token, so a redirect is followed only where neither can
//! reach a server the caller did not name, and only where the request arrives
//! as it was sent.

use crate::error::Error;
use std::fmt;
use url::Url;

/// The most redirects one request follows.
const MAX_REDIRECTS: usize = 10;

/// What the client does when a server answers a request with a redirect.
///
/// Set it with
/// [`ClientBuilder::redirect_policy`](crate::ClientBuilder::redirect_policy).
/// Whatever the policy, the token exchange and the
/// [`AdminClient`](crate::admin::AdminClient) never follow a redirect, and a
/// WebSocket upgrade is never redirected.
///
/// A refused redirect is an [`Error::Api`] carrying the redirect status, whose
/// message names the target without its user information, query or fragment.
/// It is never retried.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RedirectPolicy {
    /// Follow up to 10 redirects that stay on the origin (scheme, host and
    /// port) of the request. A redirect that leaves the origin is refused, and
    /// so is a 301, 302 or 303 answering anything other than `GET` or `HEAD`,
    /// which would change the request: only a 307 or 308 keeps its method and
    /// body. The server that answered with the redirect received the request
    /// and may already have acted on it, so do not assume a refused write was
    /// not applied.
    #[default]
    SameOrigin,
    /// Follow no redirect.
    Never,
}

/// The kind of request a redirect answered, which decides whether it is followed.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Guard {
    /// The token exchange, whose body is the API key.
    TokenExchange,
    /// The token exchange of an admin client.
    AdminTokenExchange,
    /// An admin request.
    Admin,
    /// Every other request.
    Data(RedirectPolicy, Sends),
}

/// The method a data request is sent with, which decides whether a 301, 302 or
/// 303 leaves it as it is. A redirect policy is not told the method, so each of
/// these has a `reqwest` client of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sends {
    /// `GET`, which stays a `GET` through every redirect. A `HEAD` belongs
    /// here too, because it stays a `HEAD`; no data request is one.
    Get,
    /// Any method but `GET` and `HEAD`: a 301, 302 or 303 would change it or
    /// drop its body.
    Other,
}

#[derive(Debug, Clone, Copy)]
enum Reason {
    TokenExchange,
    Admin,
    WebSocket,
    Never,
    OtherOrigin,
    ChangesRequest,
    TooMany,
}

impl Reason {
    fn text(self) -> &'static str {
        match self {
            Reason::TokenExchange => {
                "the token exchange is never redirected; set the base URL to the address \
                 the server answers on"
            }
            Reason::Admin => {
                "admin requests are never redirected; set the base URL to the address the \
                 server answers on"
            }
            Reason::WebSocket => {
                "a WebSocket upgrade is never redirected; use the address the server answers on"
            }
            Reason::Never => "the redirect policy follows no redirect",
            Reason::OtherOrigin => {
                "the redirect leaves the origin of the request; set the base URL to the \
                 address the server answers on"
            }
            Reason::ChangesRequest => {
                "the redirect would change the request to a GET without its body; the \
                 server or a proxy in front of it must answer this address without that \
                 redirect"
            }
            Reason::TooMany => "too many redirects",
        }
    }
}

/// A redirect the client did not follow.
#[derive(Debug)]
pub(crate) struct Refused {
    status: u16,
    target: String,
    reason: Reason,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Refused to follow a redirect (HTTP {}) to {}: {}",
            self.status,
            self.target,
            self.reason.text()
        )
    }
}

impl std::error::Error for Refused {}

impl From<&Refused> for Error {
    fn from(refused: &Refused) -> Self {
        Error::api(refused.status, refused.to_string())
    }
}

/// A redirect target as an error may show it: no user information, query or
/// fragment. A target an admin client was given, its token exchange included,
/// is shown as its origin alone, because an admin path can name a key.
fn shown(target: &Url, guard: Option<Guard>) -> String {
    if !target.has_host() {
        return format!("a {}: address", target.scheme());
    }
    let mut shown = target.clone();
    // Both fail only for a URL without a host, which returned above.
    if shown.set_username("").is_err() || shown.set_password(None).is_err() {
        return format!("a {}: address", target.scheme());
    }
    shown.set_query(None);
    shown.set_fragment(None);
    if matches!(guard, Some(Guard::Admin | Guard::AdminTokenExchange)) {
        shown.set_path("");
    }
    shown.to_string()
}

/// Whether two URLs have the same scheme, host and port. `Url` lowercases the
/// scheme and a host name, writes an IPv6 address in one form and drops a
/// default port, so each of those spellings compares equal.
fn same_origin(a: &Url, b: &Url) -> bool {
    a.origin() == b.origin()
}

fn is_redirect(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

/// Whether a redirect with this status may send another request than the one
/// it answered: another method, or no body.
fn changes_request(status: u16) -> bool {
    matches!(status, 301..=303)
}

/// The redirect policy of a `reqwest` client that sends requests of one kind.
pub(crate) fn policy(guard: Guard) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        let first = attempt.previous().first();
        let reason = match guard {
            Guard::TokenExchange | Guard::AdminTokenExchange => Some(Reason::TokenExchange),
            Guard::Admin => Some(Reason::Admin),
            Guard::Data(RedirectPolicy::Never, _) => Some(Reason::Never),
            // Every hop is compared with the first URL, because the libraries
            // do not keep the token off another origin:
            // - reqwest 0.12.28 removes `Authorization` only when a hop changes
            //   host or port from the one before it (`remove_sensitive_headers`
            //   in its `src/redirect.rs`), so a change of scheme alone keeps it;
            // - tower-http 0.6.11, whose `FollowRedirect` reqwest follows with,
            //   builds each hop from a copy of the first request's headers
            //   (`*req.headers_mut() = this.headers.clone()` in its
            //   `src/follow_redirect/mod.rs`), so a second hop on another origin
            //   gets the removed header back.
            Guard::Data(RedirectPolicy::SameOrigin, sends) => {
                if !first.is_some_and(|first| same_origin(first, attempt.url())) {
                    Some(Reason::OtherOrigin)
                } else if sends == Sends::Other && changes_request(attempt.status().as_u16()) {
                    Some(Reason::ChangesRequest)
                } else if attempt.previous().len() > MAX_REDIRECTS {
                    Some(Reason::TooMany)
                } else {
                    None
                }
            }
        };
        match reason {
            Some(reason) => {
                let refused = Refused {
                    status: attempt.status().as_u16(),
                    target: shown(attempt.url(), Some(guard)),
                    reason,
                };
                attempt.error(refused)
            }
            None => attempt.follow(),
        }
    })
}

/// The refusal inside a `reqwest` error that one of these policies raised.
pub(crate) fn refusal(error: &reqwest::Error) -> Option<&Refused> {
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        if let Some(refused) = cause.downcast_ref::<Refused>() {
            return Some(refused);
        }
        source = cause.source();
    }
    None
}

/// The error for an answer to the token exchange that is a redirect the HTTP
/// client left unfollowed, or that came from another URL because it followed
/// one.
///
/// A 307 or 308 reaches this from every client: `reqwest` cannot replay the
/// streamed body, so it returns the answer without asking the redirect policy.
/// A 301, 302 or 303 is refused by the policy of
/// [`Client`](crate::Client) and [`AdminClient`](crate::admin::AdminClient),
/// and reaches this only through an [`AuthManager`](crate::AuthManager) built
/// on a caller's own HTTP client.
pub(crate) fn token_answer(
    response: &reqwest::Response,
    sent_to: &Url,
    guard: Guard,
) -> Option<Error> {
    let status = response.status().as_u16();
    if is_redirect(status) {
        let location = response.headers().get(reqwest::header::LOCATION)?;
        let target = location
            .to_str()
            .ok()
            .and_then(|location| response.url().join(location).ok());
        let refused = Refused {
            status,
            target: target.map_or_else(
                || "an unreadable address".to_string(),
                |target| shown(&target, Some(guard)),
            ),
            reason: Reason::TokenExchange,
        };
        return Some(Error::from(&refused));
    }
    // Compared with their paths, whatever the guard shows.
    (shown(response.url(), None) != shown(sent_to, None)).then(|| {
        Error::Authentication(format!(
            "Refused the answer to a redirected token exchange, which came from {}: {}",
            shown(response.url(), Some(guard)),
            Reason::TokenExchange.text()
        ))
    })
}

/// The error for a failed WebSocket handshake: a refused redirect when the
/// server answered the upgrade with one.
pub(crate) fn websocket_error(
    error: tokio_tungstenite::tungstenite::Error,
    sent_to: &Url,
) -> Error {
    if let tokio_tungstenite::tungstenite::Error::Http(response) = &error {
        let status = response.status().as_u16();
        let target = response
            .headers()
            .get("location")
            .and_then(|location| location.to_str().ok())
            .and_then(|location| sent_to.join(location).ok());
        if let (true, Some(target)) = (is_redirect(status), target) {
            return Error::from(&Refused {
                status,
                target: shown(&target, None),
                reason: Reason::WebSocket,
            });
        }
    }
    Error::WebSocket(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn a_shown_target_has_no_user_information_query_or_fragment() {
        let target = url("https://someone:hunter2@db.example:8443/moved?token=abc#part");
        assert_eq!(shown(&target, None), "https://db.example:8443/moved");
    }

    #[test]
    fn an_admin_target_is_shown_as_its_origin() {
        let target = url("https://db.example/api/auth/keys/a-key-value");
        assert_eq!(shown(&target, Some(Guard::Admin)), "https://db.example/");
    }

    #[test]
    fn a_target_without_a_host_shows_only_its_scheme() {
        assert_eq!(
            shown(&url("mailto:someone@db.example"), None),
            "a mailto: address"
        );
    }

    #[test]
    fn same_origin_reads_every_spelling_of_an_origin() {
        for (a, b, same) in [
            ("http://db.example", "http://db.example:80/x", true),
            ("https://db.example:443", "https://db.example", true),
            ("http://db.example", "http://db.example:443", false),
            ("https://db.example", "https://db.example:8443", false),
            ("https://db.example:8443", "http://db.example:8443", false),
            ("http://db.example", "https://db.example", false),
            ("https://db.example", "http://db.example", false),
            ("HTTPS://db.example", "https://db.example", true),
            ("https://DB.Example", "https://db.example", true),
            ("http://[::1]", "http://[::1]:80", true),
            ("http://[0:0:0:0:0:0:0:1]:8080", "http://[::1]:8080", true),
            ("https://[2001:DB8::A]", "https://[2001:db8::a]:443", true),
            ("http://[::1]:8080", "http://[::1]:8081", false),
            ("http://[::1]:8080", "http://[::2]:8080", false),
            ("https://db.example", "https://a.db.example", false),
            ("http://127.0.0.1:8081", "http://localhost:8081", false),
        ] {
            assert_eq!(same_origin(&url(a), &url(b)), same, "{a} and {b}");
            assert_eq!(same_origin(&url(b), &url(a)), same, "{b} and {a}");
        }
    }

    #[test]
    fn same_origin_is_the_default() {
        assert_eq!(RedirectPolicy::default(), RedirectPolicy::SameOrigin);
    }
}
