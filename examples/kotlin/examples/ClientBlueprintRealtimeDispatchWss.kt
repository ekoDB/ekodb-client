/**
 * Realtime dispatch blueprint (Kotlin)
 *
 * Business problem: a dispatch desk assigns jobs to drivers across zones. The
 * board must update live as jobs change over WebSocket, zone load must be
 * counted correctly when several dispatchers assign at once, and a job that
 * runs late must be moved back to the pool without someone watching a screen.
 *
 * It replaces: Kafka (the change stream), Pusher (live board updates), Redis
 * (the zone counters) and Temporal (the scheduled reroute).
 *
 * What it does, end to end:
 *   1. Creates two collections with strict schemas: jobs and zones.
 *   2. Saves a stored API function that assigns a job and increments the zone
 *      counter atomically, and a sweep function that reroutes late jobs.
 *   3. Subscribes to the jobs collection over WebSocket so the board receives
 *      every change as it happens.
 *   4. Assigns jobs, including a concurrent burst into one zone, and checks the
 *      counter against the number of assignments.
 *   5. Creates a schedule that runs the sweep every minute. This example runs
 *      the sweep once by hand instead of waiting for the next tick, then deletes
 *      the schedule.
 *   6. Removes everything it created.
 *
 * Run it against your instance (set API_BASE_URL, WS_BASE_URL and API_BASE_KEY
 * in the environment or in a .env file in examples/kotlin):
 *   cd examples/kotlin && ./gradlew run -PmainClass=io.ekodb.client.examples.ClientBlueprintRealtimeDispatchWssKt
 */

package io.ekodb.client.examples

import io.ekodb.client.EkoDBClient
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.MutationNotification
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.WebSocketClient
import io.ekodb.client.functions.FunctionStageConfig
import io.ekodb.client.functions.ParameterDefinition
import io.ekodb.client.functions.QueryConditionOperator
import io.ekodb.client.functions.QueryLogicalOperator
import io.ekodb.client.functions.UserFunction
import io.ekodb.client.functions.queryCondition
import io.ekodb.client.functions.queryLogical
import io.ekodb.client.types.FieldType
import io.ekodb.client.types.Record
import io.github.cdimascio.dotenv.dotenv
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

private const val JOBS = "blueprint_dispatch_jobs_kt"
private const val ZONES = "blueprint_dispatch_zones_kt"
private const val LATE_AFTER_MINUTES = 30
private const val LIVE_TIMEOUT_MS = 10_000L
private val RUN_ID = "${ProcessHandle.current().pid()}_${System.currentTimeMillis()}"

private fun jobSchema(): SchemaBuilder = SchemaBuilder()
    .addField("code", FieldTypeSchemaBuilder("String").required().unique())
    .addField("zone", FieldTypeSchemaBuilder("String").required())
    .addField("status", FieldTypeSchemaBuilder("String").required().enumStrings("queued", "assigned", "rerouted", "done"))
    .addField("driver", FieldTypeSchemaBuilder("String").required())
    .addField("eta_minutes", FieldTypeSchemaBuilder("Integer").required().range(0, 1440))

private fun zoneSchema(): SchemaBuilder = SchemaBuilder()
    .addField("zone", FieldTypeSchemaBuilder("String").required().unique())
    .addField("active_jobs", FieldTypeSchemaBuilder("Integer").required().range(0, 100000))
    .addField("capacity", FieldTypeSchemaBuilder("Integer").required().range(0, 400))

/**
 * Stored API function: assigns a job to a driver and bumps the zone counter.
 * Both writes happen on the server, so concurrent assignments do not lose
 * increments.
 */
private fun assignFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Assign a job and count it in its zone",
    parameters = mapOf(
        "zone_id" to ParameterDefinition(required = true),
        "job_id" to ParameterDefinition(required = true),
        "driver" to ParameterDefinition(required = true),
    ),
    functions = listOf(
        FunctionStageConfig.Increment(
            collection = ZONES,
            record_id = "{{zone_id}}",
            field = "active_jobs",
            by = JsonPrimitive(1),
        ),
        FunctionStageConfig.UpdateById(
            collection = JOBS,
            record_id = "{{job_id}}",
            updates = buildJsonObject {
                put("status", "assigned")
                put("driver", "{{driver}}")
            },
        ),
        FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("assigned")), status_code = 200),
    ),
)

/**
 * Stored API function, run on a schedule: moves every assigned job that is
 * running late back to the pool. The update fires a mutation for each job, so
 * the subscribed board sees the reroute live.
 */
private fun sweepFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Reroute late assigned jobs to the pool",
    parameters = emptyMap(),
    functions = listOf(
        FunctionStageConfig.Update(
            collection = JOBS,
            filter = queryLogical(
                QueryLogicalOperator.And,
                listOf(
                    queryCondition("eta_minutes", QueryConditionOperator.Gt, JsonPrimitive(LATE_AFTER_MINUTES)),
                    queryCondition("status", QueryConditionOperator.Eq, JsonPrimitive("assigned")),
                ),
            ),
            updates = buildJsonObject {
                put("status", "rerouted")
                put("driver", "pool")
            },
        ),
        FunctionStageConfig.Return(fields = mapOf("status" to JsonPrimitive("swept")), status_code = 200),
    ),
)

private fun Record.unwrapped(field: String): FieldType? =
    this[field]?.let { o -> (o as? FieldType.ObjectValue)?.value?.takeIf { it.containsKey("type") }?.get("value") ?: o }

private fun Record.text(field: String): String? = (unwrapped(field) as? FieldType.StringValue)?.value

private fun Record.long(field: String): Long? = (unwrapped(field) as? FieldType.IntegerValue)?.value

private fun Record.id(): String = requireNotNull(text("id")) { "record has no id" }

private fun zoneRecord(zone: String): Record = Record.new()
    .insert("zone", zone)
    .insert("active_jobs", 0)
    .insert("capacity", 100)

private fun jobRecord(code: String, zone: String, etaMinutes: Int): Record = Record.new()
    .insert("code", code)
    .insert("zone", zone)
    .insert("status", "queued")
    .insert("driver", "unassigned")
    .insert("eta_minutes", etaMinutes)

private fun assignParams(zoneId: String, jobId: String, driver: String): Map<String, JsonElement> = mapOf(
    "zone_id" to JsonPrimitive(zoneId),
    "job_id" to JsonPrimitive(jobId),
    "driver" to JsonPrimitive(driver),
)

/**
 * Waits for the first buffered notification that [match] accepts. Notifications
 * that arrive before this call are kept in [mutations], so the wait cannot miss
 * an update that landed while the triggering call was still in flight.
 */
private suspend fun nextMutation(
    mutations: Channel<MutationNotification>,
    match: (MutationNotification) -> Boolean,
): MutationNotification = withTimeoutOrNull(LIVE_TIMEOUT_MS) {
    mutations.receiveAsFlow().first { match(it) }
} ?: error("timed out waiting for a live update")

/** Runs [action] and records a failure instead of throwing, so every cleanup step still runs. */
private suspend fun attempt(cleanupErrors: MutableList<Exception>, action: suspend () -> Unit) {
    try {
        action()
    } catch (failure: Exception) {
        cleanupErrors += failure
    }
}

private suspend fun CoroutineScope.runDispatchBlueprint(client: EkoDBClient, wsUrl: String) {
    val assignLabel = "bp_assign_kt_$RUN_ID"
    val sweepLabel = "bp_sweep_kt_$RUN_ID"
    val labels = listOf(assignLabel, sweepLabel)
    val mutations = Channel<MutationNotification>(Channel.UNLIMITED)
    var scheduleId: String? = null
    var socket: WebSocketClient? = null
    var subscribed = false
    var listener: Job? = null

    val primaryError = runCatching {
        println("--- 1. Collections with strict schemas ---")
        client.createCollection(JOBS, jobSchema().build())
        client.createCollection(ZONES, zoneSchema().build())
        val northId = client.insert(ZONES, zoneRecord("north")).id()
        val southId = client.insert(ZONES, zoneRecord("south")).id()
        println("Zones ready: north, south.\n")

        println("--- 2. Subscribe to live job changes over WebSocket ---")
        val connection = client.websocket(wsUrl)
        socket = connection
        connection.connect()
        val stream = connection.subscribe(JOBS)
        subscribed = true
        listener = launch { stream.collect { mutations.send(it) } }
        println("Subscribed to the jobs collection.\n")

        println("--- 3. Save the assign and sweep functions ---")
        client.saveFunction(assignFunction(assignLabel))
        client.saveFunction(sweepFunction(sweepLabel))
        println("Saved assign and sweep functions.\n")

        println("--- 4. Assign jobs and watch the board update ---")
        val late = client.insert(JOBS, jobRecord("DL-$RUN_ID-1", "north", 45))
        val onTime = client.insert(JOBS, jobRecord("DL-$RUN_ID-2", "south", 10))
        val lateId = late.id()
        client.callFunction(assignLabel, assignParams(northId, lateId, "driver-7"))
        // Match the update, not the insert that created the job.
        val update = nextMutation(mutations) { it.event == "update" && lateId in it.recordIds }
        println("Live update received for the late job (${update.event}).")

        println("\n--- 5. Concurrent assignments keep the zone counter exact ---")
        val burstA = client.insert(JOBS, jobRecord("DL-$RUN_ID-3", "north", 5))
        val burstB = client.insert(JOBS, jobRecord("DL-$RUN_ID-4", "north", 8))
        coroutineScope {
            listOf(
                async { client.callFunction(assignLabel, assignParams(northId, burstA.id(), "driver-8")) },
                async { client.callFunction(assignLabel, assignParams(northId, burstB.id(), "driver-9")) },
                async { client.callFunction(assignLabel, assignParams(southId, onTime.id(), "driver-10")) },
            ).awaitAll()
        }
        val north = client.findById(ZONES, northId)
        val south = client.findById(ZONES, southId)
        val northJobs = requireNotNull(north.long("active_jobs")) { "zone north has no active_jobs" }
        val southJobs = requireNotNull(south.long("active_jobs")) { "zone south has no active_jobs" }
        println("Zone counters after the burst: north $northJobs, south $southJobs")
        check(northJobs == 3L && southJobs == 1L) {
            "Expected north 3 and south 1, got north $northJobs and south $southJobs"
        }

        println("\n--- 6. Scheduled sweep reroutes the late job ---")
        val schedule = client.createSchedule(
            buildJsonObject {
                put("name", "bp_sweep_$RUN_ID")
                put("function_label", sweepLabel)
                put("cron_expression", "0 * * * * *")
                put("enabled", true)
            },
        )
        val createdScheduleId = requireNotNull(schedule["id"]?.jsonPrimitive?.content) { "schedule has no id" }
        scheduleId = createdScheduleId
        println("Schedule created (every minute): $createdScheduleId")

        client.callFunction(sweepLabel)
        val moved = nextMutation(mutations) { it.event == "update" && lateId in it.recordIds }
        val lateJob = client.findById(JOBS, lateId)
        println(
            "Sweep ran (${moved.event}). Late job is now ${lateJob.text("status")}, " +
                "driver ${lateJob.text("driver")}.",
        )
        check(lateJob.text("status") == "rerouted" && lateJob.text("driver") == "pool") {
            "Late job was not rerouted: $lateJob"
        }
    }.exceptionOrNull()

    val cleanupErrors = mutableListOf<Exception>()
    scheduleId?.let { id -> attempt(cleanupErrors) { client.deleteSchedule(id) } }
    for (label in labels) {
        attempt(cleanupErrors) { client.deleteUserFunction(label) }
    }
    val connection = socket
    if (connection != null && subscribed) {
        attempt(cleanupErrors) { connection.unsubscribe(JOBS) }
    }
    listener?.cancel()
    connection?.let { live -> attempt(cleanupErrors) { live.close() } }
    attempt(cleanupErrors) { client.deleteCollection(JOBS) }
    attempt(cleanupErrors) { client.deleteCollection(ZONES) }
    // A failed cleanup fails the run: leftover collections would skew the next run.
    primaryError?.let { throw it }
    cleanupErrors.firstOrNull()?.let { throw it }
}

fun main() = runBlocking {
    println("=== Realtime Dispatch Blueprint (Kotlin) ===\n")

    val dotenv = dotenv { ignoreIfMissing = true }
    val client = EkoDBClient.builder()
        .baseUrl(dotenv["API_BASE_URL"] ?: "http://localhost:8080")
        .apiKey(dotenv["API_BASE_KEY"] ?: "a-test-api-key-from-ekodb-0123456789")
        .build()
    try {
        runDispatchBlueprint(client, dotenv["WS_BASE_URL"] ?: "ws://localhost:8080")
    } finally {
        client.close()
    }

    println("\nBlueprint complete.")
}
