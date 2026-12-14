//! Realtime dispatch blueprint (Rust)
//!
//! Business problem: a dispatch desk assigns jobs to drivers across zones. The
//! board must update live as jobs change over WebSocket, zone load must be
//! counted correctly when several dispatchers assign at once, and a job that
//! runs late must be moved back to the pool without someone watching a screen.
//!
//! It replaces: Kafka (the change stream), Pusher (live board updates), Redis
//! (the zone counters) and Temporal (the scheduled reroute).
//!
//! What it does, end to end:
//!   1. Creates two collections with strict schemas: jobs and zones.
//!   2. Saves a stored API function that assigns a job and increments the zone
//!      counter atomically, and a sweep function that reroutes late jobs.
//!   3. Subscribes to the jobs collection over WebSocket so the board receives
//!      every change as it happens.
//!   4. Assigns jobs, including a concurrent burst into one zone, and checks the
//!      counter against the number of assignments.
//!   5. Creates a schedule that runs the sweep every minute. This example runs
//!      the sweep once by hand instead of waiting for the next tick, then deletes
//!      the schedule.
//!   6. Removes everything it created.
//!
//! Run it against your instance (set API_BASE_URL, WS_BASE_URL and API_BASE_KEY
//! in the environment or in a .env file in examples/rust):
//!   cd examples/rust && cargo run --example client_blueprint_realtime_dispatch_wss

use ekodb_client::websocket::MutationNotificationPayload;
use ekodb_client::{
    Client, FieldType, FieldTypeSchema, Function, ParameterDefinition, QueryConditionOperator,
    QueryExpression, QueryLogicalOperator, Record, Schema, UserFunction, WebSocketClient,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;
use std::time::Duration;
use tokio::sync::mpsc::Receiver;

const JOBS: &str = "blueprint_dispatch_jobs_rs";
const ZONES: &str = "blueprint_dispatch_zones_rs";
const LATE_AFTER_MINUTES: i64 = 30;
const LIVE_TIMEOUT_MS: u64 = 10_000;
const DEFAULT_API_KEY: &str = "a-test-api-key-from-ekodb-0123456789";

/// Reads the environment variable, treating an empty value as unset, as the
/// TypeScript example's `||` fallback does.
fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn job_schema() -> Schema {
    Schema::new()
        .add_field("code", FieldTypeSchema::new("String").required().unique())
        .add_field("zone", FieldTypeSchema::new("String").required())
        .add_field(
            "status",
            FieldTypeSchema::new("String").required().enums(vec![
                FieldType::from("queued"),
                FieldType::from("assigned"),
                FieldType::from("rerouted"),
                FieldType::from("done"),
            ]),
        )
        .add_field("driver", FieldTypeSchema::new("String").required())
        .add_field(
            "eta_minutes",
            FieldTypeSchema::new("Integer")
                .required()
                .range(Some(FieldType::Integer(0)), Some(FieldType::Integer(1440))),
        )
}

fn zone_schema() -> Schema {
    Schema::new()
        .add_field("zone", FieldTypeSchema::new("String").required().unique())
        .add_field(
            "active_jobs",
            FieldTypeSchema::new("Integer").required().range(
                Some(FieldType::Integer(0)),
                Some(FieldType::Integer(100_000)),
            ),
        )
        .add_field(
            "capacity",
            FieldTypeSchema::new("Integer")
                .required()
                .range(Some(FieldType::Integer(0)), Some(FieldType::Integer(400))),
        )
}

/// Stored API function: assigns a job to a driver and bumps the zone counter.
/// Both writes happen on the server, so concurrent assignments do not lose
/// increments.
fn assign_function(label: &str) -> UserFunction {
    UserFunction::new(label, "Assign a job and count it in its zone")
        .with_parameter(ParameterDefinition::new("zone_id").required())
        .with_parameter(ParameterDefinition::new("job_id").required())
        .with_parameter(ParameterDefinition::new("driver").required())
        .with_function(Function::Increment {
            collection: ZONES.to_string(),
            record_id: "{{zone_id}}".to_string(),
            field: "active_jobs".to_string(),
            by: Some(json!(1)),
            bypass_ripple: None,
        })
        .with_function(Function::UpdateById {
            collection: JOBS.to_string(),
            record_id: "{{job_id}}".to_string(),
            updates: json!({"status": "assigned", "driver": "{{driver}}"}),
            bypass_ripple: None,
            ttl: None,
        })
        .with_function(respond(&[("status", json!("assigned"))], 200))
}

/// Stored API function, run on a schedule: moves every assigned job that is
/// running late back to the pool. The update fires a mutation for each job, so
/// the subscribed board sees the reroute live.
fn sweep_function(label: &str) -> Result<UserFunction, Box<dyn Error>> {
    let late_and_assigned = QueryExpression::logical(
        QueryLogicalOperator::And,
        vec![
            QueryExpression::condition(
                "eta_minutes",
                QueryConditionOperator::Gt,
                json!(LATE_AFTER_MINUTES),
            ),
            QueryExpression::condition("status", QueryConditionOperator::Eq, json!("assigned")),
        ],
    )?;
    Ok(
        UserFunction::new(label, "Reroute late assigned jobs to the pool")
            .with_function(Function::Update {
                collection: JOBS.to_string(),
                filter: late_and_assigned,
                updates: json!({"status": "rerouted", "driver": "pool"}),
                bypass_ripple: None,
                ttl: None,
            })
            .with_function(respond(&[("status", json!("swept"))], 200)),
    )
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

fn integer(record: &Record, field: &str) -> i64 {
    match record.get(field) {
        Some(FieldType::Integer(n)) => *n,
        Some(FieldType::Float(f)) => *f as i64,
        Some(FieldType::Object(map)) => match map.get("value") {
            Some(FieldType::Integer(n)) => *n,
            Some(FieldType::Float(f)) => *f as i64,
            _ => -1,
        },
        _ => -1,
    }
}

async fn insert_zone(client: &Client, zone: &str) -> Result<String, Box<dyn Error>> {
    let record = client
        .insert(
            ZONES,
            record_from(json!({"zone": zone, "active_jobs": 0, "capacity": 100}))?,
            None,
        )
        .await?;
    record_id(&record)
}

/// Waits for the next notification that `accept` takes, within the live
/// timeout. The subscription channel buffers notifications, so a match that
/// arrived while the caller was still making its request is not missed.
async fn next_mutation(
    mutations: &mut Receiver<MutationNotificationPayload>,
    accept: impl Fn(&MutationNotificationPayload) -> bool,
) -> Result<MutationNotificationPayload, Box<dyn Error>> {
    let wait_for_match = async {
        while let Some(notification) = mutations.recv().await {
            if accept(&notification) {
                return Some(notification);
            }
        }
        None
    };
    match tokio::time::timeout(Duration::from_millis(LIVE_TIMEOUT_MS), wait_for_match).await {
        Ok(Some(notification)) => Ok(notification),
        Ok(None) => Err("the live subscription closed before the update arrived".into()),
        Err(_) => Err("timed out waiting for a live update".into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    println!("=== Realtime Dispatch Blueprint (Rust) ===\n");

    let base_url = env_or("API_BASE_URL", "http://localhost:8080");
    let ws_url = env_or("WS_BASE_URL", "ws://localhost:8080");
    let client = Client::builder()
        .base_url(base_url)
        .api_key(env_or("API_BASE_KEY", DEFAULT_API_KEY))
        .build()?;

    let run_id = format!(
        "{}_{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let assign_label = format!("bp_assign_rs_{run_id}");
    let sweep_label = format!("bp_sweep_rs_{run_id}");
    let mut schedule_id: Option<String> = None;
    let mut ws: Option<WebSocketClient> = None;
    let mut subscribed = false;

    let operations: Result<(), Box<dyn Error>> = async {
        println!("--- 1. Collections with strict schemas ---");
        client.create_collection(JOBS, job_schema()).await?;
        client.create_collection(ZONES, zone_schema()).await?;
        let north_id = insert_zone(&client, "north").await?;
        let south_id = insert_zone(&client, "south").await?;
        println!("Zones ready: north, south.\n");

        println!("--- 2. Subscribe to live job changes over WebSocket ---");
        client.refresh_token().await?;
        let token = client.get_token().await?;
        // The socket is stored before subscribing, so cleanup closes it even when
        // the subscribe call fails.
        let socket = ws.insert(WebSocketClient::new(&ws_url, token)?);
        let mut mutations = socket.subscribe(JOBS, None, None).await?;
        subscribed = true;
        println!("Subscribed to the jobs collection.\n");

        println!("--- 3. Save the assign and sweep functions ---");
        client
            .save_user_function(assign_function(&assign_label))
            .await?;
        client
            .save_user_function(sweep_function(&sweep_label)?)
            .await?;
        println!("Saved assign and sweep functions.\n");

        println!("--- 4. Assign jobs and watch the board update ---");
        let late = client
            .insert(
                JOBS,
                record_from(json!({
                    "code": format!("DL-{run_id}-1"),
                    "zone": "north",
                    "status": "queued",
                    "driver": "unassigned",
                    "eta_minutes": 45,
                }))?,
                None,
            )
            .await?;
        let on_time = client
            .insert(
                JOBS,
                record_from(json!({
                    "code": format!("DL-{run_id}-2"),
                    "zone": "south",
                    "status": "queued",
                    "driver": "unassigned",
                    "eta_minutes": 10,
                }))?,
                None,
            )
            .await?;
        let late_id = record_id(&late)?;
        let on_time_id = record_id(&on_time)?;
        client
            .call_function(
                &assign_label,
                Some(params(&[
                    ("zone_id", north_id.as_str()),
                    ("job_id", late_id.as_str()),
                    ("driver", "driver-7"),
                ])),
            )
            .await?;
        // Match the update, not the insert that created the job.
        let update = next_mutation(&mut mutations, |notification| {
            notification.event == "update" && notification.record_ids.contains(&late_id)
        })
        .await?;
        println!("Live update received for the late job ({}).", update.event);

        println!("\n--- 5. Concurrent assignments keep the zone counter exact ---");
        let burst_a = client
            .insert(
                JOBS,
                record_from(json!({
                    "code": format!("DL-{run_id}-3"),
                    "zone": "north",
                    "status": "queued",
                    "driver": "unassigned",
                    "eta_minutes": 5,
                }))?,
                None,
            )
            .await?;
        let burst_b = client
            .insert(
                JOBS,
                record_from(json!({
                    "code": format!("DL-{run_id}-4"),
                    "zone": "north",
                    "status": "queued",
                    "driver": "unassigned",
                    "eta_minutes": 8,
                }))?,
                None,
            )
            .await?;
        let burst_a_id = record_id(&burst_a)?;
        let burst_b_id = record_id(&burst_b)?;
        tokio::try_join!(
            client.call_function(
                &assign_label,
                Some(params(&[
                    ("zone_id", north_id.as_str()),
                    ("job_id", burst_a_id.as_str()),
                    ("driver", "driver-8"),
                ])),
            ),
            client.call_function(
                &assign_label,
                Some(params(&[
                    ("zone_id", north_id.as_str()),
                    ("job_id", burst_b_id.as_str()),
                    ("driver", "driver-9"),
                ])),
            ),
            client.call_function(
                &assign_label,
                Some(params(&[
                    ("zone_id", south_id.as_str()),
                    ("job_id", on_time_id.as_str()),
                    ("driver", "driver-10"),
                ])),
            ),
        )?;
        let north = client.find_by_id(ZONES, &north_id, None).await?;
        let south = client.find_by_id(ZONES, &south_id, None).await?;
        let north_jobs = integer(&north, "active_jobs");
        let south_jobs = integer(&south, "active_jobs");
        println!("Zone counters after the burst: north {north_jobs}, south {south_jobs}");
        if north_jobs != 3 || south_jobs != 1 {
            return Err(format!(
                "Expected north 3 and south 1, got north {north_jobs} and south {south_jobs}"
            )
            .into());
        }

        println!("\n--- 6. Scheduled sweep reroutes the late job ---");
        let schedule = client
            .create_schedule(json!({
                "name": format!("bp_sweep_{run_id}"),
                "function_label": sweep_label,
                "cron_expression": "0 * * * * *",
                "enabled": true,
            }))
            .await?;
        let created = schedule["id"]
            .as_str()
            .ok_or("the schedule response carried no id")?
            .to_string();
        println!("Schedule created (every minute): {created}");
        schedule_id = Some(created);

        client.call_function(&sweep_label, None).await?;
        let moved = next_mutation(&mut mutations, |notification| {
            notification.event == "update" && notification.record_ids.contains(&late_id)
        })
        .await?;
        let late_job = client.find_by_id(JOBS, &late_id, None).await?;
        println!(
            "Sweep ran ({}). Late job is now {}, driver {}.",
            moved.event,
            late_job.get_string("status").unwrap_or_default(),
            late_job.get_string("driver").unwrap_or_default()
        );
        if late_job.get_string("status") != Some("rerouted")
            || late_job.get_string("driver") != Some("pool")
        {
            return Err(format!("Late job was not rerouted: {late_job:?}").into());
        }
        Ok(())
    }
    .await;

    // Cleanup runs whether or not the steps above succeeded. A failed cleanup
    // fails the run, but the primary error from the steps is reported first.
    let mut cleanup_errors: Vec<Box<dyn Error>> = Vec::new();
    if let Some(id) = schedule_id.as_deref() {
        if let Err(error) = client.delete_schedule(id).await {
            cleanup_errors.push(error.into());
        }
    }
    for label in [&assign_label, &sweep_label] {
        if let Err(error) = client.delete_user_function(label).await {
            cleanup_errors.push(error.into());
        }
    }
    if let Some(socket) = ws.as_ref() {
        if subscribed {
            if let Err(error) = socket.unsubscribe(JOBS).await {
                cleanup_errors.push(error.into());
            }
        }
        if let Err(error) = socket.close().await {
            cleanup_errors.push(error.into());
        }
    }
    for collection in [JOBS, ZONES] {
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
