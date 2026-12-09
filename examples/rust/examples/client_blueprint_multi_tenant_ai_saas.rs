//! Multi-tenant AI SaaS blueprint (Rust)
//!
//! Business problem: a support product serves several tenants from one
//! platform. Each tenant's tickets must stay isolated, searches must be
//! rate-limited per tenant and user, every action must leave an audit trail,
//! and a refund must not move money until a second person has approved it.
//!
//! It replaces: Postgres (tenant data), Pinecone (vector search), Redis (the
//! rate-limit counters), BullMQ (the refund job queue) and Sentry (the audit
//! trail).
//!
//! What it does, end to end:
//!   1. Creates one collection per tenant, so each tenant's tickets are isolated
//!      by collection, and seeds it with embedded ticket text.
//!   2. Saves a stored API function that rate-limits searches per tenant and
//!      user with a KV-backed counter and writes the audit row. Searches call it
//!      first.
//!   3. Runs a hybrid full-text and vector search inside one tenant's collection.
//!   4. Drives refunds through an approval state machine:
//!      requested -> approved -> refunded, or requested -> rejected.
//!   5. Executes an approved refund through a stored function guarded by an
//!      idempotency claim, so a repeated call cannot refund twice.
//!   6. Removes everything it created.
//!
//! About the approval gate: the Rust SDK has no server-side approval API,
//! so the approval workflow is an application-level state machine in this file.
//! This file checks each transition: a requester cannot approve their own refund,
//! and only an approved refund can be executed. Those checks are a read followed
//! by a write, so they assume one operator at a time. A deployment with several
//! approvers racing on the same refund needs a conditional update on the server.
//! The money-moving step is the only server-side effect, and its idempotency
//! claim is what stops a double refund.
//!
//! Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
//! environment or in a .env file in examples/rust):
//!   cd examples/rust && cargo run --example client_blueprint_multi_tenant_ai_saas

use ekodb_client::{
    Client, Error as ClientError, FieldType, FieldTypeSchema, Function, FunctionCondition,
    ParameterDefinition, Record, Schema, UserFunction,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;
use std::future::Future;

const REFUNDS: &str = "blueprint_saas_refunds_rs";
const AUDIT: &str = "blueprint_saas_audit_rs";
const EMBED_MODEL: &str = "text-embedding-3-small";
const RATE_LIMIT: u64 = 5;
const RATE_WINDOW_SECS: u64 = 60;
const DEFAULT_API_KEY: &str = "a-test-api-key-from-ekodb-0123456789";

/// Seed tickets per tenant, as (title, body).
const TICKETS: [(&str, [(&str, &str); 2]); 2] = [
    (
        "acme",
        [
            (
                "Invoice export fails",
                "CSV export of invoices times out for accounts with many invoices",
            ),
            (
                "Password reset email",
                "Reset emails arrive without the sign-in link",
            ),
        ],
    ),
    (
        "globex",
        [
            (
                "Export timeout",
                "Large report exports time out before the download starts",
            ),
            (
                "Billing address change",
                "Changing the billing address does not update future invoices",
            ),
        ],
    ),
];

/// Reads the environment variable, treating an empty value as unset, as the
/// TypeScript example's `||` fallback does.
fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

/// Allowed refund transitions from each status. Anything else is refused before
/// any write.
fn allowed_transitions(status: &str) -> &'static [&'static str] {
    match status {
        "requested" => &["approved", "rejected"],
        "approved" => &["refunded"],
        _ => &[],
    }
}

fn ticket_collection(tenant: &str) -> String {
    format!("blueprint_saas_tickets_{tenant}_rs")
}

fn ticket_schema() -> Schema {
    Schema::new()
        .add_field("tenant_id", FieldTypeSchema::new("String").required())
        .add_field("title", FieldTypeSchema::new("String").required())
        .add_field("body", FieldTypeSchema::new("String").required())
        .add_field("embedding", FieldTypeSchema::new("Vector").required())
}

fn refund_schema() -> Schema {
    Schema::new()
        .add_field("tenant_id", FieldTypeSchema::new("String").required())
        .add_field(
            "amount",
            FieldTypeSchema::new("Float").required().range(
                Some(FieldType::Float(0.0)),
                Some(FieldType::Float(1_000_000.0)),
            ),
        )
        .add_field("reason", FieldTypeSchema::new("String").required())
        .add_field(
            "status",
            FieldTypeSchema::new("String").required().enums(vec![
                FieldType::from("requested"),
                FieldType::from("approved"),
                FieldType::from("rejected"),
                FieldType::from("refunded"),
            ]),
        )
        .add_field("requested_by", FieldTypeSchema::new("String").required())
        .add_field("decided_by", FieldTypeSchema::new("String"))
}

fn audit_schema() -> Schema {
    Schema::new()
        .add_field("tenant_id", FieldTypeSchema::new("String").required())
        .add_field("actor", FieldTypeSchema::new("String").required())
        .add_field("action", FieldTypeSchema::new("String").required())
        .add_field("target", FieldTypeSchema::new("String").required())
}

/// Stored API function: per-tenant, per-user search gate. The KV-backed rate
/// limit counts calls in a fixed window. Over the limit it returns 429 without
/// writing anything; under it, it writes the audit row and returns 200.
fn search_gate_function(label: &str, run_id: &str) -> UserFunction {
    let key = format!("blueprint:saas:{run_id}:search:") + "{{tenant_id}}:{{user_id}}";
    UserFunction::new(label, "Tenant search gate")
        .with_parameter(ParameterDefinition::new("tenant_id").required())
        .with_parameter(ParameterDefinition::new("user_id").required())
        .with_function(Function::RateLimit {
            key,
            limit: RATE_LIMIT,
            window_secs: RATE_WINDOW_SECS,
            on_exceed: Some("skip".to_string()),
            output_field: "rl".to_string(),
        })
        .with_function(Function::If {
            condition: FunctionCondition::FieldEquals {
                field: "rl.allowed".to_string(),
                value: json!(false),
            },
            then_functions: boxed(vec![respond(&[("status", json!("rate_limited"))], 429)]),
            else_functions: Some(boxed(vec![
                Function::Insert {
                    collection: AUDIT.to_string(),
                    record: json!({
                        "tenant_id": "{{tenant_id}}",
                        "actor": "{{user_id}}",
                        "action": "search",
                        "target": "tickets",
                    }),
                    bypass_ripple: None,
                    ttl: None,
                },
                respond(&[("status", json!("allowed"))], 200),
            ])),
        })
}

/// Stored API function that moves money. The idempotency claim is keyed on the
/// refund id, so only the first call executes; a repeat returns 409.
fn refund_execute_function(label: &str, run_id: &str) -> UserFunction {
    let key = format!("blueprint:saas:{run_id}:refund:") + "{{refund_id}}";
    UserFunction::new(label, "Execute an approved refund once")
        .with_parameter(ParameterDefinition::new("refund_id").required())
        .with_parameter(ParameterDefinition::new("tenant_id").required())
        .with_parameter(ParameterDefinition::new("actor").required())
        .with_function(Function::IdempotencyClaim {
            key,
            ttl_secs: 86400,
            output_field: "claim".to_string(),
        })
        .with_function(Function::If {
            condition: FunctionCondition::FieldEquals {
                field: "claim.claimed".to_string(),
                value: json!(false),
            },
            then_functions: boxed(vec![respond(&[("status", json!("already_executed"))], 409)]),
            else_functions: Some(boxed(vec![
                Function::UpdateById {
                    collection: REFUNDS.to_string(),
                    record_id: "{{refund_id}}".to_string(),
                    updates: json!({"status": "refunded", "decided_by": "{{actor}}"}),
                    bypass_ripple: None,
                    ttl: None,
                },
                Function::Insert {
                    collection: AUDIT.to_string(),
                    record: json!({
                        "tenant_id": "{{tenant_id}}",
                        "actor": "{{actor}}",
                        "action": "refund_executed",
                        "target": "{{refund_id}}",
                    }),
                    bypass_ripple: None,
                    ttl: None,
                },
                respond(&[("status", json!("refunded"))], 200),
            ])),
        })
}

fn boxed(functions: Vec<Function>) -> Vec<Box<Function>> {
    functions.into_iter().map(Box::new).collect()
}

/// A stage that returns the given fields with an HTTP status code.
fn respond(fields: &[(&str, Value)], status_code: u16) -> Function {
    Function::Return {
        fields: fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
        status_code: Some(status_code),
    }
}

/// Parameters for a stored function call, as the TypeScript example's object.
fn params(pairs: &[(&str, &str)]) -> HashMap<String, FieldType> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), FieldType::from(*value)))
        .collect()
}

fn record_from(value: Value) -> Result<Record, serde_json::Error> {
    serde_json::from_value(value)
}

fn record_id(record: &Record) -> Result<String, Box<dyn Error>> {
    Ok(record
        .get_string("id")
        .ok_or("the insert did not return an id")?
        .to_string())
}

fn text(row: &Value, field: &str) -> String {
    row[field].as_str().unwrap_or_default().to_string()
}

/// True when a stored-function call failed with the given HTTP status. A stored
/// function's non-2xx answer arrives as an API error carrying its status code.
fn has_status(error: &ClientError, status: u16) -> bool {
    matches!(error, ClientError::Api { code, .. } if *code == status)
}

/// Moves a refund to `next` after checking the state machine and the approval
/// rule, then records who decided and writes the audit row.
async fn transition_refund(
    client: &Client,
    refund_id: &str,
    next: &str,
    actor: &str,
) -> Result<(), Box<dyn Error>> {
    let current = serde_json::to_value(client.find_by_id(REFUNDS, refund_id, None).await?)?;
    let from = text(&current, "status");
    if !allowed_transitions(&from)
        .iter()
        .any(|allowed| *allowed == next)
    {
        return Err(format!("refund {refund_id}: cannot move from {from} to {next}").into());
    }
    if next == "approved" && current["requested_by"].as_str() == Some(actor) {
        return Err(format!("refund {refund_id}: the requester cannot approve it").into());
    }
    let tenant = text(&current, "tenant_id");
    client
        .update(
            REFUNDS,
            refund_id,
            record_from(json!({"status": next, "decided_by": actor}))?,
            None,
        )
        .await?;
    client
        .insert(
            AUDIT,
            record_from(json!({
                "tenant_id": tenant,
                "actor": actor,
                "action": format!("refund_{next}"),
                "target": refund_id,
            }))?,
            None,
        )
        .await?;
    Ok(())
}

/// Executes a refund only from the approved state, then through the stored function.
async fn execute_refund(
    client: &Client,
    execute_label: &str,
    refund_id: &str,
    actor: &str,
) -> Result<(), Box<dyn Error>> {
    let current = serde_json::to_value(client.find_by_id(REFUNDS, refund_id, None).await?)?;
    if current["status"].as_str() != Some("approved") {
        return Err(format!("refund {refund_id}: only an approved refund can execute").into());
    }
    let tenant = text(&current, "tenant_id");
    client
        .call_function(
            execute_label,
            Some(params(&[
                ("refund_id", refund_id),
                ("tenant_id", tenant.as_str()),
                ("actor", actor),
            ])),
        )
        .await?;
    Ok(())
}

/// Runs an action that the state machine must refuse, and reports the refusal.
async fn expect_refused(
    description: &str,
    action: impl Future<Output = Result<(), Box<dyn Error>>>,
) -> Result<(), Box<dyn Error>> {
    match action.await {
        Err(error) => {
            println!("Refused ({description}): {error}");
            Ok(())
        }
        Ok(()) => Err(format!("Expected the action to be refused: {description}").into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    println!("=== Multi-tenant AI SaaS Blueprint (Rust) ===\n");

    let client = Client::builder()
        .base_url(env_or("API_BASE_URL", "http://localhost:8080"))
        .api_key(env_or("API_BASE_KEY", DEFAULT_API_KEY))
        .build()?;

    let run_id = format!(
        "{}_{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let gate_label = format!("blueprint_saas_search_gate_rs_{run_id}");
    let execute_label = format!("blueprint_saas_refund_execute_rs_{run_id}");
    let mut collections: Vec<String> = TICKETS
        .iter()
        .map(|(tenant, _)| ticket_collection(tenant))
        .collect();
    collections.push(REFUNDS.to_string());
    collections.push(AUDIT.to_string());

    let operations: Result<(), Box<dyn Error>> = async {
        println!("--- 1. Tenant-scoped collections with embedded tickets ---");
        for (tenant, tickets) in TICKETS {
            let collection = ticket_collection(tenant);
            client
                .create_collection(&collection, ticket_schema())
                .await?;
            for (title, body) in tickets {
                let embedding = client
                    .embed(&format!("{title}. {body}"), EMBED_MODEL)
                    .await?;
                let record = record_from(json!({
                    "tenant_id": tenant,
                    "title": title,
                    "body": body,
                }))?
                .field("embedding", FieldType::vector(embedding));
                client.insert(&collection, record, None).await?;
            }
            println!("{tenant}: {} tickets embedded.", tickets.len());
        }
        client.create_collection(REFUNDS, refund_schema()).await?;
        client.create_collection(AUDIT, audit_schema()).await?;
        println!();

        println!("--- 2. Stored gate rate-limits searches per tenant and user ---");
        client
            .save_user_function(search_gate_function(&gate_label, &run_id))
            .await?;
        client
            .save_user_function(refund_execute_function(&execute_label, &run_id))
            .await?;
        let mut allowed: u64 = 0;
        let mut limited: u64 = 0;
        for _ in 0..=RATE_LIMIT {
            match client
                .call_function(
                    &gate_label,
                    Some(params(&[("tenant_id", "acme"), ("user_id", "agent-7")])),
                )
                .await
            {
                Ok(_) => allowed += 1,
                Err(error) if has_status(&error, 429) => limited += 1,
                Err(error) => return Err(error.into()),
            }
        }
        println!("Calls allowed: {allowed}, rate limited: {limited}");
        if allowed != RATE_LIMIT || limited != 1 {
            return Err(format!("Expected {RATE_LIMIT} allowed and 1 limited call").into());
        }

        // A different user has a fresh budget; this is the search the blueprint keeps.
        client
            .call_function(
                &gate_label,
                Some(params(&[("tenant_id", "acme"), ("user_id", "agent-8")])),
            )
            .await?;
        let query_text = "export fails";
        let query_vector = client.embed(query_text, EMBED_MODEL).await?;
        let hits = client
            .hybrid_search(&ticket_collection("acme"), query_text, query_vector, 3)
            .await?;
        if hits
            .iter()
            .any(|hit| hit.get_string("tenant_id") != Some("acme"))
        {
            return Err("Search returned another tenant's tickets".into());
        }
        println!(
            "Hybrid search \"{query_text}\" in acme: {} hits",
            hits.len()
        );
        for hit in &hits {
            println!("  - {}", hit.get_string("title").unwrap_or_default());
        }
        println!();

        println!("--- 3. Refund approval state machine ---");
        let refund = client
            .insert(
                REFUNDS,
                record_from(json!({
                    "tenant_id": "acme",
                    "amount": 120,
                    "reason": "duplicate charge",
                    "status": "requested",
                    "requested_by": "agent-8",
                }))?,
                None,
            )
            .await?;
        let refund_id = record_id(&refund)?;

        expect_refused(
            "execute before approval",
            execute_refund(&client, &execute_label, &refund_id, "agent-8"),
        )
        .await?;
        expect_refused(
            "self-approval",
            transition_refund(&client, &refund_id, "approved", "agent-8"),
        )
        .await?;
        transition_refund(&client, &refund_id, "approved", "lead-3").await?;
        println!("Approved by lead-3 (not the requester).");

        println!("\n--- 4. Idempotent execution ---");
        execute_refund(&client, &execute_label, &refund_id, "lead-3").await?;
        println!("Refund executed.");
        match client
            .call_function(
                &execute_label,
                Some(params(&[
                    ("refund_id", refund_id.as_str()),
                    ("tenant_id", "acme"),
                    ("actor", "lead-3"),
                ])),
            )
            .await
        {
            Ok(_) => return Err("A repeated execution was not refused".into()),
            Err(error) if has_status(&error, 409) => {
                println!("Repeated execution refused by the stored guard (409).");
            }
            Err(error) => return Err(error.into()),
        }

        let second = client
            .insert(
                REFUNDS,
                record_from(json!({
                    "tenant_id": "globex",
                    "amount": 40,
                    "reason": "wrong plan",
                    "status": "requested",
                    "requested_by": "agent-9",
                }))?,
                None,
            )
            .await?;
        let second_id = record_id(&second)?;
        transition_refund(&client, &second_id, "rejected", "lead-3").await?;
        expect_refused(
            "approve after rejection",
            transition_refund(&client, &second_id, "approved", "lead-4"),
        )
        .await?;
        Ok(())
    }
    .await;

    // Cleanup runs whether or not the steps above succeeded. A failed cleanup
    // fails the run, but the primary error from the steps is reported first.
    let mut cleanup_errors: Vec<Box<dyn Error>> = Vec::new();
    for label in [&gate_label, &execute_label] {
        if let Err(error) = client.delete_user_function(label).await {
            cleanup_errors.push(error.into());
        }
    }
    for collection in &collections {
        if let Err(error) = client.delete_collection(collection).await {
            cleanup_errors.push(error.into());
        }
    }

    // Leftover collections would skew the next run, so a failed cleanup fails it.
    operations?;
    if let Some(error) = cleanup_errors.into_iter().next() {
        return Err(error);
    }

    println!("\nBlueprint complete.");
    Ok(())
}
