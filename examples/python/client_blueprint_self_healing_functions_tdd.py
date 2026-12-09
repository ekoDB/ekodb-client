#!/usr/bin/env python3
"""
Self-healing functions blueprint, test-first promotion (Python)

Business problem: an order intake function must not reach production with a
changed contract. Every stored function ships with its own fixtures and a
test function. A run checks each fixture against the function, logs what it
observed, and promotes the function only when every case matches its
expectation. A failing case blocks promotion, and the log says which case
broke, so the next change is verified before it is promoted again.

It replaces: Express (the endpoint), Prisma (the fixtures and test data),
Redis (the promotion state), Airflow (the test run) and Datadog (the
failure log).

What "self-healing" means here, precisely: a regression is detected before
promotion and blocks it, and the failure is recorded where the next run can
read it. The example does not rewrite a broken function on its own. Repair is
a function update, after which the next run has to pass before the function is
promoted again.

What it does, end to end:
  1. Creates the orders, fixture, test-log and promotion collections.
  2. Saves the target stored function (order intake) and its coupled test
     function, test_<target>, which calls the target with fixture inputs.
  3. Runs a suite with one deliberately wrong expectation. The harness logs
     the mismatch and blocks promotion. This shows the gate working.
  4. Runs the correct suite. Every case matches and the function is promoted.
  5. Removes everything it created.

Expected statuses: 201 means the test function accepted the case (the target
ran); 400 means the input was refused before anything ran.

Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
environment or in a .env file in examples/python):
  cd examples/python && python3 client_blueprint_self_healing_functions_tdd.py
"""

import asyncio
import os
import time

from dotenv import load_dotenv
from ekodb_client import (
    ApiError,
    Client,
    FieldTypeSchemaBuilder,
    RateLimitError,
    SchemaBuilder,
    Stage,
)

load_dotenv()

BASE_URL = os.getenv("API_BASE_URL", "http://localhost:8080")
API_KEY = os.getenv("API_BASE_KEY", "a-test-api-key-from-ekodb-0123456789")

RUN_ID = f"{os.getpid()}_{int(time.time() * 1000)}"
TARGET = f"blueprint_tdd_order_intake_{RUN_ID}"
TEST_FUNCTION = f"test_{TARGET}"
FIXTURES = f"test_{TARGET}_fixtures"
ORDERS = "blueprint_tdd_orders_py"
TEST_LOGS = "blueprint_tdd_function_test_logs_py"
REGISTRY = "blueprint_tdd_registry_py"

# Correct expectations: the valid order is accepted, the order without quantity is refused.
GOOD_SUITE = [
    {
        "case_name": "valid_order",
        "sku": "SKU-100",
        "quantity": 3,
        "expected_status": 201,
    },
    {"case_name": "missing_quantity", "sku": "SKU-101", "expected_status": 400},
]

# Same cases, but one expectation is wrong, so the gate must block.
BAD_SUITE = GOOD_SUITE + [
    {"case_name": "wrong_expectation", "sku": "SKU-102", "expected_status": 201},
]


def orders_schema():
    return (
        SchemaBuilder()
        .add_field("sku", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "status",
            FieldTypeSchemaBuilder("String").required().enums(["accepted"]),
        )
        .build()
    )


def fixtures_schema():
    return (
        SchemaBuilder()
        .add_field("case_name", FieldTypeSchemaBuilder("String").required())
        .add_field("sku", FieldTypeSchemaBuilder("String").required())
        .add_field("quantity", FieldTypeSchemaBuilder("Integer"))
        .add_field("expected_status", FieldTypeSchemaBuilder("Integer").required())
        .build()
    )


def log_schema():
    return (
        SchemaBuilder()
        .add_field("run_id", FieldTypeSchemaBuilder("String").required())
        .add_field("case_name", FieldTypeSchemaBuilder("String").required())
        .add_field("function_label", FieldTypeSchemaBuilder("String").required())
        .add_field("expected_status", FieldTypeSchemaBuilder("Integer").required())
        .add_field("observed_status", FieldTypeSchemaBuilder("Integer").required())
        .add_field("passed", FieldTypeSchemaBuilder("Boolean").required())
        .build()
    )


def registry_schema():
    return (
        SchemaBuilder()
        .add_field("function_label", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "status",
            FieldTypeSchemaBuilder("String").required().enums(["promoted", "blocked"]),
        )
        .add_field("run_id", FieldTypeSchemaBuilder("String").required())
        .add_field("failed_cases", FieldTypeSchemaBuilder("Integer").required())
        .build()
    )


def target_function(label):
    """Target: validates the order and writes it. The required parameters are the contract."""
    return {
        "label": label,
        "name": "Order intake",
        "parameters": {"sku": {"required": True}, "quantity": {"required": True}},
        "functions": [
            Stage.insert(ORDERS, {"sku": "{{sku}}", "status": "accepted"}),
            Stage.return_response(
                {"sku": "{{sku}}", "quantity": "{{quantity}}", "status": "accepted"},
                201,
            ),
        ],
    }


def test_function(label):
    """Coupled test function: runs the target with the fixture's inputs. It shares
    the target's required parameters, so an input the target refuses is refused
    here too, and the harness sees the same status."""
    return {
        "label": label,
        "name": "Test: order intake against fixtures",
        "parameters": {"sku": {"required": True}, "quantity": {"required": True}},
        "functions": [
            Stage.call_function(TARGET, {"sku": "{{sku}}", "quantity": "{{quantity}}"}),
            Stage.return_response({"checked": True}, 201),
        ],
    }


def status_of(error):
    """HTTP status carried by an SDK error, or None for any other error."""
    if isinstance(error, (ApiError, RateLimitError)):
        return error.status
    return None


async def run_suite(client, fixtures):
    """Runs every fixture through the coupled test function, logs each result, and
    promotes the target only when every case matches its expected status.
    Returns the verdict status and the names of the failed cases."""
    # The suite's inputs are stored, so a failing run can be inspected.
    for fixture in fixtures:
        await client.insert(FIXTURES, fixture)

    failed = []
    for fixture in fixtures:
        params = {key: fixture[key] for key in ("sku", "quantity") if key in fixture}
        try:
            await client.call_function(TEST_FUNCTION, params)
            observed = 201
        except Exception as error:
            observed = status_of(error)
            if observed is None:
                observed = 500
        passed = observed == fixture["expected_status"]
        await client.insert(
            TEST_LOGS,
            {
                "run_id": RUN_ID,
                "case_name": fixture["case_name"],
                "function_label": TARGET,
                "expected_status": fixture["expected_status"],
                "observed_status": observed,
                "passed": passed,
            },
        )
        verdict = "pass" if passed else "FAIL"
        print(
            f"  {verdict} {fixture['case_name']}: expected "
            f"{fixture['expected_status']}, observed {observed}"
        )
        if not passed:
            failed.append(fixture["case_name"])

    status = "promoted" if not failed else "blocked"
    await client.insert(
        REGISTRY,
        {
            "function_label": TARGET,
            "status": status,
            "run_id": RUN_ID,
            "failed_cases": len(failed),
        },
    )
    return status, failed


async def attempt(errors, action, *args):
    """Run one cleanup step. A failure is recorded so the remaining steps still run."""
    try:
        await action(*args)
    except Exception as error:
        errors.append(error)


async def main():
    print("=== Self-healing Functions Blueprint (Python) ===\n")

    client = Client.new(BASE_URL, API_KEY)

    labels = [TEST_FUNCTION, TARGET]
    collections = [FIXTURES, ORDERS, TEST_LOGS, REGISTRY]
    primary_error = None
    cleanup_errors = []

    try:
        print("--- 1. Collections ---")
        await client.create_collection(ORDERS, orders_schema())
        await client.create_collection(FIXTURES, fixtures_schema())
        await client.create_collection(TEST_LOGS, log_schema())
        await client.create_collection(REGISTRY, registry_schema())
        print("")

        print("--- 2. Target and coupled test function ---")
        await client.save_user_function(target_function(TARGET))
        await client.save_user_function(test_function(TEST_FUNCTION))
        print(f"Saved {TARGET} and {TEST_FUNCTION}.\n")

        print("--- 3. Suite with a wrong expectation must block promotion ---")
        blocked_status, blocked_failed = await run_suite(client, BAD_SUITE)
        print(f"Verdict: {blocked_status} (failed: {', '.join(blocked_failed)})")
        if blocked_status != "blocked" or len(blocked_failed) != 1:
            raise RuntimeError(
                "The gate did not block the function on the wrong expectation"
            )
        print("")

        print("--- 4. Correct suite promotes the function ---")
        promoted_status, promoted_failed = await run_suite(client, GOOD_SUITE)
        print(f"Verdict: {promoted_status}")
        if promoted_status != "promoted":
            raise RuntimeError(f"Expected promotion, got: {', '.join(promoted_failed)}")
    except Exception as error:
        primary_error = error
    finally:
        for label in labels:
            await attempt(cleanup_errors, client.delete_user_function, label)
        for name in collections:
            await attempt(cleanup_errors, client.delete_collection, name)

    # A failed cleanup fails the run: leftover collections would skew the next run.
    if primary_error is not None:
        raise primary_error
    if cleanup_errors:
        raise cleanup_errors[0]

    print("\nBlueprint complete.")


if __name__ == "__main__":
    asyncio.run(main())
