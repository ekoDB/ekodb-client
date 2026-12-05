//! Token Source Example
//!
//! Authenticates with tokens from a function of your own instead of an API key.
//! The client never holds the key and never requests `/api/auth/token` itself:
//! it calls the function when it has no token, when the cached one is about to
//! expire, and once after a 401.
//!
//! In production the token comes from a service that keeps the API key. Here
//! the example plays that service, by exchanging the key itself.
//!
//! Run with: `cargo run --example client_token_source`

use ekodb_client::Client;
use serde_json::json;
use std::error::Error;

/// Stand in for the service that issues tokens: exchange the API key.
async fn issue_token(
    base_url: String,
    api_key: String,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let response = reqwest::Client::new()
        .post(format!("{base_url}/api/auth/token"))
        .json(&json!({ "api_key": api_key }))
        .send()
        .await?
        .error_for_status()?;
    let body: serde_json::Value = response.json().await?;
    Ok(body["token"]
        .as_str()
        .ok_or("the issuer returned no token")?
        .to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    println!("=== ekoDB Token Source Example ===\n");

    let base_url =
        std::env::var("API_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
    let api_key = std::env::var("API_BASE_KEY")?;

    // No api_key: the client asks the source for every token it needs.
    let issuer_url = base_url.clone();
    let client = Client::builder()
        .base_url(base_url)
        .token_source(move || issue_token(issuer_url.clone(), api_key.clone()))
        .build()?;

    let collections = client.list_collections().await?;
    println!(
        "✓ Listed {} collections with a token from the source",
        collections.len()
    );

    // The source is asked again once the cache is cleared.
    client.clear_token_cache().await;
    client.list_collections().await?;
    println!("✓ Asked the source for a new token after clearing the cache");

    println!("\n✓ Token source example complete");
    Ok(())
}
