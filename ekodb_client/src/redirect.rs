//! Redirect handling shared by every HTTP and WebSocket call.
//!
//! The token exchange carries the API key in its body and every other call
//! carries a bearer token, so a redirect is followed only where neither can
//! reach a server the caller did not name.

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
    /// port) of the request. A redirect that leaves the origin is refused.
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
    /// An admin request.
    Admin,
    /// Every other request.
    Data(RedirectPolicy),
}

#[derive(Debug, Clone, Copy)]
enum Reason {
    TokenExchange,
    Admin,
    WebSocket,
    Never,
    OtherOrigin,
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
/// fragment. An admin target is shown as its origin alone, because an admin
/// path can name a key.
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
    if matches!(guard, Some(Guard::Admin)) {
        shown.set_path("");
    }
    shown.to_string()
}

fn is_redirect(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

/// The redirect policy of a `reqwest` client that sends requests of one kind.
pub(crate) fn policy(guard: Guard) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        let origin = attempt.previous().first().map(Url::origin);
        let reason = match guard {
            Guard::TokenExchange => Some(Reason::TokenExchange),
            Guard::Admin => Some(Reason::Admin),
            Guard::Data(RedirectPolicy::Never) => Some(Reason::Never),
            // Every hop is compared with the first URL. `reqwest` removes the
            // `Authorization` header only when a hop changes host or port from
            // the one before it, and builds each hop from the original headers,
            // so a second hop on another origin would carry the token.
            Guard::Data(RedirectPolicy::SameOrigin) => {
                if origin != Some(attempt.url().origin()) {
                    Some(Reason::OtherOrigin)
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
/// one. [`Client`](crate::Client) and [`AdminClient`](crate::admin::AdminClient)
/// never reach this: their HTTP client refuses first. It covers an
/// [`AuthManager`](crate::AuthManager) built on a caller's own HTTP client.
pub(crate) fn token_answer(response: &reqwest::Response, sent_to: &Url) -> Option<Error> {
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
                |target| shown(&target, None),
            ),
            reason: Reason::TokenExchange,
        };
        return Some(Error::from(&refused));
    }
    let answered = shown(response.url(), None);
    (answered != shown(sent_to, None)).then(|| {
        Error::Authentication(format!(
            "Refused the answer to a redirected token exchange, which came from {answered}: {}",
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
    fn same_origin_is_the_default() {
        assert_eq!(RedirectPolicy::default(), RedirectPolicy::SameOrigin);
    }
}
