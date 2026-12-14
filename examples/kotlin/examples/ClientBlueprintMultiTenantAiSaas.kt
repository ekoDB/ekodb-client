/**
 * Multi-tenant AI SaaS blueprint (Kotlin)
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
 * About the approval gate: the Kotlin SDK has no server-side approval API,
 * so the approval workflow is an application-level state machine in this file.
 * This file checks each transition: a requester cannot approve their own refund,
 * and only an approved refund can be executed. Those checks are a read followed
 * by a write, so they assume one operator at a time. A deployment with several
 * approvers racing on the same refund needs a conditional update on the server.
 * The money-moving step is the only server-side effect, and its idempotency
 * claim is what stops a double refund.
 *
 * Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
 * environment or in a .env file in examples/kotlin):
 *   cd examples/kotlin && ./gradlew run -PmainClass=io.ekodb.client.examples.ClientBlueprintMultiTenantAiSaasKt
 */

package io.ekodb.client.examples

import io.ekodb.client.EkoDBClient
import io.ekodb.client.EkoDBHttpException
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.functions.FunctionCondition
import io.ekodb.client.functions.FunctionStageConfig
import io.ekodb.client.functions.ParameterDefinition
import io.ekodb.client.functions.UserFunction
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Record
import io.github.cdimascio.dotenv.dotenv
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private val TENANTS = listOf("acme", "globex")
private const val REFUNDS = "blueprint_saas_refunds_kt"
private const val AUDIT = "blueprint_saas_audit_kt"
private const val EMBED_MODEL = "text-embedding-3-small"
private const val RATE_LIMIT = 5
private const val RATE_WINDOW_SECS = 60L
private val RUN_ID = "${ProcessHandle.current().pid()}_${System.currentTimeMillis()}"

/** Allowed refund transitions. Anything else is refused before any write. */
private val TRANSITIONS: Map<String, List<String>> = mapOf(
    "requested" to listOf("approved", "rejected"),
    "approved" to listOf("refunded"),
    "rejected" to emptyList(),
    "refunded" to emptyList(),
)

private data class Ticket(val title: String, val body: String)

private val TICKETS: Map<String, List<Ticket>> = mapOf(
    "acme" to listOf(
        Ticket("Invoice export fails", "CSV export of invoices times out for accounts with many invoices"),
        Ticket("Password reset email", "Reset emails arrive without the sign-in link"),
    ),
    "globex" to listOf(
        Ticket("Export timeout", "Large report exports time out before the download starts"),
        Ticket("Billing address change", "Changing the billing address does not update future invoices"),
    ),
)

private fun ticketCollection(tenant: String): String = "blueprint_saas_tickets_${tenant}_kt"

private fun ticketSchema(): SchemaBuilder = SchemaBuilder()
    .addField("tenant_id", FieldTypeSchemaBuilder("String").required())
    .addField("title", FieldTypeSchemaBuilder("String").required())
    .addField("body", FieldTypeSchemaBuilder("String").required())
    .addField("embedding", FieldTypeSchemaBuilder("Vector").required())

private fun refundSchema(): SchemaBuilder = SchemaBuilder()
    .addField("tenant_id", FieldTypeSchemaBuilder("String").required())
    .addField("amount", FieldTypeSchemaBuilder("Float").required().range(0, 1000000))
    .addField("reason", FieldTypeSchemaBuilder("String").required())
    .addField(
        "status",
        FieldTypeSchemaBuilder("String").required().enumStrings("requested", "approved", "rejected", "refunded"),
    )
    .addField("requested_by", FieldTypeSchemaBuilder("String").required())
    .addField("decided_by", FieldTypeSchemaBuilder("String"))

private fun auditSchema(): SchemaBuilder = SchemaBuilder()
    .addField("tenant_id", FieldTypeSchemaBuilder("String").required())
    .addField("actor", FieldTypeSchemaBuilder("String").required())
    .addField("action", FieldTypeSchemaBuilder("String").required())
    .addField("target", FieldTypeSchemaBuilder("String").required())

/**
 * Stored API function: per-tenant, per-user search gate. The KV-backed rate
 * limit counts calls in a fixed window. Over the limit it returns 429 without
 * writing anything; under it, it writes the audit row and returns 200.
 */
private fun searchGateFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Tenant search gate",
    parameters = mapOf(
        "tenant_id" to ParameterDefinition(required = true),
        "user_id" to ParameterDefinition(required = true),
    ),
    functions = listOf(
        FunctionStageConfig.RateLimit(
            key = "blueprint:saas:$RUN_ID:search:{{tenant_id}}:{{user_id}}",
            limit = RATE_LIMIT.toLong(),
            window_secs = RATE_WINDOW_SECS,
            on_exceed = "skip",
            output_field = "rl",
        ),
        FunctionStageConfig.If(
            condition = FunctionCondition.FieldEquals("rl.allowed", JsonPrimitive(false)),
            then_functions = listOf(
                FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("rate_limited")), status_code = 429),
            ),
            else_functions = listOf(
                FunctionStageConfig.Insert(
                    collection = AUDIT,
                    record = buildJsonObject {
                        put("tenant_id", "{{tenant_id}}")
                        put("actor", "{{user_id}}")
                        put("action", "search")
                        put("target", "tickets")
                    },
                ),
                FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("allowed")), status_code = 200),
            ),
        ),
    ),
)

/**
 * Stored API function that moves money. The idempotency claim is keyed on the
 * refund id, so only the first call executes; a repeat returns 409.
 */
private fun refundExecuteFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Execute an approved refund once",
    parameters = mapOf(
        "refund_id" to ParameterDefinition(required = true),
        "tenant_id" to ParameterDefinition(required = true),
        "actor" to ParameterDefinition(required = true),
    ),
    functions = listOf(
        FunctionStageConfig.IdempotencyClaim(
            key = "blueprint:saas:$RUN_ID:refund:{{refund_id}}",
            ttl_secs = 86400L,
            output_field = "claim",
        ),
        FunctionStageConfig.If(
            condition = FunctionCondition.FieldEquals("claim.claimed", JsonPrimitive(false)),
            then_functions = listOf(
                FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("already_executed")), status_code = 409),
            ),
            else_functions = listOf(
                FunctionStageConfig.UpdateById(
                    collection = REFUNDS,
                    record_id = "{{refund_id}}",
                    updates = buildJsonObject {
                        put("status", "refunded")
                        put("decided_by", "{{actor}}")
                    },
                ),
                FunctionStageConfig.Insert(
                    collection = AUDIT,
                    record = buildJsonObject {
                        put("tenant_id", "{{tenant_id}}")
                        put("actor", "{{actor}}")
                        put("action", "refund_executed")
                        put("target", "{{refund_id}}")
                    },
                ),
                FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("refunded")), status_code = 200),
            ),
        ),
    ),
)

private fun Record.unwrapped(field: String): FieldType? =
    this[field]?.let { o -> (o as? FieldType.ObjectValue)?.value?.takeIf { it.containsKey("type") }?.get("value") ?: o }

private fun Record.text(field: String): String? = (unwrapped(field) as? FieldType.StringValue)?.value

private fun Record.id(): String = requireNotNull(text("id")) { "record has no id" }

private fun JsonObject.text(key: String): String? =
    this[key]?.let { ((it as? JsonObject)?.takeIf { o -> o.containsKey("type") }?.get("value") ?: it) as? JsonPrimitive }?.content

private fun gateParams(userId: String): Map<String, JsonElement> = mapOf(
    "tenant_id" to JsonPrimitive("acme"),
    "user_id" to JsonPrimitive(userId),
)

private fun executeParams(refundId: String, tenantId: String, actor: String): Map<String, JsonElement> = mapOf(
    "refund_id" to JsonPrimitive(refundId),
    "tenant_id" to JsonPrimitive(tenantId),
    "actor" to JsonPrimitive(actor),
)

private fun refundRecord(tenant: String, amount: Double, reason: String, requestedBy: String): Record =
    Record.new()
        .insert("tenant_id", tenant)
        .insert("amount", amount)
        .insert("reason", reason)
        .insert("status", "requested")
        .insert("requested_by", requestedBy)

/**
 * Moves a refund to [next] after checking the state machine and the approval
 * rule, then records who decided and writes the audit row.
 */
private suspend fun transitionRefund(client: EkoDBClient, refundId: String, next: String, actor: String) {
    val current = client.findById(REFUNDS, refundId)
    val from = requireNotNull(current.text("status")) { "refund $refundId has no status" }
    check(next in TRANSITIONS[from].orEmpty()) { "refund $refundId: cannot move from $from to $next" }
    check(!(next == "approved" && actor == current.text("requested_by"))) {
        "refund $refundId: the requester cannot approve it"
    }
    client.update(REFUNDS, refundId, Record.new().insert("status", next).insert("decided_by", actor))
    client.insert(
        AUDIT,
        Record.new()
            .insert("tenant_id", requireNotNull(current.text("tenant_id")))
            .insert("actor", actor)
            .insert("action", "refund_$next")
            .insert("target", refundId),
    )
}

/** Executes a refund only from the approved state, then through the stored function. */
private suspend fun executeRefund(client: EkoDBClient, executeLabel: String, refundId: String, actor: String) {
    val current = client.findById(REFUNDS, refundId)
    check(current.text("status") == "approved") { "refund $refundId: only an approved refund can execute" }
    client.callFunction(
        executeLabel,
        executeParams(refundId, requireNotNull(current.text("tenant_id")), actor),
    )
}

/** Runs an action that the state machine must refuse, and reports the refusal. */
private suspend fun expectRefused(description: String, action: suspend () -> Unit) {
    try {
        action()
    } catch (e: Exception) {
        println("Refused ($description): ${e.message}")
        return
    }
    error("Expected the action to be refused: $description")
}

/** Runs [action] and records a failure instead of throwing, so every cleanup step still runs. */
private suspend fun attempt(cleanupErrors: MutableList<Exception>, action: suspend () -> Unit) {
    try {
        action()
    } catch (failure: Exception) {
        cleanupErrors += failure
    }
}

private suspend fun runSaasBlueprint(client: EkoDBClient) {
    val gateLabel = "bp_gate_kt_$RUN_ID"
    val executeLabel = "bp_refund_kt_$RUN_ID"
    val collections = TENANTS.map { ticketCollection(it) } + listOf(REFUNDS, AUDIT)
    val labels = listOf(gateLabel, executeLabel)

    val primaryError = runCatching {
        println("--- 1. Tenant-scoped collections with embedded tickets ---")
        for (tenant in TENANTS) {
            client.createCollection(ticketCollection(tenant), ticketSchema().build())
            for (ticket in TICKETS.getValue(tenant)) {
                val embedding = client.embed("${ticket.title}. ${ticket.body}", EMBED_MODEL)
                client.insert(
                    ticketCollection(tenant),
                    Record.new()
                        .insert("tenant_id", tenant)
                        .insert("title", ticket.title)
                        .insert("body", ticket.body)
                        .insert("embedding", FieldType.vector(embedding)),
                )
            }
            println("$tenant: ${TICKETS.getValue(tenant).size} tickets embedded.")
        }
        client.createCollection(REFUNDS, refundSchema().build())
        client.createCollection(AUDIT, auditSchema().build())
        println()

        println("--- 2. Stored gate rate-limits searches per tenant and user ---")
        client.saveFunction(searchGateFunction(gateLabel))
        client.saveFunction(refundExecuteFunction(executeLabel))
        var allowed = 0
        var limited = 0
        repeat(RATE_LIMIT + 1) {
            try {
                client.callFunction(gateLabel, gateParams("agent-7"))
                allowed += 1
            } catch (e: EkoDBHttpException) {
                if (e.statusCode != 429) throw e
                limited += 1
            }
        }
        println("Calls allowed: $allowed, rate limited: $limited")
        check(allowed == RATE_LIMIT && limited == 1) {
            "Expected $RATE_LIMIT allowed and 1 limited call"
        }

        // A different user has a fresh budget; this is the search the blueprint keeps.
        client.callFunction(gateLabel, gateParams("agent-8"))
        val queryText = "export fails"
        val queryVector = client.embed(queryText, EMBED_MODEL)
        val hits = client.hybridSearch(ticketCollection("acme"), queryText, queryVector, 3)
        check(hits.none { it.text("tenant_id") != "acme" }) { "Search returned another tenant's tickets" }
        println("Hybrid search \"$queryText\" in acme: ${hits.size} hits")
        for (hit in hits) println("  - ${hit.text("title")}")
        println()

        println("--- 3. Refund approval state machine ---")
        val refund = client.insert(REFUNDS, refundRecord("acme", 120.0, "duplicate charge", "agent-8"))
        val refundId = refund.id()

        expectRefused("execute before approval") { executeRefund(client, executeLabel, refundId, "agent-8") }
        expectRefused("self-approval") { transitionRefund(client, refundId, "approved", "agent-8") }
        transitionRefund(client, refundId, "approved", "lead-3")
        println("Approved by lead-3 (not the requester).")

        println("\n--- 4. Idempotent execution ---")
        executeRefund(client, executeLabel, refundId, "lead-3")
        println("Refund executed.")
        try {
            client.callFunction(executeLabel, executeParams(refundId, "acme", "lead-3"))
            error("A repeated execution was not refused")
        } catch (e: EkoDBHttpException) {
            if (e.statusCode != 409) throw e
            println("Repeated execution refused by the stored guard (409).")
        }

        val second = client.insert(REFUNDS, refundRecord("globex", 40.0, "wrong plan", "agent-9"))
        val secondId = second.id()
        transitionRefund(client, secondId, "rejected", "lead-3")
        expectRefused("approve after rejection") { transitionRefund(client, secondId, "approved", "lead-4") }
    }.exceptionOrNull()

    val cleanupErrors = mutableListOf<Exception>()
    for (label in labels) {
        attempt(cleanupErrors) { client.deleteUserFunction(label) }
    }
    for (name in collections) {
        attempt(cleanupErrors) { client.deleteCollection(name) }
    }
    // A failed cleanup fails the run: leftover collections would skew the next run.
    primaryError?.let { throw it }
    cleanupErrors.firstOrNull()?.let { throw it }
}

fun main() = runBlocking {
    println("=== Multi-tenant AI SaaS Blueprint (Kotlin) ===\n")

    val dotenv = dotenv { ignoreIfMissing = true }
    val client = EkoDBClient.builder()
        .baseUrl(dotenv["API_BASE_URL"] ?: "http://localhost:8080")
        .apiKey(dotenv["API_BASE_KEY"] ?: "a-test-api-key-from-ekodb-0123456789")
        .maxRetries(1) // surface the 429 immediately in the rate-limit demo
        .build()
    try {
        runSaasBlueprint(client)
    } finally {
        client.close()
    }

    println("\nBlueprint complete.")
}
