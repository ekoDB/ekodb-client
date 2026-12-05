//! Authentication management for ekoDB client

use crate::error::{Error, Result};
use crate::redirect;
use serde_json::{Value, json};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use url::Url;

/// The error a [`TokenSource`] returns when it cannot produce a token.
pub type TokenSourceError = Box<dyn std::error::Error + Send + Sync>;

type TokenFuture =
    Pin<Box<dyn Future<Output = std::result::Result<String, TokenSourceError>> + Send>>;

/// A caller-supplied source of bearer tokens: the alternative to an API key.
///
/// Use it when another service issues and renews the token, so the application
/// never holds the API key. The client calls the source when it has no token,
/// when the cached one is within 60 seconds of its `exp` claim, and once after
/// a request is answered 401. It never calls `/api/auth/token` and has no other
/// credential to fall back on: an error or an empty token from the source fails
/// the call with [`Error::Authentication`].
///
/// A token with no readable `exp` claim is kept for one hour, or until a 401.
/// After a 401 the source is asked again, so it should return a token other
/// than the one it last gave. A source must not call the client it was given
/// to.
///
/// ```
/// use ekodb_client::TokenSource;
///
/// let source = TokenSource::new(|| async {
///     // Ask the issuing service for the current token here.
///     Ok::<_, std::io::Error>("a.jwt.token".to_string())
/// });
/// ```
#[derive(Clone)]
pub struct TokenSource(Arc<dyn Fn() -> TokenFuture + Send + Sync>);

impl TokenSource {
    /// Wrap an async function that returns the current token.
    pub fn new<F, Fut, E>(source: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = std::result::Result<String, E>> + Send + 'static,
        E: Into<TokenSourceError>,
    {
        Self(Arc::new(move || {
            let token = source();
            Box::pin(async move { token.await.map_err(Into::into) })
        }))
    }

    async fn token(&self) -> Result<String> {
        let token = (self.0)()
            .await
            .map_err(|error| Error::Authentication(format!("token source failed: {error}")))?;
        if token.trim().is_empty() {
            return Err(Error::Authentication(
                "token source returned an empty token".to_string(),
            ));
        }
        Ok(token)
    }
}

impl std::fmt::Debug for TokenSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TokenSource(..)")
    }
}

/// Where tokens come from: an API key exchanged with the server, or the
/// caller's own source. A manager holds exactly one.
enum Credential {
    ApiKey {
        api_key: String,
        base_url: Url,
        client: redirect::Client,
    },
    Source(TokenSource),
}

/// Manages authentication tokens with automatic expiry detection.
pub struct AuthManager {
    credential: Credential,
    /// Cached token + Unix timestamp when it expires (seconds since epoch).
    /// The token is proactively refreshed 60s before expiry.
    cached_token: RwLock<Option<(String, u64)>>,
    /// Held while a token is being obtained, so callers that find the cache
    /// stale at the same moment share one exchange or one call to the source.
    refresh: Mutex<()>,
}

impl AuthManager {
    /// Create a manager that exchanges `api_key` for tokens at `base_url`,
    /// sending through a client built from `client`.
    ///
    /// TLS remains caller-configured here: this builder is used as given, with
    /// reqwest's own defaults for whatever the caller leaves unset. SDK-created
    /// managers supply the SDK TLS builder.
    ///
    /// The builder's redirect handling is replaced: the exchange carries the API
    /// key and follows no redirect.
    pub fn new(api_key: String, base_url: Url, client: reqwest::ClientBuilder) -> Result<Self> {
        let client = redirect::Client::new(client, false)?;
        Ok(Self::with_client(api_key, base_url, client))
    }

    /// Create a manager that sends through `client`.
    pub(crate) fn with_client(api_key: String, base_url: Url, client: redirect::Client) -> Self {
        Self::with_credential(Credential::ApiKey {
            api_key,
            base_url,
            client,
        })
    }

    /// Create a manager that takes every token from `source`. It holds no API
    /// key and never contacts `/api/auth/token`.
    pub fn with_token_source(source: TokenSource) -> Self {
        Self::with_credential(Credential::Source(source))
    }

    fn with_credential(credential: Credential) -> Self {
        Self {
            credential,
            cached_token: RwLock::new(None),
            refresh: Mutex::new(()),
        }
    }

    /// Whether tokens come from a caller's [`TokenSource`].
    pub(crate) fn uses_token_source(&self) -> bool {
        matches!(self.credential, Credential::Source(_))
    }

    /// Get a valid authentication token.
    ///
    /// Returns a cached token if it has more than 60s of validity remaining.
    /// Otherwise obtains a new one: from `/api/auth/token` with an API key, or
    /// from the [`TokenSource`]. This means callers never need to handle token
    /// refresh themselves — every `get_token()` call returns a token that's
    /// valid for at least 60 more seconds.
    pub async fn get_token(&self) -> Result<String> {
        if let Some(token) = self.fresh_token().await {
            return Ok(token);
        }
        let _refreshing = self.refresh.lock().await;
        // Another caller may have obtained one while this one waited.
        if let Some(token) = self.fresh_token().await {
            return Ok(token);
        }
        self.fetch_new_token().await
    }

    /// The cached token, when it has more than 60s of validity remaining.
    async fn fresh_token(&self) -> Option<String> {
        let cached = self.cached_token.read().await;
        let (token, expires_at) = cached.as_ref()?;
        let now = unix_now();
        // Refresh 60s before expiry to avoid edge-case races
        if now + 60 < *expires_at {
            return Some(token.clone());
        }
        log::debug!(
            "Token expiring soon ({}s left), refreshing",
            expires_at.saturating_sub(now)
        );
        None
    }

    /// Obtain a fresh token and cache it.
    async fn fetch_new_token(&self) -> Result<String> {
        let token = match &self.credential {
            Credential::ApiKey {
                api_key,
                base_url,
                client,
            } => Self::exchange_api_key(api_key, base_url, client).await?,
            Credential::Source(source) => source.token().await?,
        };

        // Extract expiry from JWT payload (base64-decode the middle segment)
        let expires_at = Self::extract_jwt_expiry(&token).unwrap_or_else(|| {
            // Fallback: assume 1 hour from now if we can't decode
            unix_now() + 3600
        });

        // Cache the token with expiry
        let mut cached = self.cached_token.write().await;
        *cached = Some((token.clone(), expires_at));

        Ok(token)
    }

    /// Exchange the API key for a token at `/api/auth/token`.
    async fn exchange_api_key(
        api_key: &str,
        base_url: &Url,
        client: &redirect::Client,
    ) -> Result<String> {
        let token_url = base_url.join("/api/auth/token")?;
        let response = client
            .post(token_url)
            .json(&json!({ "api_key": api_key }))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(Error::Authentication(format!(
                "Failed to get token ({}): {}",
                status, text
            )));
        }

        let token_data: Value = response.json().await?;
        Ok(token_data["token"]
            .as_str()
            .ok_or_else(|| Error::Authentication("No token in response".to_string()))?
            .to_string())
    }

    /// Extract the `exp` claim from a JWT without verifying the signature.
    /// Returns the Unix timestamp of expiry, or None if parsing fails.
    fn extract_jwt_expiry(token: &str) -> Option<u64> {
        use base64::Engine;
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(parts[1])
            .ok()?;
        let claims: Value = serde_json::from_slice(&payload).ok()?;
        claims.get("exp").and_then(|v| v.as_u64())
    }

    /// The cached token, or `None` when there is none. It never contacts the
    /// server.
    ///
    /// The token is returned as cached, even when it is about to expire or has
    /// expired: [`get_token`](Self::get_token) is what refreshes it. There is
    /// none before the first exchange, after
    /// [`clear_cache`](Self::clear_cache), and after a failed
    /// [`refresh_token`](Self::refresh_token), which clears the cache before it
    /// asks, as a [`Client`](crate::Client) request also does after a 401. A
    /// failed refresh of an expiring token inside `get_token` leaves the old
    /// token cached.
    pub async fn cached_token(&self) -> Option<String> {
        let cached = self.cached_token.read().await;
        cached.as_ref().map(|(token, _)| token.clone())
    }

    /// Refresh the authentication token.
    ///
    /// Clears the cached token and obtains a new one, from the server or from
    /// the [`TokenSource`].
    /// Normally not needed — `get_token()` auto-refreshes before expiry.
    /// Use this when you receive a 401 and want to force immediate refresh.
    pub async fn refresh_token(&self) -> Result<String> {
        let _refreshing = self.refresh.lock().await;
        self.clear_cache().await;
        self.fetch_new_token().await
    }

    /// Replace a token the server answered 401 to.
    ///
    /// Requests that were all sent with `rejected` share one refresh: the first
    /// obtains a new token, and the others take that one from the cache without
    /// asking the server or the source again. When the refresh gives `rejected`
    /// again there is nothing to take, and each of those requests asks once.
    pub(crate) async fn refresh_rejected(&self, rejected: &str) -> Result<String> {
        let _refreshing = self.refresh.lock().await;
        if let Some(token) = self.fresh_token().await
            && token != rejected
        {
            return Ok(token);
        }
        self.clear_cache().await;
        self.fetch_new_token().await
    }

    /// Clear the cached token.
    ///
    /// Forces a new token to be fetched on the next `get_token()` call.
    pub async fn clear_cache(&self) {
        let mut cached = self.cached_token.write().await;
        *cached = None;
    }
}

/// Seconds since the Unix epoch.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_token() {
        // Note: This test requires a mock server to properly test token exchange
        // For now, we just test that the auth manager can be created
        let base_url = Url::parse("http://localhost:8080").unwrap();
        let client = reqwest::Client::builder();
        let auth = AuthManager::new("test-key".to_string(), base_url, client).unwrap();

        // Token exchange would happen here, but requires a running server
        // In real usage, this would call /api/auth/token
        assert!(
            matches!(&auth.credential, Credential::ApiKey { api_key, .. } if api_key == "test-key")
        );
    }

    #[tokio::test]
    async fn test_refresh_token() {
        let base_url = Url::parse("http://localhost:8080").unwrap();
        let client = reqwest::Client::builder();
        let auth = AuthManager::new("test-key".to_string(), base_url, client).unwrap();

        // Manually set a cached token with future expiry
        {
            let mut cached = auth.cached_token.write().await;
            *cached = Some(("old-token".to_string(), u64::MAX));
        }

        auth.clear_cache().await;

        let cached = auth.cached_token.read().await;
        assert!(cached.is_none());
    }

    #[tokio::test]
    async fn test_clear_cache() {
        let base_url = Url::parse("http://localhost:8080").unwrap();
        let client = reqwest::Client::builder();
        let auth = AuthManager::new("test-key".to_string(), base_url, client).unwrap();

        {
            let mut cached = auth.cached_token.write().await;
            *cached = Some(("old-token".to_string(), u64::MAX));
        }

        auth.clear_cache().await;

        let cached = auth.cached_token.read().await;
        assert!(cached.is_none());
    }

    #[tokio::test]
    async fn test_expired_token_not_returned() {
        let base_url = Url::parse("http://localhost:8080").unwrap();
        let client = reqwest::Client::builder();
        let auth = AuthManager::new("test-key".to_string(), base_url, client).unwrap();

        // Cache a token that expired 10 minutes ago
        {
            let mut cached = auth.cached_token.write().await;
            let past = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                - 600;
            *cached = Some(("expired-token".to_string(), past));
        }

        // get_token should NOT return the expired token — it will try to
        // fetch a new one (and fail since no server is running, which is fine)
        let result = auth.get_token().await;
        assert!(
            result.is_err(),
            "should fail to fetch new token (no server)"
        );
        // Crucially, it should NOT return "expired-token"
    }

    #[test]
    fn test_extract_jwt_expiry() {
        // Construct a minimal JWT: header.payload.signature
        // payload: {"exp": 1700000000}
        use base64::Engine;
        let payload = serde_json::json!({"exp": 1700000000, "sub": "test"});
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        let fake_jwt = format!("eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.{encoded}.fakesig");
        let exp = AuthManager::extract_jwt_expiry(&fake_jwt);
        assert_eq!(exp, Some(1700000000));
    }

    #[test]
    fn test_extract_jwt_expiry_invalid() {
        assert_eq!(AuthManager::extract_jwt_expiry("not-a-jwt"), None);
        assert_eq!(AuthManager::extract_jwt_expiry("a.b"), None);
        assert_eq!(AuthManager::extract_jwt_expiry("a.!!!.c"), None);
    }
}
