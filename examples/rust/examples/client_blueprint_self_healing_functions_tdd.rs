//! Self-healing functions blueprint, test-first promotion (Rust)
//!
//! Business problem: an order intake function must not reach production with a
//! changed contract. Every stored function ships with its own fixtures and a
//! test function. A run checks each fixture against the function, logs what it
//! observed, and promotes the function only when every case matches its
//! expectation. A failing case blocks promotion, and the log says which case
//! broke, so the next change is verified before it is promoted again.
//!
//! It replaces: Express (the endpoint), Prisma (the fixtures and test data),
//! Redis (the promotion state), Airflow (the test run) and Datadog (the
//! failure log).
//!
//! What "self-healing" means here, precisely: a regression is detected before
//! promotion and blocks it, and the failure is recorded where the next run can
//! read it. The example does not rewrite a broken function on its own. Repair is
//! a function update, after which the next run has to pass before the function is
//! promoted again.
//!
//! What it does, end to end:
//!   1. Creates the orders, fixture, test-log and promotion collections.
//!   2. Saves the target stored function (order intake) and its coupled test
//!      function, test_<target>, which calls the target with fixture inputs.
//!   3. Runs a suite with one deliberately wrong expectation. The harness logs
//!      the mismatch and blocks promotion. This shows the gate working.
//!   4. Runs the correct suite. Every case matches and the function is promoted.
//!   5. Removes everything it created.
//!
//! Expected statuses: 201 means the test function accepted the case (the target
//! ran); 400 means the input was refused before anything ran.
//!
//! Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
//! environment or in a .env file in examples/rust):
//!   cd examples/rust && cargo run --example client_blueprint_self_healing_functions_tdd

use ekodb_client::{
    Client, Error as ClientError, FieldType, FieldTypeSchema, Function, ParameterDefinition,
    Record, Schema, UserFunction,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;

const ORDERS: &str = "blueprint_tdd_orders_rs";
const TEST_LOGS: &str = "blueprint_tdd_function_test_logs_rs";
const REGISTRY: &str = "blueprint_tdd_registry_rs";
const DEFAULT_API_KEY: &str = "a-test-api-key-from-ekodb-0123456789";

/// One fixture: the inputs to send and the status the function must return.
#[derive(Serialize)]
struct Fixture {
    case_name: &'static str,
    sku: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    quantity: Option<i64>,
    expected_status: u16,
}

/// Correct expectations: the valid order is accepted, the order without quantity is refused.
fn good_suite() -> Vec<Fixture> {
    vec![
        Fixture {
            case_name: "valid_order",
            sku: "SKU-100",
            quantity: Some(3),
            expected_status: 201,
        },
        Fixture {
            case_name: "missing_quantity",
            sku: "SKU-101",
            quantity: None,
            expected_status: 400,
        },
    ]
}

/// Same cases, but one expectation is wrong, so the gate must block.
fn bad_suite() -> Vec<Fixture> {
    let mut suite = good_suite();
    suite.push(Fixture {
        case_name: "wrong_expectation",
        sku: "SKU-102",
        quantity: None,
        expected_status: 201,
    });
    suite
}

/// The names one run's functions and collections carry.
struct RunNames {
    run_id: String,
    target: String,
    test_function: String,
    fixtures: String,
}

struct SuiteVerdict {
    status: &'static str,
    failed: Vec<&'static str>,
}

/// Reads the environment variable, treating an empty value as unset, as the
/// TypeScript example's `||` fallback does.
fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn orders_schema() -> Schema {
    Schema::new()
        .add_field("sku", FieldTypeSchema::new("String").required())
        .add_field(
            "status",
            FieldTypeSchema::new("String")
                .required()
                .enums(vec![FieldType::from("accepted")]),
        )
}

fn fixtures_schema() -> Schema {
    Schema::new()
        .add_field("case_name", FieldTypeSchema::new("String").required())
        .add_field("sku", FieldTypeSchema::new("String").required())
        .add_field("quantity", FieldTypeSchema::new("Integer"))
        .add_field(
            "expected_status",
            FieldTypeSchema::new("Integer").required(),
        )
}

fn log_schema() -> Schema {
    Schema::new()
        .add_field("run_id", FieldTypeSchema::new("String").required())
        .add_field("case_name", FieldTypeSchema::new("String").required())
        .add_field("function_label", FieldTypeSchema::new("String").required())
        .add_field(
            "expected_status",
            FieldTypeSchema::new("Integer").required(),
        )
        .add_field(
            "observed_status",
            FieldTypeSchema::new("Integer").required(),
        )
        .add_field("passed", FieldTypeSchema::new("Boolean").required())
}

fn registry_schema() -> Schema {
    Schema::new()
        .add_field("function_label", FieldTypeSchema::new("String").required())
        .add_field(
            "status",
            FieldTypeSchema::new("String").required().enums(vec![
                FieldType::from("promoted"),
                FieldType::from("blocked"),
            ]),
        )
        .add_field("run_id", FieldTypeSchema::new("String").required())
        .add_field("failed_cases", FieldTypeSchema::new("Integer").required())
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

/// Target: validates the order and writes it. The required parameters are the contract.
fn target_function(label: &str) -> UserFunction {
    UserFunction::new(label, "Order intake")
        .with_parameter(ParameterDefinition::new("sku").required())
        .with_parameter(ParameterDefinition::new("quantity").required())
        .with_function(Function::Insert {
            collection: ORDERS.to_string(),
            record: json!({"sku": "{{sku}}", "status": "accepted"}),
            bypass_ripple: None,
            ttl: None,
        })
        .with_function(respond(
            &[
                ("sku", json!("{{sku}}")),
                ("quantity", json!("{{quantity}}")),
                ("status", json!("accepted")),
            ],
            201,
        ))
}

/// Coupled test function: runs the target with the fixture's inputs. It shares
/// the target's required parameters, so an input the target refuses is refused
/// here too, and the harness sees the same status.
fn test_function(label: &str, target: &str) -> UserFunction {
    UserFunction::new(label, "Test: order intake against fixtures")
        .with_parameter(ParameterDefinition::new("sku").required())
        .with_parameter(ParameterDefinition::new("quantity").required())
        .with_function(Function::CallFunction {
            function_label: target.to_string(),
            params: Some(HashMap::from([
                ("sku".to_string(), json!("{{sku}}")),
                ("quantity".to_string(), json!("{{quantity}}")),
            ])),
        })
        .with_function(respond(&[("checked", json!(true))], 201))
}

/// Converts a typed value into a record, the way the TypeScript example passes
/// a plain object to the insert call.
fn to_record<T: Serialize>(value: &T) -> Result<Record, serde_json::Error> {
    serde_json::from_value(serde_json::to_value(value)?)
}

fn record_from(value: Value) -> Result<Record, serde_json::Error> {
    serde_json::from_value(value)
}

/// The HTTP status a stored-function call answered with. A non-2xx answer is an
/// API error carrying its status; any other failure is recorded as 500.
fn observed_status(error: &ClientError) -> u16 {
    match error {
        ClientError::Api { code, .. } => *code,
        _ => 500,
    }
}

/// Inputs for one fixture's call. A quantity the fixture does not carry is
/// omitted, as the TypeScript example's undefined value is dropped from the JSON.
fn fixture_params(fixture: &Fixture) -> HashMap<String, FieldType> {
    let mut params = HashMap::from([("sku".to_string(), FieldType::from(fixture.sku))]);
    if let Some(quantity) = fixture.quantity {
        params.insert("quantity".to_string(), FieldType::from(quantity));
    }
    params
}

/// Runs every fixture through the coupled test function, logs each result, and
/// promotes the target only when every case matches its expected status.
async fn run_suite(
    client: &Client,
    names: &RunNames,
    fixtures: &[Fixture],
) -> Result<SuiteVerdict, Box<dyn Error>> {
    // Mock fixture collection: the suite's inputs are stored, so a failing run can be inspected.
    for fixture in fixtures {
        client
            .insert(&names.fixtures, to_record(fixture)?, None)
            .await?;
    }

    let mut failed: Vec<&'static str> = Vec::new();
    for fixture in fixtures {
        let observed = match client
            .call_function(&names.test_function, Some(fixture_params(fixture)))
            .await
        {
            Ok(_) => 201,
            Err(error) => observed_status(&error),
        };
        let passed = observed == fixture.expected_status;
        client
            .insert(
                TEST_LOGS,
                record_from(json!({
                    "run_id": names.run_id,
                    "case_name": fixture.case_name,
                    "function_label": names.target,
                    "expected_status": fixture.expected_status,
                    "observed_status": observed,
                    "passed": passed,
                }))?,
                None,
            )
            .await?;
        println!(
            "  {} {}: expected {}, observed {}",
            if passed { "pass" } else { "FAIL" },
            fixture.case_name,
            fixture.expected_status,
            observed
        );
        if !passed {
            failed.push(fixture.case_name);
        }
    }

    let status = if failed.is_empty() {
        "promoted"
    } else {
        "blocked"
    };
    client
        .insert(
            REGISTRY,
            record_from(json!({
                "function_label": names.target,
                "status": status,
                "run_id": names.run_id,
                "failed_cases": failed.len(),
            }))?,
            None,
        )
        .await?;
    Ok(SuiteVerdict { status, failed })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    println!("=== Self-healing Functions Blueprint (Rust) ===\n");

    let client = Client::builder()
        .base_url(env_or("API_BASE_URL", "http://localhost:8080"))
        .api_key(env_or("API_BASE_KEY", DEFAULT_API_KEY))
        .build()?;

    let run_id = format!(
        "{}_{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let target = format!("blueprint_tdd_order_intake_{run_id}");
    let names = RunNames {
        test_function: format!("test_{target}"),
        fixtures: format!("test_{target}_fixtures"),
        target,
        run_id,
    };

    let operations: Result<(), Box<dyn Error>> = async {
        println!("--- 1. Collections ---");
        client.create_collection(ORDERS, orders_schema()).await?;
        client
            .create_collection(&names.fixtures, fixtures_schema())
            .await?;
        client.create_collection(TEST_LOGS, log_schema()).await?;
        client
            .create_collection(REGISTRY, registry_schema())
            .await?;
        println!();

        println!("--- 2. Target and coupled test function ---");
        client
            .save_user_function(target_function(&names.target))
            .await?;
        client
            .save_user_function(test_function(&names.test_function, &names.target))
            .await?;
        println!("Saved {} and {}.\n", names.target, names.test_function);

        println!("--- 3. Suite with a wrong expectation must block promotion ---");
        let blocked = run_suite(&client, &names, &bad_suite()).await?;
        println!(
            "Verdict: {} (failed: {})",
            blocked.status,
            blocked.failed.join(", ")
        );
        if blocked.status != "blocked" || blocked.failed.len() != 1 {
            return Err("The gate did not block the function on the wrong expectation".into());
        }
        println!();

        println!("--- 4. Correct suite promotes the function ---");
        let promoted = run_suite(&client, &names, &good_suite()).await?;
        println!("Verdict: {}", promoted.status);
        if promoted.status != "promoted" {
            return Err(format!("Expected promotion, got: {}", promoted.failed.join(", ")).into());
        }
        Ok(())
    }
    .await;

    // Cleanup runs whether or not the steps above succeeded. A failed cleanup
    // fails the run, but the primary error from the steps is reported first.
    let mut cleanup_errors: Vec<Box<dyn Error>> = Vec::new();
    for label in [&names.test_function, &names.target] {
        if let Err(error) = client.delete_user_function(label).await {
            cleanup_errors.push(error.into());
        }
    }
    for collection in [names.fixtures.as_str(), ORDERS, TEST_LOGS, REGISTRY] {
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
