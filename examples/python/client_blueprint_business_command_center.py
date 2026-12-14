#!/usr/bin/env python3
"""
Business command center blueprint (Python)

Business problem: an operations lead needs executive KPIs (budget burn,
delivery rate and team capacity, by region) and a short written brief,
served from a cache, without stitching together a relational database, a
cache, an API server, an LLM orchestration layer and a cron runner.

It replaces: Postgres (records and schemas), Redis (the KPI cache), Express
(the KPI endpoint), LangChain (the brief) and Cron (the periodic refresh).

What it does, end to end:
  1. Creates two collections with strict schemas and seeds them.
  2. Saves two stored functions that compute the KPIs with group stages.
  3. Caches the KPI snapshot in the key-value store with a TTL.
  4. Asks the native AI chat for a short executive brief from the snapshot.
  5. Removes everything it created.

The stored functions do the aggregation on the server. The ratios (burn
percentage, delivery percentage, capacity percentage) are derived from those
sums in this client, because the group stage returns sums and counts.

Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
environment or in a .env file in examples/python):
  cd examples/python && python3 client_blueprint_business_command_center.py
"""

import asyncio
import json
import math
import os
import time

from dotenv import load_dotenv
from ekodb_client import (
    Client,
    FieldTypeSchemaBuilder,
    SchemaBuilder,
    Stage,
    get_value,
)

load_dotenv()

BASE_URL = os.getenv("API_BASE_URL", "http://localhost:8080")
API_KEY = os.getenv("API_BASE_KEY", "a-test-api-key-from-ekodb-0123456789")

REGIONS = ["emea", "amer", "apac"]
PROJECTS = "blueprint_cc_projects_py"
TEAM = "blueprint_cc_team_py"
CACHE_KEY = "blueprint_cc_kpi_snapshot_py"
CACHE_TTL_SECS = 300
RUN_ID = f"{os.getpid()}_{int(time.time() * 1000)}"

PROJECT_SEED = [
    {
        "name": "Ledger migration",
        "region": "emea",
        "status": "on_track",
        "budget": 420000,
        "spent": 260000,
        "delivered_tasks": 34,
        "planned_tasks": 40,
    },
    {
        "name": "Checkout rebuild",
        "region": "emea",
        "status": "at_risk",
        "budget": 180000,
        "spent": 171000,
        "delivered_tasks": 12,
        "planned_tasks": 30,
    },
    {
        "name": "Partner portal",
        "region": "amer",
        "status": "on_track",
        "budget": 300000,
        "spent": 120000,
        "delivered_tasks": 22,
        "planned_tasks": 25,
    },
    {
        "name": "Data platform",
        "region": "apac",
        "status": "done",
        "budget": 250000,
        "spent": 248000,
        "delivered_tasks": 50,
        "planned_tasks": 50,
    },
]

TEAM_SEED = [
    {
        "name": "Platform A",
        "region": "emea",
        "capacity_hours": 320,
        "allocated_hours": 300,
    },
    {
        "name": "Platform B",
        "region": "amer",
        "capacity_hours": 280,
        "allocated_hours": 150,
    },
    {
        "name": "Platform C",
        "region": "apac",
        "capacity_hours": 200,
        "allocated_hours": 190,
    },
]


def percent(part, whole):
    """Percentage to one decimal place, rounding half up."""
    if not math.isfinite(part) or not math.isfinite(whole) or whole <= 0:
        return 0
    return math.floor((part / whole) * 1000 + 0.5) / 10


def project_schema():
    return (
        SchemaBuilder()
        .add_field("name", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "region",
            FieldTypeSchemaBuilder("String").required().enums(REGIONS),
        )
        .add_field(
            "status",
            FieldTypeSchemaBuilder("String")
            .required()
            .enums(["on_track", "at_risk", "done"]),
        )
        .add_field(
            "budget",
            FieldTypeSchemaBuilder("Float").required().range(0, 100000000),
        )
        .add_field(
            "spent",
            FieldTypeSchemaBuilder("Float").required().range(0, 100000000),
        )
        .add_field(
            "delivered_tasks",
            FieldTypeSchemaBuilder("Integer").required().range(0, 1000000),
        )
        .add_field(
            "planned_tasks",
            FieldTypeSchemaBuilder("Integer").required().range(0, 1000000),
        )
        .build()
    )


def team_schema():
    return (
        SchemaBuilder()
        .add_field("name", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "region",
            FieldTypeSchemaBuilder("String").required().enums(REGIONS),
        )
        .add_field(
            "capacity_hours",
            FieldTypeSchemaBuilder("Integer").required().range(0, 400),
        )
        .add_field(
            "allocated_hours",
            FieldTypeSchemaBuilder("Integer").required().range(0, 400),
        )
        .build()
    )


def budget_by_region_function(label):
    """Stored function: budget, spend and delivery totals for each region. The
    group stage sums the project fields on the server."""
    return {
        "label": label,
        "name": "Budget and delivery totals by region",
        "parameters": {},
        "functions": [
            Stage.find_all(PROJECTS),
            Stage.group(
                ["region"],
                [
                    {"output_field": "projects", "operation": "Count"},
                    {
                        "output_field": "total_budget",
                        "operation": "Sum",
                        "input_field": "budget",
                    },
                    {
                        "output_field": "total_spent",
                        "operation": "Sum",
                        "input_field": "spent",
                    },
                    {
                        "output_field": "delivered_tasks",
                        "operation": "Sum",
                        "input_field": "delivered_tasks",
                    },
                    {
                        "output_field": "planned_tasks",
                        "operation": "Sum",
                        "input_field": "planned_tasks",
                    },
                ],
            ),
        ],
    }


def team_capacity_function(label):
    """Stored function: hours allocated against capacity for each region."""
    return {
        "label": label,
        "name": "Team capacity totals by region",
        "parameters": {},
        "functions": [
            Stage.find_all(TEAM),
            Stage.group(
                ["region"],
                [
                    {"output_field": "people", "operation": "Count"},
                    {
                        "output_field": "capacity_hours",
                        "operation": "Sum",
                        "input_field": "capacity_hours",
                    },
                    {
                        "output_field": "allocated_hours",
                        "operation": "Sum",
                        "input_field": "allocated_hours",
                    },
                ],
            ),
        ],
    }


async def build_snapshot(client, budget_label, capacity_label):
    """Runs both stored functions and derives the per-region percentages."""
    budget_result = await client.call_function(budget_label)
    capacity_result = await client.call_function(capacity_label)

    capacity_by_region = {
        str(get_value(row["region"])): row for row in capacity_result["records"]
    }
    regions = []
    for row in budget_result["records"]:
        region = str(get_value(row["region"]))
        capacity = capacity_by_region.get(region, {})
        regions.append(
            {
                "region": region,
                "projects": int(get_value(row["projects"])),
                "budget_burn_pct": percent(
                    float(get_value(row["total_spent"])),
                    float(get_value(row["total_budget"])),
                ),
                "delivery_pct": percent(
                    float(get_value(row["delivered_tasks"])),
                    float(get_value(row["planned_tasks"])),
                ),
                "capacity_pct": percent(
                    float(get_value(capacity.get("allocated_hours", 0))),
                    float(get_value(capacity.get("capacity_hours", 0))),
                ),
            }
        )

    regions.sort(key=lambda kpi: kpi["region"])
    return {"regions": regions}


async def attempt(errors, action, *args):
    """Run one cleanup step. A failure is recorded so the remaining steps still run."""
    try:
        await action(*args)
    except Exception as error:
        errors.append(error)


async def main():
    print("=== Business Command Center Blueprint (Python) ===\n")

    client = Client.new(BASE_URL, API_KEY)

    budget_label = f"bp_budget_{RUN_ID}"
    capacity_label = f"bp_cap_{RUN_ID}"
    function_labels = [budget_label, capacity_label]
    chat_id = None
    primary_error = None
    cleanup_errors = []

    try:
        print("--- 1. Collections with strict schemas ---")
        await client.create_collection(PROJECTS, project_schema())
        await client.create_collection(TEAM, team_schema())
        for project in PROJECT_SEED:
            await client.insert(PROJECTS, project)
        for member in TEAM_SEED:
            await client.insert(TEAM, member)
        print(
            f"Seeded {len(PROJECT_SEED)} projects and {len(TEAM_SEED)} team records.\n"
        )

        print("--- 2. Stored functions compute the KPIs ---")
        await client.save_user_function(budget_by_region_function(budget_label))
        await client.save_user_function(team_capacity_function(capacity_label))

        if await client.kv_exists(CACHE_KEY):
            print("Cache hit: serving the KPI snapshot from the key-value store.\n")
            cached = await client.kv_get(CACHE_KEY)
            cached_value = get_value(cached["value"])
            snapshot = (
                json.loads(cached_value)
                if isinstance(cached_value, str)
                else cached_value
            )
        else:
            print("Cache miss: computing the KPI snapshot from the functions.")
            snapshot = await build_snapshot(client, budget_label, capacity_label)
            await client.kv_set(CACHE_KEY, snapshot, ttl=f"{CACHE_TTL_SECS}s")
            print(f"Cached for {CACHE_TTL_SECS} seconds.\n")

        if len(snapshot["regions"]) != len(REGIONS):
            raise RuntimeError(
                f"Expected KPIs for {len(REGIONS)} regions, got {len(snapshot['regions'])}"
            )
        for kpi in snapshot["regions"]:
            print(
                f"{kpi['region'].upper()}: {kpi['projects']} projects, "
                f"burn {kpi['budget_burn_pct']:g}%, delivery {kpi['delivery_pct']:g}%, "
                f"capacity {kpi['capacity_pct']:g}%"
            )

        print("\n--- 3. Native AI chat writes the executive brief ---")
        session = await client.create_chat_session(
            collections=[(PROJECTS, [])],
            llm_provider="openai",
            llm_model="gpt-6-luna",
            max_tokens=4096,
            system_prompt="You write short executive briefs. Use only the figures you are given.",
        )
        chat_id = session["chat_id"]
        response = await client.chat_message(
            chat_id,
            "Write a three-sentence brief for an operations lead from these KPIs: "
            f"{json.dumps(snapshot)}",
        )
        print("\n".join(response["responses"]))
    except Exception as error:
        primary_error = error
    finally:
        if chat_id is not None:
            await attempt(cleanup_errors, client.delete_chat_session, chat_id)
        for label in function_labels:
            await attempt(cleanup_errors, client.delete_user_function, label)
        await attempt(cleanup_errors, client.kv_delete, CACHE_KEY)
        await attempt(cleanup_errors, client.delete_collection, PROJECTS)
        await attempt(cleanup_errors, client.delete_collection, TEAM)

    # A failed cleanup fails the run: leftover collections would skew the next run.
    if primary_error is not None:
        raise primary_error
    if cleanup_errors:
        raise cleanup_errors[0]

    print("\nBlueprint complete.")


if __name__ == "__main__":
    asyncio.run(main())
