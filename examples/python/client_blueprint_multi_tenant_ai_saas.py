#!/usr/bin/env python3
"""
Multi-tenant AI SaaS blueprint (Python)

Business problem: a support product serves several tenants from one
platform. Each tenant's tickets must stay isolated, searches must be
rate-limited per tenant and user, every action must leave an audit trail,
and a refund must not move money until a second person has approved it.

It replaces: Postgres (tenant data), Pinecone (vector search), Redis (the
rate-limit counters), BullMQ (the refund job queue) and Sentry (the audit
trail).

What it does, end to end:
  1. Creates one collection per tenant, so each tenant's tickets are isolated
     by collection, and seeds it with embedded ticket text.
  2. Saves a stored API function that rate-limits searches per tenant and
     user with a KV-backed counter and writes the audit row. Searches call it
     first.
  3. Runs a hybrid full-text and vector search inside one tenant's collection.
  4. Drives refunds through an approval state machine:
     requested -> approved -> refunded, or requested -> rejected.
  5. Executes an approved refund through a stored function guarded by an
     idempotency claim, so a repeated call cannot refund twice.
  6. Removes everything it created.

About the approval gate: the Python SDK has no server-side approval API,
so the approval workflow is an application-level state machine in this file.
This file checks each transition: a requester cannot approve their own refund,
and only an approved refund can be executed. Those checks are a read followed
by a write, so they assume one operator at a time. A deployment with several
approvers racing on the same refund needs a conditional update on the server.
The money-moving step is the only server-side effect, and its idempotency
claim is what stops a double refund.

Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
environment or in a .env file in examples/python):
  cd examples/python && python3 client_blueprint_multi_tenant_ai_saas.py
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
    field_vector,
    get_value,
)

load_dotenv()

BASE_URL = os.getenv("API_BASE_URL", "http://localhost:8080")
API_KEY = os.getenv("API_BASE_KEY", "a-test-api-key-from-ekodb-0123456789")

TENANTS = ["acme", "globex"]
REFUNDS = "blueprint_saas_refunds_py"
AUDIT = "blueprint_saas_audit_py"
EMBED_MODEL = "text-embedding-3-small"
RATE_LIMIT = 5
RATE_WINDOW_SECS = 60
RUN_ID = f"{os.getpid()}_{int(time.time() * 1000)}"

# Allowed refund transitions. Anything else is refused before any write.
TRANSITIONS = {
    "requested": ["approved", "rejected"],
    "approved": ["refunded"],
    "rejected": [],
    "refunded": [],
}

TICKETS = {
    "acme": [
        {
            "title": "Invoice export fails",
            "body": "CSV export of invoices times out for accounts with many invoices",
        },
        {
            "title": "Password reset email",
            "body": "Reset emails arrive without the sign-in link",
        },
    ],
    "globex": [
        {
            "title": "Export timeout",
            "body": "Large report exports time out before the download starts",
        },
        {
            "title": "Billing address change",
            "body": "Changing the billing address does not update future invoices",
        },
    ],
}


def ticket_collection(tenant):
    return f"blueprint_saas_tickets_{tenant}_py"


def ticket_schema():
    return (
        SchemaBuilder()
        .add_field("tenant_id", FieldTypeSchemaBuilder("String").required())
        .add_field("title", FieldTypeSchemaBuilder("String").required())
        .add_field("body", FieldTypeSchemaBuilder("String").required())
        .add_field("embedding", FieldTypeSchemaBuilder("Vector").required())
        .build()
    )


def refund_schema():
    return (
        SchemaBuilder()
        .add_field("tenant_id", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "amount",
            FieldTypeSchemaBuilder("Float").required().range(0, 1000000),
        )
        .add_field("reason", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "status",
            FieldTypeSchemaBuilder("String")
            .required()
            .enums(["requested", "approved", "rejected", "refunded"]),
        )
        .add_field("requested_by", FieldTypeSchemaBuilder("String").required())
        .add_field("decided_by", FieldTypeSchemaBuilder("String"))
        .build()
    )


def audit_schema():
    return (
        SchemaBuilder()
        .add_field("tenant_id", FieldTypeSchemaBuilder("String").required())
        .add_field("actor", FieldTypeSchemaBuilder("String").required())
        .add_field("action", FieldTypeSchemaBuilder("String").required())
        .add_field("target", FieldTypeSchemaBuilder("String").required())
        .build()
    )


def search_gate_function(label):
    """Stored API function: per-tenant, per-user search gate. The KV-backed rate
    limit counts calls in a fixed window. Over the limit it returns 429 without
    writing anything; under it, it writes the audit row and returns 200."""
    return {
        "label": label,
        "name": "Tenant search gate",
        "parameters": {"tenant_id": {"required": True}, "user_id": {"required": True}},
        "functions": [
            Stage.rate_limit(
                f"blueprint:saas:{RUN_ID}:search:" "{{tenant_id}}:{{user_id}}",
                RATE_LIMIT,
                RATE_WINDOW_SECS,
                "rl",
                on_exceed="skip",
            ),
            Stage.if_condition(
                {
                    "type": "FieldEquals",
                    "value": {"field": "rl.allowed", "value": False},
                },
                then_functions=[Stage.return_response({"status": "rate_limited"}, 429)],
                else_functions=[
                    Stage.insert(
                        AUDIT,
                        {
                            "tenant_id": "{{tenant_id}}",
                            "actor": "{{user_id}}",
                            "action": "search",
                            "target": "tickets",
                        },
                    ),
                    Stage.return_response({"status": "allowed"}, 200),
                ],
            ),
        ],
    }


def refund_execute_function(label):
    """Stored API function that moves money. The idempotency claim is keyed on the
    refund id, so only the first call executes; a repeat returns 409."""
    return {
        "label": label,
        "name": "Execute an approved refund once",
        "parameters": {
            "refund_id": {"required": True},
            "tenant_id": {"required": True},
            "actor": {"required": True},
        },
        "functions": [
            Stage.idempotency_claim(
                f"blueprint:saas:{RUN_ID}:refund:" "{{refund_id}}",
                86400,
                "claim",
            ),
            Stage.if_condition(
                {
                    "type": "FieldEquals",
                    "value": {"field": "claim.claimed", "value": False},
                },
                then_functions=[
                    Stage.return_response({"status": "already_executed"}, 409)
                ],
                else_functions=[
                    Stage.update_by_id(
                        REFUNDS,
                        "{{refund_id}}",
                        {"status": "refunded", "decided_by": "{{actor}}"},
                    ),
                    Stage.insert(
                        AUDIT,
                        {
                            "tenant_id": "{{tenant_id}}",
                            "actor": "{{actor}}",
                            "action": "refund_executed",
                            "target": "{{refund_id}}",
                        },
                    ),
                    Stage.return_response({"status": "refunded"}, 200),
                ],
            ),
        ],
    }


def status_of(error):
    """HTTP status carried by an SDK error, or None for any other error."""
    if isinstance(error, (ApiError, RateLimitError)):
        return error.status
    return None


async def transition_refund(client, refund_id, next_status, actor):
    """Moves a refund to next_status after checking the state machine and the
    approval rule, then records who decided and writes the audit row."""
    current = await client.find_by_id(REFUNDS, refund_id)
    current_status = get_value(current["status"])
    if next_status not in TRANSITIONS[current_status]:
        raise RuntimeError(
            f"refund {refund_id}: cannot move from {current_status} to {next_status}"
        )
    if next_status == "approved" and actor == get_value(current["requested_by"]):
        raise RuntimeError(f"refund {refund_id}: the requester cannot approve it")
    await client.update(
        REFUNDS, refund_id, {"status": next_status, "decided_by": actor}
    )
    await client.insert(
        AUDIT,
        {
            "tenant_id": get_value(current["tenant_id"]),
            "actor": actor,
            "action": f"refund_{next_status}",
            "target": refund_id,
        },
    )


async def execute_refund(client, execute_label, refund_id, actor):
    """Executes a refund only from the approved state, then through the stored function."""
    current = await client.find_by_id(REFUNDS, refund_id)
    if get_value(current["status"]) != "approved":
        raise RuntimeError(f"refund {refund_id}: only an approved refund can execute")
    await client.call_function(
        execute_label,
        {
            "refund_id": refund_id,
            "tenant_id": get_value(current["tenant_id"]),
            "actor": actor,
        },
    )


async def expect_refused(description, attempted):
    """Awaits an action that the state machine must refuse, and reports the refusal.
    `attempted` is a coroutine for that action."""
    try:
        await attempted
    except Exception as error:
        print(f"Refused ({description}): {error}")
        return
    raise RuntimeError(f"Expected the action to be refused: {description}")


async def attempt(errors, action, *args):
    """Run one cleanup step. A failure is recorded so the remaining steps still run."""
    try:
        await action(*args)
    except Exception as error:
        errors.append(error)


async def main():
    print("=== Multi-tenant AI SaaS Blueprint (Python) ===\n")

    client = Client.new(BASE_URL, API_KEY)

    gate_label = f"bp_gate_ts_{RUN_ID}"
    execute_label = f"bp_refund_ts_{RUN_ID}"
    collections = [ticket_collection(tenant) for tenant in TENANTS] + [REFUNDS, AUDIT]
    labels = [gate_label, execute_label]
    primary_error = None
    cleanup_errors = []

    try:
        print("--- 1. Tenant-scoped collections with embedded tickets ---")
        for tenant in TENANTS:
            await client.create_collection(ticket_collection(tenant), ticket_schema())
            for ticket in TICKETS[tenant]:
                embedding = await client.embed(
                    f"{ticket['title']}. {ticket['body']}", EMBED_MODEL
                )
                await client.insert(
                    ticket_collection(tenant),
                    {
                        "tenant_id": tenant,
                        "title": ticket["title"],
                        "body": ticket["body"],
                        "embedding": field_vector(embedding),
                    },
                )
            print(f"{tenant}: {len(TICKETS[tenant])} tickets embedded.")
        await client.create_collection(REFUNDS, refund_schema())
        await client.create_collection(AUDIT, audit_schema())
        print("")

        print("--- 2. Stored gate rate-limits searches per tenant and user ---")
        await client.save_user_function(search_gate_function(gate_label))
        await client.save_user_function(refund_execute_function(execute_label))
        allowed = 0
        limited = 0
        for params in [{"tenant_id": "acme", "user_id": "agent-7"}] * (RATE_LIMIT + 1):
            try:
                await client.call_function(gate_label, params)
                allowed += 1
            except Exception as error:
                if status_of(error) != 429:
                    raise
                limited += 1
        print(f"Calls allowed: {allowed}, rate limited: {limited}")
        if allowed != RATE_LIMIT or limited != 1:
            raise RuntimeError(f"Expected {RATE_LIMIT} allowed and 1 limited call")

        # A different user has a fresh budget; this is the search the blueprint keeps.
        await client.call_function(
            gate_label, {"tenant_id": "acme", "user_id": "agent-8"}
        )
        query_text = "export fails"
        query_vector = await client.embed(query_text, EMBED_MODEL)
        hits = await client.hybrid_search(
            ticket_collection("acme"), query_text, query_vector, 3
        )
        if any(get_value(hit["tenant_id"]) != "acme" for hit in hits):
            raise RuntimeError("Search returned another tenant's tickets")
        print(f'Hybrid search "{query_text}" in acme: {len(hits)} hits')
        for hit in hits:
            print(f"  - {get_value(hit['title'])}")
        print("")

        print("--- 3. Refund approval state machine ---")
        refund = await client.insert(
            REFUNDS,
            {
                "tenant_id": "acme",
                "amount": 120,
                "reason": "duplicate charge",
                "status": "requested",
                "requested_by": "agent-8",
            },
        )
        refund_id = str(get_value(refund["id"]))

        await expect_refused(
            "execute before approval",
            execute_refund(client, execute_label, refund_id, "agent-8"),
        )
        await expect_refused(
            "self-approval",
            transition_refund(client, refund_id, "approved", "agent-8"),
        )
        await transition_refund(client, refund_id, "approved", "lead-3")
        print("Approved by lead-3 (not the requester).")

        print("\n--- 4. Idempotent execution ---")
        await execute_refund(client, execute_label, refund_id, "lead-3")
        print("Refund executed.")
        try:
            await client.call_function(
                execute_label,
                {"refund_id": refund_id, "tenant_id": "acme", "actor": "lead-3"},
            )
            raise RuntimeError("A repeated execution was not refused")
        except Exception as error:
            if status_of(error) != 409:
                raise
            print("Repeated execution refused by the stored guard (409).")

        second = await client.insert(
            REFUNDS,
            {
                "tenant_id": "globex",
                "amount": 40,
                "reason": "wrong plan",
                "status": "requested",
                "requested_by": "agent-9",
            },
        )
        second_id = str(get_value(second["id"]))
        await transition_refund(client, second_id, "rejected", "lead-3")
        await expect_refused(
            "approve after rejection",
            transition_refund(client, second_id, "approved", "lead-4"),
        )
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
