//! Business command center blueprint (Rust)
//!
//! Business problem: an operations lead needs executive KPIs (budget burn,
//! delivery rate and team capacity, by region) and a short written brief,
//! served from a cache, without stitching together a relational database, a
//! cache, an API server, an LLM orchestration layer and a cron runner.
//!
//! It replaces: Postgres (records and schemas), Redis (the KPI cache), Express
//! (the KPI endpoint), LangChain (the brief) and Cron (the periodic refresh).
//!
//! What it does, end to end:
//!   1. Creates two collections with strict schemas and seeds them.
//!   2. Saves two stored functions that compute the KPIs with group stages.
//!   3. Caches the KPI snapshot in the key-value store with a TTL.
//!   4. Asks the native AI chat for a short executive brief from the snapshot.
//!   5. Removes everything it created.
//!
//! The stored functions do the aggregation on the server. The ratios (burn
//! percentage, delivery percentage, capacity percentage) are derived from those
//! sums in this client, because the group stage returns sums and counts.
//!
//! Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
//! environment or in a .env file in examples/rust):
//!   cd examples/rust && cargo run --example client_blueprint_business_command_center

use ekodb_client::{
    ChatMessageRequest, Client, CollectionConfig, CreateChatSessionRequest, FieldType,
    FieldTypeSchema, Function, FunctionResult, GroupFunctionConfig, GroupFunctionOp, Record,
    Schema, UserFunction,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::error::Error;

const REGIONS: [&str; 3] = ["emea", "amer", "apac"];
const PROJECTS: &str = "blueprint_cc_projects_rs";
const TEAM: &str = "blueprint_cc_team_rs";
const CACHE_KEY: &str = "blueprint_cc_kpi_snapshot_rs";
const CACHE_TTL_SECS: u64 = 300;
const DEFAULT_API_KEY: &str = "a-test-api-key-from-ekodb-0123456789";

#[derive(Serialize)]
struct ProjectRecord {
    name: &'static str,
    region: &'static str,
    status: &'static str,
    budget: f64,
    spent: f64,
    delivered_tasks: i64,
    planned_tasks: i64,
}

#[derive(Serialize)]
struct TeamRecord {
    name: &'static str,
    region: &'static str,
    capacity_hours: i64,
    allocated_hours: i64,
}

#[derive(Serialize, Deserialize)]
struct RegionKpi {
    region: String,
    projects: u64,
    budget_burn_pct: f64,
    delivery_pct: f64,
    capacity_pct: f64,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    regions: Vec<RegionKpi>,
}

const PROJECT_SEED: [ProjectRecord; 4] = [
    ProjectRecord {
        name: "Ledger migration",
        region: "emea",
        status: "on_track",
        budget: 420000.0,
        spent: 260000.0,
        delivered_tasks: 34,
        planned_tasks: 40,
    },
    ProjectRecord {
        name: "Checkout rebuild",
        region: "emea",
        status: "at_risk",
        budget: 180000.0,
        spent: 171000.0,
        delivered_tasks: 12,
        planned_tasks: 30,
    },
    ProjectRecord {
        name: "Partner portal",
        region: "amer",
        status: "on_track",
        budget: 300000.0,
        spent: 120000.0,
        delivered_tasks: 22,
        planned_tasks: 25,
    },
    ProjectRecord {
        name: "Data platform",
        region: "apac",
        status: "done",
        budget: 250000.0,
        spent: 248000.0,
        delivered_tasks: 50,
        planned_tasks: 50,
    },
];

const TEAM_SEED: [TeamRecord; 3] = [
    TeamRecord {
        name: "Platform A",
        region: "emea",
        capacity_hours: 320,
        allocated_hours: 300,
    },
    TeamRecord {
        name: "Platform B",
        region: "amer",
        capacity_hours: 280,
        allocated_hours: 150,
    },
    TeamRecord {
        name: "Platform C",
        region: "apac",
        capacity_hours: 200,
        allocated_hours: 190,
    },
];

/// Reads the environment variable, treating an empty value as unset, as the
/// TypeScript example's `||` fallback does.
fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn percent(part: f64, whole: f64) -> f64 {
    if !part.is_finite() || !whole.is_finite() || whole <= 0.0 {
        return 0.0;
    }
    (part / whole * 1000.0).round() / 10.0
}

fn string_values(values: &[&str]) -> Vec<FieldType> {
    values.iter().map(|value| FieldType::from(*value)).collect()
}

fn project_schema() -> Schema {
    Schema::new()
        .add_field("name", FieldTypeSchema::new("String").required())
        .add_field(
            "region",
            FieldTypeSchema::new("String")
                .required()
                .enums(string_values(&REGIONS)),
        )
        .add_field(
            "status",
            FieldTypeSchema::new("String")
                .required()
                .enums(string_values(&["on_track", "at_risk", "done"])),
        )
        .add_field(
            "budget",
            FieldTypeSchema::new("Float").required().range(
                Some(FieldType::Float(0.0)),
                Some(FieldType::Float(100_000_000.0)),
            ),
        )
        .add_field(
            "spent",
            FieldTypeSchema::new("Float").required().range(
                Some(FieldType::Float(0.0)),
                Some(FieldType::Float(100_000_000.0)),
            ),
        )
        .add_field(
            "delivered_tasks",
            FieldTypeSchema::new("Integer").required().range(
                Some(FieldType::Integer(0)),
                Some(FieldType::Integer(1_000_000)),
            ),
        )
        .add_field(
            "planned_tasks",
            FieldTypeSchema::new("Integer").required().range(
                Some(FieldType::Integer(0)),
                Some(FieldType::Integer(1_000_000)),
            ),
        )
}

fn team_schema() -> Schema {
    Schema::new()
        .add_field("name", FieldTypeSchema::new("String").required())
        .add_field(
            "region",
            FieldTypeSchema::new("String")
                .required()
                .enums(string_values(&REGIONS)),
        )
        .add_field(
            "capacity_hours",
            FieldTypeSchema::new("Integer")
                .required()
                .range(Some(FieldType::Integer(0)), Some(FieldType::Integer(400))),
        )
        .add_field(
            "allocated_hours",
            FieldTypeSchema::new("Integer")
                .required()
                .range(Some(FieldType::Integer(0)), Some(FieldType::Integer(400))),
        )
}

/// Stored function: budget, spend and delivery totals for each region. The
/// group stage sums the project fields on the server.
fn budget_by_region_function(label: &str) -> UserFunction {
    UserFunction::new(label, "Budget and delivery totals by region")
        .with_function(Function::FindAll {
            collection: PROJECTS.to_string(),
        })
        .with_function(Function::Group {
            by_fields: vec!["region".to_string()],
            functions: vec![
                GroupFunctionConfig::new("projects", GroupFunctionOp::Count),
                GroupFunctionConfig::new("total_budget", GroupFunctionOp::Sum)
                    .with_input_field("budget"),
                GroupFunctionConfig::new("total_spent", GroupFunctionOp::Sum)
                    .with_input_field("spent"),
                GroupFunctionConfig::new("delivered_tasks", GroupFunctionOp::Sum)
                    .with_input_field("delivered_tasks"),
                GroupFunctionConfig::new("planned_tasks", GroupFunctionOp::Sum)
                    .with_input_field("planned_tasks"),
            ],
        })
}

/// Stored function: hours allocated against capacity for each region.
fn team_capacity_function(label: &str) -> UserFunction {
    UserFunction::new(label, "Team capacity totals by region")
        .with_function(Function::FindAll {
            collection: TEAM.to_string(),
        })
        .with_function(Function::Group {
            by_fields: vec!["region".to_string()],
            functions: vec![
                GroupFunctionConfig::new("people", GroupFunctionOp::Count),
                GroupFunctionConfig::new("capacity_hours", GroupFunctionOp::Sum)
                    .with_input_field("capacity_hours"),
                GroupFunctionConfig::new("allocated_hours", GroupFunctionOp::Sum)
                    .with_input_field("allocated_hours"),
            ],
        })
}

/// Converts a typed value into a record, the way the TypeScript example passes
/// a plain object to the insert call.
fn to_record<T: Serialize>(value: &T) -> Result<Record, serde_json::Error> {
    serde_json::from_value(serde_json::to_value(value)?)
}

fn rows(result: &FunctionResult) -> Result<Vec<Value>, serde_json::Error> {
    result.records.iter().map(serde_json::to_value).collect()
}

fn number(row: &Value, field: &str) -> f64 {
    row[field].as_f64().unwrap_or(0.0)
}

fn text(row: &Value, field: &str) -> String {
    row[field].as_str().unwrap_or_default().to_string()
}

/// Runs both stored functions and derives the per-region percentages.
async fn build_snapshot(
    client: &Client,
    budget_label: &str,
    capacity_label: &str,
) -> Result<Snapshot, Box<dyn Error>> {
    let budget_result = client.call_function(budget_label, None).await?;
    let capacity_result = client.call_function(capacity_label, None).await?;

    let budget_rows = rows(&budget_result)?;
    let capacity_rows = rows(&capacity_result)?;

    let mut regions: Vec<RegionKpi> = budget_rows
        .iter()
        .map(|row| {
            let region = text(row, "region");
            let capacity = capacity_rows
                .iter()
                .find(|candidate| text(candidate, "region") == region);
            let (allocated, available) = capacity.map_or((0.0, 0.0), |candidate| {
                (
                    number(candidate, "allocated_hours"),
                    number(candidate, "capacity_hours"),
                )
            });
            RegionKpi {
                projects: number(row, "projects") as u64,
                budget_burn_pct: percent(number(row, "total_spent"), number(row, "total_budget")),
                delivery_pct: percent(number(row, "delivered_tasks"), number(row, "planned_tasks")),
                capacity_pct: percent(allocated, available),
                region,
            }
        })
        .collect();

    regions.sort_by(|a, b| a.region.cmp(&b.region));
    Ok(Snapshot { regions })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    println!("=== Business Command Center Blueprint (Rust) ===\n");

    let client = Client::builder()
        .base_url(env_or("API_BASE_URL", "http://localhost:8080"))
        .api_key(env_or("API_BASE_KEY", DEFAULT_API_KEY))
        .build()?;

    let run_id = format!(
        "{}_{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let budget_label = format!("blueprint_cc_budget_by_region_{run_id}");
    let capacity_label = format!("blueprint_cc_team_capacity_{run_id}");
    let mut chat_id: Option<String> = None;

    let operations: Result<(), Box<dyn Error>> = async {
        println!("--- 1. Collections with strict schemas ---");
        client.create_collection(PROJECTS, project_schema()).await?;
        client.create_collection(TEAM, team_schema()).await?;
        for project in &PROJECT_SEED {
            client.insert(PROJECTS, to_record(project)?, None).await?;
        }
        for member in &TEAM_SEED {
            client.insert(TEAM, to_record(member)?, None).await?;
        }
        println!(
            "Seeded {} projects and {} team records.\n",
            PROJECT_SEED.len(),
            TEAM_SEED.len()
        );

        println!("--- 2. Stored functions compute the KPIs ---");
        client
            .save_user_function(budget_by_region_function(&budget_label))
            .await?;
        client
            .save_user_function(team_capacity_function(&capacity_label))
            .await?;

        let snapshot: Snapshot = if client.kv_exists(CACHE_KEY).await? {
            println!("Cache hit: serving the KPI snapshot from the key-value store.\n");
            let cached = client
                .kv_get(CACHE_KEY)
                .await?
                .ok_or("the cached KPI snapshot expired before it was read")?;
            serde_json::from_value(cached)?
        } else {
            println!("Cache miss: computing the KPI snapshot from the functions.");
            let snapshot = build_snapshot(&client, &budget_label, &capacity_label).await?;
            let ttl = format!("{CACHE_TTL_SECS}s");
            client
                .kv_set(
                    CACHE_KEY,
                    serde_json::to_value(&snapshot)?,
                    Some(ttl.as_str()),
                )
                .await?;
            println!("Cached for {CACHE_TTL_SECS} seconds.\n");
            snapshot
        };

        if snapshot.regions.len() != REGIONS.len() {
            return Err(format!(
                "Expected KPIs for {} regions, got {}",
                REGIONS.len(),
                snapshot.regions.len()
            )
            .into());
        }
        for kpi in &snapshot.regions {
            println!(
                "{}: {} projects, burn {}%, delivery {}%, capacity {}%",
                kpi.region.to_uppercase(),
                kpi.projects,
                kpi.budget_burn_pct,
                kpi.delivery_pct,
                kpi.capacity_pct
            );
        }

        println!("\n--- 3. Native AI chat writes the executive brief ---");
        let session = client
            .create_chat_session(
                CreateChatSessionRequest::new("openai")
                    .model("gpt-6-luna")
                    .max_tokens(4096)
                    .system_prompt(
                        "You write short executive briefs. Use only the figures you are given.",
                    )
                    .collection(CollectionConfig {
                        collection_name: PROJECTS.to_string(),
                        fields: vec![],
                        search_options: None,
                    }),
            )
            .await?;
        chat_id = Some(session.chat_id.clone());
        let response = client
            .chat_message(
                &session.chat_id,
                ChatMessageRequest::new(format!(
                    "Write a three-sentence brief for an operations lead from these KPIs: {}",
                    serde_json::to_string(&snapshot)?
                )),
            )
            .await?;
        println!("{}", response.responses.join("\n"));
        Ok(())
    }
    .await;

    // Cleanup runs whether or not the steps above succeeded. A failed cleanup
    // fails the run, but the primary error from the steps is reported first.
    let mut cleanup_errors: Vec<Box<dyn Error>> = Vec::new();
    if let Some(id) = chat_id.as_deref() {
        if let Err(error) = client.delete_chat_session(id).await {
            cleanup_errors.push(error.into());
        }
    }
    for label in [&budget_label, &capacity_label] {
        if let Err(error) = client.delete_user_function(label).await {
            cleanup_errors.push(error.into());
        }
    }
    if let Err(error) = client.kv_delete(CACHE_KEY).await {
        cleanup_errors.push(error.into());
    }
    for collection in [PROJECTS, TEAM] {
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
