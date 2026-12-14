/**
 * Multi-tenant AI SaaS blueprint (TypeScript)
 *
 * Business problem: a support product serves several tenants from one
 * platform. Each tenant's tickets must stay isolated, searches must be
 * rate-limited per tenant and user, every action must leave an audit trail,
 * and a refund must not move money until a second person has approved it.
 *
 * It replaces: Postgres (tenant data), Pinecone (vector search), Redis (the
 * rate-limit counters), BullMQ (the refund job queue) and Sentry (the audit
 * trail).
 *
 * What it does, end to end:
 *   1. Creates one collection per tenant, so each tenant's tickets are isolated
 *      by collection, and seeds it with embedded ticket text.
 *   2. Saves a stored API function that rate-limits searches per tenant and
 *      user with a KV-backed counter and writes the audit row. Searches call it
 *      first.
 *   3. Runs a hybrid full-text and vector search inside one tenant's collection.
 *   4. Drives refunds through an approval state machine:
 *      requested -> approved -> refunded, or requested -> rejected.
 *   5. Executes an approved refund through a stored function guarded by an
 *      idempotency claim, so a repeated call cannot refund twice.
 *   6. Removes everything it created.
 *
 * About the approval gate: the TypeScript SDK has no server-side approval API,
 * so the approval workflow is an application-level state machine in this file.
 * This file checks each transition: a requester cannot approve their own refund,
 * and only an approved refund can be executed. Those checks are a read followed
 * by a write, so they assume one operator at a time. A deployment with several
 * approvers racing on the same refund needs a conditional update on the server.
 * The money-moving step is the only server-side effect, and its idempotency
 * claim is what stops a double refund.
 *
 * Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
 * environment or in a .env file in examples/typescript):
 *   cd examples/typescript && npx tsx client_blueprint_multi_tenant_ai_saas.ts
 */

import {
  EkoDBClient,
  Field,
  FieldTypeSchemaBuilder,
  SchemaBuilder,
  Stage,
  getValue,
  type UserFunction,
} from "@ekodb/ekodb-client";
import * as dotenv from "dotenv";

dotenv.config();

const BASE_URL = process.env.API_BASE_URL || "http://localhost:8080";
const API_KEY =
  process.env.API_BASE_KEY || "a-test-api-key-from-ekodb-0123456789";

const TENANTS = ["acme", "globex"];
const REFUNDS = "blueprint_saas_refunds_ts";
const AUDIT = "blueprint_saas_audit_ts";
const EMBED_MODEL = "text-embedding-3-small";
const RATE_LIMIT = 5;
const RATE_WINDOW_SECS = 60;
const RUN_ID = `${process.pid}_${Date.now()}`;

type RefundStatus = "requested" | "approved" | "rejected" | "refunded";

/** Allowed refund transitions. Anything else is refused before any write. */
const TRANSITIONS: Record<RefundStatus, RefundStatus[]> = {
  requested: ["approved", "rejected"],
  approved: ["refunded"],
  rejected: [],
  refunded: [],
};

const TICKETS: Record<string, { title: string; body: string }[]> = {
  acme: [
    {
      title: "Invoice export fails",
      body: "CSV export of invoices times out for accounts with many invoices",
    },
    {
      title: "Password reset email",
      body: "Reset emails arrive without the sign-in link",
    },
  ],
  globex: [
    {
      title: "Export timeout",
      body: "Large report exports time out before the download starts",
    },
    {
      title: "Billing address change",
      body: "Changing the billing address does not update future invoices",
    },
  ],
};

function ticketCollection(tenant: string): string {
  return `blueprint_saas_tickets_${tenant}_ts`;
}

function ticketSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("tenant_id", new FieldTypeSchemaBuilder("String").required())
    .addField("title", new FieldTypeSchemaBuilder("String").required())
    .addField("body", new FieldTypeSchemaBuilder("String").required())
    .addField("embedding", new FieldTypeSchemaBuilder("Vector").required());
}

function refundSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("tenant_id", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "amount",
      new FieldTypeSchemaBuilder("Float").required().range(0, 1000000),
    )
    .addField("reason", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "status",
      new FieldTypeSchemaBuilder("String")
        .required()
        .enums(["requested", "approved", "rejected", "refunded"]),
    )
    .addField("requested_by", new FieldTypeSchemaBuilder("String").required())
    .addField("decided_by", new FieldTypeSchemaBuilder("String"));
}

function auditSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("tenant_id", new FieldTypeSchemaBuilder("String").required())
    .addField("actor", new FieldTypeSchemaBuilder("String").required())
    .addField("action", new FieldTypeSchemaBuilder("String").required())
    .addField("target", new FieldTypeSchemaBuilder("String").required());
}

/**
 * Stored API function: per-tenant, per-user search gate. The KV-backed rate
 * limit counts calls in a fixed window. Over the limit it returns 429 without
 * writing anything; under it, it writes the audit row and returns 200.
 */
function searchGateFunction(label: string): UserFunction {
  return {
    label,
    name: "Tenant search gate",
    parameters: { tenant_id: { required: true }, user_id: { required: true } },
    functions: [
      Stage.rateLimit(
        `blueprint:saas:${RUN_ID}:search:{{tenant_id}}:{{user_id}}`,
        RATE_LIMIT,
        RATE_WINDOW_SECS,
        "rl",
        "skip",
      ),
      Stage.if(
        { type: "FieldEquals", value: { field: "rl.allowed", value: false } },
        [Stage.returnResponse({ status: "rate_limited" }, 429)],
        [
          Stage.insert(AUDIT, {
            tenant_id: "{{tenant_id}}",
            actor: "{{user_id}}",
            action: "search",
            target: "tickets",
          }),
          Stage.returnResponse({ status: "allowed" }, 200),
        ],
      ),
    ],
  };
}

/**
 * Stored API function that moves money. The idempotency claim is keyed on the
 * refund id, so only the first call executes; a repeat returns 409.
 */
function refundExecuteFunction(label: string): UserFunction {
  return {
    label,
    name: "Execute an approved refund once",
    parameters: {
      refund_id: { required: true },
      tenant_id: { required: true },
      actor: { required: true },
    },
    functions: [
      Stage.idempotencyClaim(
        `blueprint:saas:${RUN_ID}:refund:{{refund_id}}`,
        86400,
        "claim",
      ),
      Stage.if(
        {
          type: "FieldEquals",
          value: { field: "claim.claimed", value: false },
        },
        [Stage.returnResponse({ status: "already_executed" }, 409)],
        [
          Stage.updateById(REFUNDS, "{{refund_id}}", {
            status: "refunded",
            decided_by: "{{actor}}",
          }),
          Stage.insert(AUDIT, {
            tenant_id: "{{tenant_id}}",
            actor: "{{actor}}",
            action: "refund_executed",
            target: "{{refund_id}}",
          }),
          Stage.returnResponse({ status: "refunded" }, 200),
        ],
      ),
    ],
  };
}

/** True when a thrown SDK error carries the given HTTP status. */
function isStatus(error: unknown, code: number): boolean {
  if (
    typeof error === "object" &&
    error !== null &&
    "status" in error &&
    (error as { status?: unknown }).status === code
  ) {
    return true;
  }
  const message = error instanceof Error ? error.message : String(error);
  return message.includes(`status ${code}`);
}

/**
 * Moves a refund to `next` after checking the state machine and the approval
 * rule, then records who decided and writes the audit row.
 */
async function transitionRefund(
  client: EkoDBClient,
  refundId: string,
  next: RefundStatus,
  actor: string,
): Promise<void> {
  const current = await client.findById(REFUNDS, refundId);
  const from = getValue(current.status) as RefundStatus;
  if (!TRANSITIONS[from].includes(next)) {
    throw new Error(`refund ${refundId}: cannot move from ${from} to ${next}`);
  }
  if (next === "approved" && actor === getValue(current.requested_by)) {
    throw new Error(`refund ${refundId}: the requester cannot approve it`);
  }
  await client.update(REFUNDS, refundId, { status: next, decided_by: actor });
  await client.insert(AUDIT, {
    tenant_id: getValue(current.tenant_id),
    actor,
    action: `refund_${next}`,
    target: refundId,
  });
}

/** Executes a refund only from the approved state, then through the stored function. */
async function executeRefund(
  client: EkoDBClient,
  executeLabel: string,
  refundId: string,
  actor: string,
): Promise<void> {
  const current = await client.findById(REFUNDS, refundId);
  if (getValue(current.status) !== "approved") {
    throw new Error(`refund ${refundId}: only an approved refund can execute`);
  }
  await client.callFunction(executeLabel, {
    refund_id: refundId,
    tenant_id: getValue(current.tenant_id),
    actor,
  });
}

async function main() {
  console.log("=== Multi-tenant AI SaaS Blueprint (TypeScript) ===\n");

  const client = new EkoDBClient({
    baseURL: BASE_URL,
    apiKey: API_KEY,
    shouldRetry: false,
  });
  await client.init();

  const gateLabel = `bp_gate_ts_${RUN_ID}`;
  const executeLabel = `bp_refund_ts_${RUN_ID}`;
  const collections = [...TENANTS.map(ticketCollection), REFUNDS, AUDIT];
  const labels = [gateLabel, executeLabel];
  let primaryError: unknown;

  try {
    console.log("--- 1. Tenant-scoped collections with embedded tickets ---");
    for (const tenant of TENANTS) {
      await client.createCollection(ticketCollection(tenant), ticketSchema());
      for (const ticket of TICKETS[tenant]) {
        const embedding = await client.embed(
          `${ticket.title}. ${ticket.body}`,
          EMBED_MODEL,
        );
        await client.insert(ticketCollection(tenant), {
          tenant_id: tenant,
          title: ticket.title,
          body: ticket.body,
          embedding: Field.vector(embedding),
        });
      }
      console.log(`${tenant}: ${TICKETS[tenant].length} tickets embedded.`);
    }
    await client.createCollection(REFUNDS, refundSchema());
    await client.createCollection(AUDIT, auditSchema());
    console.log("");

    console.log(
      "--- 2. Stored gate rate-limits searches per tenant and user ---",
    );
    await client.saveUserFunction(searchGateFunction(gateLabel));
    await client.saveUserFunction(refundExecuteFunction(executeLabel));
    let allowed = 0;
    let limited = 0;
    for (let i = 0; i < RATE_LIMIT + 1; i += 1) {
      try {
        await client.callFunction(gateLabel, {
          tenant_id: "acme",
          user_id: "agent-7",
        });
        allowed += 1;
      } catch (error) {
        if (!isStatus(error, 429)) throw error;
        limited += 1;
      }
    }
    console.log(`Calls allowed: ${allowed}, rate limited: ${limited}`);
    if (allowed !== RATE_LIMIT || limited !== 1) {
      throw new Error(`Expected ${RATE_LIMIT} allowed and 1 limited call`);
    }

    // A different user has a fresh budget; this is the search the blueprint keeps.
    await client.callFunction(gateLabel, {
      tenant_id: "acme",
      user_id: "agent-8",
    });
    const queryText = "export fails";
    const queryVector = await client.embed(queryText, EMBED_MODEL);
    const hits = await client.hybridSearch(
      ticketCollection("acme"),
      queryText,
      queryVector,
      3,
    );
    if (hits.some((hit) => getValue(hit.tenant_id) !== "acme")) {
      throw new Error("Search returned another tenant's tickets");
    }
    console.log(`Hybrid search "${queryText}" in acme: ${hits.length} hits`);
    for (const hit of hits) console.log(`  - ${getValue(hit.title)}`);
    console.log("");

    console.log("--- 3. Refund approval state machine ---");
    const refund = await client.insert(REFUNDS, {
      tenant_id: "acme",
      amount: 120,
      reason: "duplicate charge",
      status: "requested",
      requested_by: "agent-8",
    });
    const refundId = String(getValue(refund.id));

    await expectRefused("execute before approval", () =>
      executeRefund(client, executeLabel, refundId, "agent-8"),
    );
    await expectRefused("self-approval", () =>
      transitionRefund(client, refundId, "approved", "agent-8"),
    );
    await transitionRefund(client, refundId, "approved", "lead-3");
    console.log("Approved by lead-3 (not the requester).");

    console.log("\n--- 4. Idempotent execution ---");
    await executeRefund(client, executeLabel, refundId, "lead-3");
    console.log("Refund executed.");
    try {
      await client.callFunction(executeLabel, {
        refund_id: refundId,
        tenant_id: "acme",
        actor: "lead-3",
      });
      throw new Error("A repeated execution was not refused");
    } catch (error) {
      if (!isStatus(error, 409)) throw error;
      console.log("Repeated execution refused by the stored guard (409).");
    }

    const second = await client.insert(REFUNDS, {
      tenant_id: "globex",
      amount: 40,
      reason: "wrong plan",
      status: "requested",
      requested_by: "agent-9",
    });
    const secondId = String(getValue(second.id));
    await transitionRefund(client, secondId, "rejected", "lead-3");
    await expectRefused("approve after rejection", () =>
      transitionRefund(client, secondId, "approved", "lead-4"),
    );
  } catch (error) {
    primaryError = error;
  } finally {
    const cleanupErrors: unknown[] = [];
    for (const label of labels) {
      try {
        await client.deleteUserFunction(label);
      } catch (error) {
        cleanupErrors.push(error);
      }
    }
    for (const name of collections) {
      try {
        await client.deleteCollection(name);
      } catch (error) {
        cleanupErrors.push(error);
      }
    }
    // A failed cleanup fails the run: leftover collections would skew the next run.
    if (primaryError) throw primaryError;
    if (cleanupErrors.length > 0) throw cleanupErrors[0];
  }

  console.log("\nBlueprint complete.");
}

/** Runs an action that the state machine must refuse, and reports the refusal. */
async function expectRefused(
  description: string,
  action: () => Promise<void>,
): Promise<void> {
  try {
    await action();
  } catch (error) {
    console.log(`Refused (${description}): ${(error as Error).message}`);
    return;
  }
  throw new Error(`Expected the action to be refused: ${description}`);
}

main().catch((error) => {
  console.error("Blueprint failed:", error);
  process.exit(1);
});
