/**
 * Business command center blueprint (Kotlin)
 *
 * Business problem: an operations lead needs executive KPIs (budget burn,
 * delivery rate and team capacity, by region) and a short written brief,
 * served from a cache, without stitching together a relational database, a
 * cache, an API server, an LLM orchestration layer and a cron runner.
 *
 * It replaces: Postgres (records and schemas), Redis (the KPI cache), Express
 * (the KPI endpoint), LangChain (the brief) and Cron (the periodic refresh).
 *
 * What it does, end to end:
 *   1. Creates two collections with strict schemas and seeds them.
 *   2. Saves two stored functions that compute the KPIs with group stages.
 *   3. Caches the KPI snapshot in the key-value store with a TTL.
 *   4. Asks the native AI chat for a short executive brief from the snapshot.
 *   5. Removes everything it created.
 *
 * The stored functions do the aggregation on the server. The ratios (burn
 * percentage, delivery percentage, capacity percentage) are derived from those
 * sums in this client, because the group stage returns sums and counts.
 *
 * Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
 * environment or in a .env file in examples/kotlin):
 *   cd examples/kotlin && ./gradlew run -PmainClass=io.ekodb.client.examples.ClientBlueprintBusinessCommandCenterKt
 */

package io.ekodb.client.examples

import io.ekodb.client.EkoDBClient
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.functions.FunctionStageConfig
import io.ekodb.client.functions.GroupFunctionConfig
import io.ekodb.client.functions.GroupFunctionOp
import io.ekodb.client.functions.UserFunction
import io.ekodb.client.types.Record
import io.github.cdimascio.dotenv.dotenv
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlin.math.floor

private const val PROJECTS = "blueprint_cc_projects_kt"
private const val TEAM = "blueprint_cc_team_kt"
private const val CACHE_KEY = "blueprint_cc_kpi_snapshot_kt"
private const val CACHE_TTL_SECS = 300
private val REGIONS = listOf("emea", "amer", "apac")
private val RUN_ID = "${ProcessHandle.current().pid()}_${System.currentTimeMillis()}"

private data class ProjectSeed(
    val name: String,
    val region: String,
    val status: String,
    val budget: Double,
    val spent: Double,
    val deliveredTasks: Int,
    val plannedTasks: Int,
)

private data class TeamSeed(
    val name: String,
    val region: String,
    val capacityHours: Int,
    val allocatedHours: Int,
)

@Serializable
private data class RegionKpi(
    val region: String,
    val projects: Int,
    val budget_burn_pct: Double,
    val delivery_pct: Double,
    val capacity_pct: Double,
)

@Serializable
private data class Snapshot(val regions: List<RegionKpi>)

private val PROJECT_SEED = listOf(
    ProjectSeed("Ledger migration", "emea", "on_track", 420000.0, 260000.0, 34, 40),
    ProjectSeed("Checkout rebuild", "emea", "at_risk", 180000.0, 171000.0, 12, 30),
    ProjectSeed("Partner portal", "amer", "on_track", 300000.0, 120000.0, 22, 25),
    ProjectSeed("Data platform", "apac", "done", 250000.0, 248000.0, 50, 50),
)

private val TEAM_SEED = listOf(
    TeamSeed("Platform A", "emea", 320, 300),
    TeamSeed("Platform B", "amer", 280, 150),
    TeamSeed("Platform C", "apac", 200, 190),
)

private fun projectSchema(): SchemaBuilder = SchemaBuilder()
    .addField("name", FieldTypeSchemaBuilder("String").required())
    .addField("region", FieldTypeSchemaBuilder("String").required().enumStrings(*REGIONS.toTypedArray()))
    .addField("status", FieldTypeSchemaBuilder("String").required().enumStrings("on_track", "at_risk", "done"))
    .addField("budget", FieldTypeSchemaBuilder("Float").required().range(0, 100000000))
    .addField("spent", FieldTypeSchemaBuilder("Float").required().range(0, 100000000))
    .addField("delivered_tasks", FieldTypeSchemaBuilder("Integer").required().range(0, 1000000))
    .addField("planned_tasks", FieldTypeSchemaBuilder("Integer").required().range(0, 1000000))

private fun teamSchema(): SchemaBuilder = SchemaBuilder()
    .addField("name", FieldTypeSchemaBuilder("String").required())
    .addField("region", FieldTypeSchemaBuilder("String").required().enumStrings(*REGIONS.toTypedArray()))
    .addField("capacity_hours", FieldTypeSchemaBuilder("Integer").required().range(0, 400))
    .addField("allocated_hours", FieldTypeSchemaBuilder("Integer").required().range(0, 400))

/**
 * Stored function: budget, spend and delivery totals for each region. The
 * group stage sums the project fields on the server.
 */
private fun budgetByRegionFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Budget and delivery totals by region",
    parameters = emptyMap(),
    functions = listOf(
        FunctionStageConfig.FindAll(collection = PROJECTS),
        FunctionStageConfig.Group(
            by_fields = listOf("region"),
            functions = listOf(
                GroupFunctionConfig(output_field = "projects", operation = GroupFunctionOp.Count),
                GroupFunctionConfig(output_field = "total_budget", operation = GroupFunctionOp.Sum, input_field = "budget"),
                GroupFunctionConfig(output_field = "total_spent", operation = GroupFunctionOp.Sum, input_field = "spent"),
                GroupFunctionConfig(output_field = "delivered_tasks", operation = GroupFunctionOp.Sum, input_field = "delivered_tasks"),
                GroupFunctionConfig(output_field = "planned_tasks", operation = GroupFunctionOp.Sum, input_field = "planned_tasks"),
            ),
        ),
    ),
)

/** Stored function: hours allocated against capacity for each region. */
private fun teamCapacityFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Team capacity totals by region",
    parameters = emptyMap(),
    functions = listOf(
        FunctionStageConfig.FindAll(collection = TEAM),
        FunctionStageConfig.Group(
            by_fields = listOf("region"),
            functions = listOf(
                GroupFunctionConfig(output_field = "people", operation = GroupFunctionOp.Count),
                GroupFunctionConfig(output_field = "capacity_hours", operation = GroupFunctionOp.Sum, input_field = "capacity_hours"),
                GroupFunctionConfig(output_field = "allocated_hours", operation = GroupFunctionOp.Sum, input_field = "allocated_hours"),
            ),
        ),
    ),
)

private fun JsonObject.unwrapped(key: String): JsonElement? =
    this[key]?.let { (it as? JsonObject)?.takeIf { o -> o.containsKey("type") }?.get("value") ?: it }

private fun JsonObject.text(key: String): String =
    (unwrapped(key) as? JsonPrimitive)?.content.orEmpty()

private fun JsonObject.number(key: String): Double =
    (unwrapped(key) as? JsonPrimitive)?.content?.toDoubleOrNull() ?: 0.0

private fun percent(part: Double, whole: Double): Double {
    if (!part.isFinite() || !whole.isFinite() || whole <= 0.0) return 0.0
    return floor((part / whole) * 1000 + 0.5) / 10
}

/** Runs both stored functions and derives the per-region percentages. */
private suspend fun buildSnapshot(client: EkoDBClient, budgetLabel: String, capacityLabel: String): Snapshot {
    val budgetRows = client.callFunction(budgetLabel).records
    val capacityByRegion = client.callFunction(capacityLabel).records.associateBy { it.text("region") }

    val regions = budgetRows.map { row ->
        val region = row.text("region")
        val capacity = capacityByRegion[region]
        RegionKpi(
            region = region,
            projects = row.number("projects").toInt(),
            budget_burn_pct = percent(row.number("total_spent"), row.number("total_budget")),
            delivery_pct = percent(row.number("delivered_tasks"), row.number("planned_tasks")),
            capacity_pct = percent(
                capacity?.number("allocated_hours") ?: 0.0,
                capacity?.number("capacity_hours") ?: 0.0,
            ),
        )
    }
    return Snapshot(regions.sortedBy { it.region })
}

/** Runs [action] and records a failure instead of throwing, so every cleanup step still runs. */
private suspend fun attempt(cleanupErrors: MutableList<Exception>, action: suspend () -> Unit) {
    try {
        action()
    } catch (failure: Exception) {
        cleanupErrors += failure
    }
}

private suspend fun runCommandCenter(client: EkoDBClient) {
    val budgetLabel = "bp_budget_$RUN_ID"
    val capacityLabel = "bp_cap_$RUN_ID"
    var chatId: String? = null

    val primaryError = runCatching {
        println("--- 1. Collections with strict schemas ---")
        client.createCollection(PROJECTS, projectSchema().build())
        client.createCollection(TEAM, teamSchema().build())
        for (project in PROJECT_SEED) {
            client.insert(
                PROJECTS,
                Record.new()
                    .insert("name", project.name)
                    .insert("region", project.region)
                    .insert("status", project.status)
                    .insert("budget", project.budget)
                    .insert("spent", project.spent)
                    .insert("delivered_tasks", project.deliveredTasks)
                    .insert("planned_tasks", project.plannedTasks),
            )
        }
        for (member in TEAM_SEED) {
            client.insert(
                TEAM,
                Record.new()
                    .insert("name", member.name)
                    .insert("region", member.region)
                    .insert("capacity_hours", member.capacityHours)
                    .insert("allocated_hours", member.allocatedHours),
            )
        }
        println("Seeded ${PROJECT_SEED.size} projects and ${TEAM_SEED.size} team records.\n")

        println("--- 2. Stored functions compute the KPIs ---")
        client.saveFunction(budgetByRegionFunction(budgetLabel))
        client.saveFunction(teamCapacityFunction(capacityLabel))

        val snapshot: Snapshot
        if (client.kvExists(CACHE_KEY)) {
            println("Cache hit: serving the KPI snapshot from the key-value store.\n")
            snapshot = Json.decodeFromJsonElement(Snapshot.serializer(), client.kvGet(CACHE_KEY) as JsonElement)
        } else {
            println("Cache miss: computing the KPI snapshot from the functions.")
            snapshot = buildSnapshot(client, budgetLabel, capacityLabel)
            client.kvSetWithTtl(
                CACHE_KEY,
                Json.encodeToJsonElement(Snapshot.serializer(), snapshot),
                CACHE_TTL_SECS.toString(),
            )
            println("Cached for $CACHE_TTL_SECS seconds.\n")
        }

        check(snapshot.regions.size == REGIONS.size) {
            "Expected KPIs for ${REGIONS.size} regions, got ${snapshot.regions.size}"
        }
        for (kpi in snapshot.regions) {
            println(
                "${kpi.region.uppercase()}: ${kpi.projects} projects, " +
                    "burn ${kpi.budget_burn_pct}%, delivery ${kpi.delivery_pct}%, " +
                    "capacity ${kpi.capacity_pct}%",
            )
        }

        println("\n--- 3. Native AI chat writes the executive brief ---")
        val session = client.createChatSession(
            buildJsonObject {
                putJsonArray("collections") {
                    add(
                        buildJsonObject {
                            put("collection_name", PROJECTS)
                            putJsonArray("fields") {}
                        },
                    )
                }
                put("llm_provider", "openai")
                put("llm_model", "gpt-6-luna")
                put("max_tokens", 4096)
                put("system_prompt", "You write short executive briefs. Use only the figures you are given.")
            },
        )
        val createdChatId = session["chat_id"]?.jsonPrimitive?.content ?: error("No chat_id in response")
        chatId = createdChatId
        val response = client.chatMessage(
            createdChatId,
            buildJsonObject {
                put(
                    "message",
                    "Write a three-sentence brief for an operations lead from these KPIs: " +
                        Json.encodeToString(Snapshot.serializer(), snapshot),
                )
            },
        )
        println(
            response["responses"]?.jsonArray?.joinToString("\n") { it.jsonPrimitive.content }
                ?: error("Chat returned no responses"),
        )
    }.exceptionOrNull()

    val cleanupErrors = mutableListOf<Exception>()
    chatId?.let { id -> attempt(cleanupErrors) { client.deleteChatSession(id) } }
    for (label in listOf(budgetLabel, capacityLabel)) {
        attempt(cleanupErrors) { client.deleteUserFunction(label) }
    }
    attempt(cleanupErrors) { client.kvDelete(CACHE_KEY) }
    attempt(cleanupErrors) { client.deleteCollection(PROJECTS) }
    attempt(cleanupErrors) { client.deleteCollection(TEAM) }
    // A failed cleanup fails the run: leftover collections would skew the next run.
    primaryError?.let { throw it }
    cleanupErrors.firstOrNull()?.let { throw it }
}

fun main() = runBlocking {
    println("=== Business Command Center Blueprint (Kotlin) ===\n")

    val dotenv = dotenv { ignoreIfMissing = true }
    val client = EkoDBClient.builder()
        .baseUrl(dotenv["API_BASE_URL"] ?: "http://localhost:8080")
        .apiKey(dotenv["API_BASE_KEY"] ?: "a-test-api-key-from-ekodb-0123456789")
        .build()
    try {
        runCommandCenter(client)
    } finally {
        client.close()
    }

    println("\nBlueprint complete.")
}
