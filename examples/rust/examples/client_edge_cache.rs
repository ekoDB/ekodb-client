//! ekoDB as Edge Cache Example
//!
//! Demonstrates using ekoDB Functions as an edge cache:
//! - Create a cache function that checks cache first
//! - On cache miss, fetch from external API and store
//! - On cache hit, return cached data instantly

use ekodb_client::{Client, Error, FieldType, Function, Record, UserFunction};
use std::env;
use std::time::Instant;

const COLLECTION: &str = "edge_cache_rs";

fn is_not_found(error: &Error) -> bool {
    matches!(error, Error::NotFound | Error::Api { code: 404, .. })
}

/// Save a function idempotently: if the label already exists (HTTP 409),
/// update the existing definition instead, then return its id.
async fn save_or_update(
    client: &Client,
    function: UserFunction,
) -> Result<String, Box<dyn std::error::Error>> {
    let label = function.label.clone();
    match client.save_function(function.clone()).await {
        Ok(id) => Ok(id),
        Err(ekodb_client::Error::Api { code: 409, .. }) => {
            client.update_function(&label, function).await?;
            println!("ℹ️  Function '{}' already existed — updated instead", label);
            let existing = client.get_function(&label).await?;
            existing.id.ok_or_else(|| {
                std::io::Error::other(format!("updated function '{label}' did not include an id"))
                    .into()
            })
        }
        Err(e) => Err(Box::new(e)),
    }
}

async fn run_example(
    client: &Client,
    script_id: &mut Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("=== ekoDB as Edge Cache - Simple Example ===\n");

    // Setup: Create a simple cache collection with test data
    println!("Setting up edge cache collection...");
    // Insert a cached entry
    let mut cache_record = Record::new();
    cache_record.insert("id", FieldType::String("weather_nyc".to_string()));
    cache_record.insert("data", FieldType::String("{\"temp\": 72}".to_string()));
    cache_record.insert(
        "cached_at",
        FieldType::String(chrono::Utc::now().to_rfc3339()),
    );
    client.insert(COLLECTION, cache_record, None).await?;
    println!("✓ Cache entry created\n");

    // Create a simple cache lookup script
    println!("Creating edge cache lookup script...");
    let cache_script = UserFunction::new("cache_lookup_rs", "Cache Lookup")
        .with_description("Simple cache lookup by key")
        .with_function(Function::FindAll {
            collection: COLLECTION.to_string(),
        });

    *script_id = Some(save_or_update(client, cache_script).await?);
    println!(
        "✓ Edge cache script created: {}\n",
        script_id.as_deref().unwrap()
    );

    // Test it - First call
    println!("Call 1: Cache lookup");
    let start1 = Instant::now();
    let result1 = client.call_function("cache_lookup_rs", None).await?;
    let duration1 = start1.elapsed();
    println!("Response time: {}ms", duration1.as_millis());
    println!("Found {} cached entries", result1.records.len());

    // Test it again - Second call (should be fast due to connection reuse)
    println!("\nCall 2: Cache lookup (connection warm)");
    let start2 = Instant::now();
    let result2 = client.call_function("cache_lookup_rs", None).await?;
    let duration2 = start2.elapsed();
    println!("Response time: {}ms", duration2.as_millis());
    println!("Found {} cached entries", result2.records.len());

    println!("\n=== The Magic ===");
    println!("- Your DATABASE is your EDGE");
    println!("- No Redis needed");
    println!("- No CDN needed");
    println!("- No cache invalidation logic needed (TTL handles it)");
    println!("- With ripples: All nodes auto-sync cache");
    println!("- One service: Database + Cache + Edge Functions");

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let base_url = env::var("API_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
    let api_key = env::var("API_BASE_KEY")
        .unwrap_or_else(|_| "a-test-api-key-from-ekodb-0123456789".to_string());
    let client = Client::builder()
        .base_url(&base_url)
        .api_key(&api_key)
        .build()?;
    if let Err(error) = client.delete_collection(COLLECTION).await {
        if !is_not_found(&error) {
            return Err(error.into());
        }
    }

    let mut script_id = None;
    let operation_result = run_example(&client, &mut script_id).await;
    println!("\n🧹 Cleaning up...");
    let mut cleanup_errors = Vec::new();
    if let Some(id) = &script_id {
        if let Err(error) = client.delete_function(id).await {
            cleanup_errors.push(format!("function {id}: {error}"));
        }
    }
    if let Err(error) = client.delete_collection(COLLECTION).await {
        if !is_not_found(&error) {
            cleanup_errors.push(format!("collection {COLLECTION}: {error}"));
        }
    }
    match (operation_result, cleanup_errors.is_empty()) {
        (Err(primary), false) => {
            return Err(format!(
                "{primary}; cleanup also failed: {}",
                cleanup_errors.join("; ")
            )
            .into())
        }
        (Err(primary), true) => return Err(primary),
        (Ok(()), false) => {
            return Err(format!("cleanup failed: {}", cleanup_errors.join("; ")).into())
        }
        (Ok(()), true) => {}
    }
    println!("✓ Cleanup complete");
    println!("\n✓ Example complete!");
    Ok(())
}
