//! No request follows a redirect.
//!
//! The token exchange carries the API key in its body and every other call
//! carries a bearer token, so every HTTP call goes through [`Client`], which
//! follows nothing and returns every 3xx answer as an error.

use crate::error::{Error, Result};
use reqwest::header::{HeaderMap, LOCATION};
use reqwest::{Body, IntoUrl, Method, Response};
use serde::Serialize;
use url::Url;

/// Why a redirect is not followed.
const REASON: &str =
    "redirects are not followed; use an address the server answers without a redirect";

/// A `reqwest` client that follows no redirect.
#[derive(Clone)]
pub(crate) struct Client {
    inner: reqwest::Client,
    /// Whether a refusal names the target's origin only, as an admin client's
    /// does, because an admin path can name a key.
    origin_only: bool,
}

impl Client {
    /// Build a client from `builder`, whose redirect handling is replaced.
    pub(crate) fn new(builder: reqwest::ClientBuilder, origin_only: bool) -> reqwest::Result<Self> {
        let inner = builder
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self { inner, origin_only })
    }

    pub(crate) fn request(&self, method: Method, url: impl IntoUrl) -> Request {
        Request {
            inner: self.inner.request(method, url),
            origin_only: self.origin_only,
        }
    }

    pub(crate) fn get(&self, url: impl IntoUrl) -> Request {
        self.request(Method::GET, url)
    }

    pub(crate) fn post(&self, url: impl IntoUrl) -> Request {
        self.request(Method::POST, url)
    }

    pub(crate) fn put(&self, url: impl IntoUrl) -> Request {
        self.request(Method::PUT, url)
    }

    pub(crate) fn patch(&self, url: impl IntoUrl) -> Request {
        self.request(Method::PATCH, url)
    }

    pub(crate) fn delete(&self, url: impl IntoUrl) -> Request {
        self.request(Method::DELETE, url)
    }
}

/// A request of a [`Client`]. [`send`](Self::send) is the only way to send it,
/// so no caller sees a redirect as an answer.
pub(crate) struct Request {
    inner: reqwest::RequestBuilder,
    origin_only: bool,
}

impl Request {
    pub(crate) fn header(self, name: &'static str, value: impl AsRef<str>) -> Self {
        self.map(|request| request.header(name, value.as_ref()))
    }

    pub(crate) fn bearer_auth(self, token: &str) -> Self {
        self.map(|request| request.bearer_auth(token))
    }

    pub(crate) fn body(self, body: impl Into<Body>) -> Self {
        self.map(|request| request.body(body))
    }

    pub(crate) fn json<T: Serialize + ?Sized>(self, body: &T) -> Self {
        self.map(|request| request.json(body))
    }

    pub(crate) fn query<T: Serialize + ?Sized>(self, query: &T) -> Self {
        self.map(|request| request.query(query))
    }

    fn map(self, change: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder) -> Self {
        Self {
            inner: change(self.inner),
            origin_only: self.origin_only,
        }
    }

    /// Send the request. A 3xx answer is the refusal of a redirect: an
    /// [`Error::Api`] carrying its status, which is never retried.
    pub(crate) async fn send(self) -> Result<Response> {
        let response = self.inner.send().await?;
        let status = response.status();
        if status.is_redirection() {
            let target = target(response.headers(), response.url());
            return Err(refusal(status.as_u16(), target, self.origin_only));
        }
        Ok(response)
    }
}

/// The URL the `Location` header of an answer to `sent_to` names, when it can be
/// read.
fn target(headers: &HeaderMap, sent_to: &Url) -> Option<Url> {
    let location = headers.get(LOCATION)?.to_str().ok()?;
    sent_to.join(location).ok()
}

/// The error for a redirect: its status, its target and why it is not followed.
fn refusal(status: u16, target: Option<Url>, origin_only: bool) -> Error {
    let target = target.map_or_else(
        || "an unreadable address".to_string(),
        |target| shown(&target, origin_only),
    );
    Error::api(
        status,
        format!("Refused to follow a redirect (HTTP {status}) to {target}: {REASON}"),
    )
}

/// A redirect target as an error may show it: no user information, query or
/// fragment, and with `origin_only` no path.
fn shown(target: &Url, origin_only: bool) -> String {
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
    if origin_only {
        shown.set_path("");
    }
    shown.to_string()
}

/// The error for a failed WebSocket handshake: a refused redirect when the
/// server answered the upgrade with one.
pub(crate) fn websocket_error(
    error: tokio_tungstenite::tungstenite::Error,
    sent_to: &Url,
) -> Error {
    if let tokio_tungstenite::tungstenite::Error::Http(response) = &error {
        let status = response.status();
        if status.is_redirection() {
            let target = response
                .headers()
                .get("location")
                .and_then(|location| location.to_str().ok())
                .and_then(|location| sent_to.join(location).ok());
            return refusal(status.as_u16(), target, false);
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
        assert_eq!(shown(&target, false), "https://db.example:8443/moved");
    }

    #[test]
    fn an_admin_target_is_shown_as_its_origin() {
        let target = url("https://db.example/api/auth/keys/a-key-value");
        assert_eq!(shown(&target, true), "https://db.example/");
    }

    #[test]
    fn a_target_without_a_host_shows_only_its_scheme() {
        assert_eq!(
            shown(&url("mailto:someone@db.example"), false),
            "a mailto: address"
        );
    }
}
