/**
 * Self-healing functions blueprint, test-first promotion (Kotlin)
 *
 * Business problem: an order intake function must not reach production with a
 * changed contract. Every stored function ships with its own fixtures and a
 * test function. A run checks each fixture against the function, logs what it
 * observed, and promotes the function only when every case matches its
 * expectation. A failing case blocks promotion, and the log says which case
 * broke, so the next change is verified before it is promoted again.
 *
 * It replaces: Express (the endpoint), Prisma (the fixtures and test data),
 * Redis (the promotion state), Airflow (the test run) and Datadog (the
 * failure log).
 *
 * What "self-healing" means here, precisely: a regression is detected before
 * promotion and blocks it, and the failure is recorded where the next run can
 * read it. The example does not rewrite a broken function on its own. Repair is
 * a function update, after which the next run has to pass before the function is
 * promoted again.
 *
 * What it does, end to end:
 *   1. Creates the orders, fixture, test-log and promotion collections.
 *   2. Saves the target stored function (order intake) and its coupled test
 *      function, test_<target>, which calls the target with fixture inputs.
 *   3. Runs a suite with one deliberately wrong expectation. The harness logs
 *      the mismatch and blocks promotion. This shows the gate working.
 *   4. Runs the correct suite. Every case matches and the function is promoted.
 *   5. Removes everything it created.
 *
 * Expected statuses: 201 means the test function accepted the case (the target
 * ran); 400 means the input was refused before anything ran.
 *
 * Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
 * environment or in a .env file in examples/kotlin):
 *   cd examples/kotlin && ./gradlew run -PmainClass=io.ekodb.client.examples.ClientBlueprintSelfHealingFunctionsTddKt
 */

package io.ekodb.client.examples

import io.ekodb.client.EkoDBClient
import io.ekodb.client.EkoDBHttpException
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder
import io.ekodb.client.functions.FunctionStageConfig
import io.ekodb.client.functions.ParameterDefinition
import io.ekodb.client.functions.UserFunction
import io.ekodb.client.types.Record
import io.github.cdimascio.dotenv.dotenv
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private val RUN_ID = "${ProcessHandle.current().pid()}_${System.currentTimeMillis()}"
private val TARGET = "blueprint_tdd_order_intake_$RUN_ID"
private val TEST_FUNCTION = "test_$TARGET"
private val FIXTURES = "test_${TARGET}_fixtures"
private const val ORDERS = "blueprint_tdd_orders_kt"
private const val TEST_LOGS = "blueprint_tdd_function_test_logs_kt"
private const val REGISTRY = "blueprint_tdd_registry_kt"

private data class Fixture(
    val caseName: String,
    val sku: String,
    val quantity: Int? = null,
    val expectedStatus: Int,
)

private data class SuiteVerdict(val status: String, val failed: List<String>)

/** Correct expectations: the valid order is accepted, the order without quantity is refused. */
private val GOOD_SUITE = listOf(
    Fixture(caseName = "valid_order", sku = "SKU-100", quantity = 3, expectedStatus = 201),
    Fixture(caseName = "missing_quantity", sku = "SKU-101", expectedStatus = 400),
)

/** Same cases, but one expectation is wrong, so the gate must block. */
private val BAD_SUITE = GOOD_SUITE + Fixture(caseName = "wrong_expectation", sku = "SKU-102", expectedStatus = 201)

private fun ordersSchema(): SchemaBuilder = SchemaBuilder()
    .addField("sku", FieldTypeSchemaBuilder("String").required())
    .addField("status", FieldTypeSchemaBuilder("String").required().enumStrings("accepted"))

private fun fixturesSchema(): SchemaBuilder = SchemaBuilder()
    .addField("case_name", FieldTypeSchemaBuilder("String").required())
    .addField("sku", FieldTypeSchemaBuilder("String").required())
    .addField("quantity", FieldTypeSchemaBuilder("Integer"))
    .addField("expected_status", FieldTypeSchemaBuilder("Integer").required())

private fun logSchema(): SchemaBuilder = SchemaBuilder()
    .addField("run_id", FieldTypeSchemaBuilder("String").required())
    .addField("case_name", FieldTypeSchemaBuilder("String").required())
    .addField("function_label", FieldTypeSchemaBuilder("String").required())
    .addField("expected_status", FieldTypeSchemaBuilder("Integer").required())
    .addField("observed_status", FieldTypeSchemaBuilder("Integer").required())
    .addField("passed", FieldTypeSchemaBuilder("Boolean").required())

private fun registrySchema(): SchemaBuilder = SchemaBuilder()
    .addField("function_label", FieldTypeSchemaBuilder("String").required())
    .addField("status", FieldTypeSchemaBuilder("String").required().enumStrings("promoted", "blocked"))
    .addField("run_id", FieldTypeSchemaBuilder("String").required())
    .addField("failed_cases", FieldTypeSchemaBuilder("Integer").required())

/** Target: validates the order and writes it. The required parameters are the contract. */
private fun targetFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Order intake",
    parameters = mapOf(
        "sku" to ParameterDefinition(required = true),
        "quantity" to ParameterDefinition(required = true),
    ),
    functions = listOf(
        FunctionStageConfig.Insert(
            collection = ORDERS,
            record = buildJsonObject {
                put("sku", "{{sku}}")
                put("status", "accepted")
            },
        ),
        FunctionStageConfig.Return(
            fields = mapOf(
                "sku" to JsonPrimitive("{{sku}}"),
                "quantity" to JsonPrimitive("{{quantity}}"),
                "status" to JsonPrimitive("accepted"),
            ),
            status_code = 201,
        ),
    ),
)

/**
 * Coupled test function: runs the target with the fixture's inputs. It shares
 * the target's required parameters, so an input the target refuses is refused
 * here too, and the harness sees the same status.
 */
private fun testFunction(label: String): UserFunction = UserFunction(
    label = label,
    name = "Test: order intake against fixtures",
    parameters = mapOf(
        "sku" to ParameterDefinition(required = true),
        "quantity" to ParameterDefinition(required = true),
    ),
    functions = listOf(
        FunctionStageConfig.CallFunction(
            function_label = TARGET,
            params = buildJsonObject {
                put("sku", "{{sku}}")
                put("quantity", "{{quantity}}")
            },
        ),
        FunctionStageConfig.Return(fields = mapOf("checked" to JsonPrimitive(true)), status_code = 201),
    ),
)

private fun fixtureRecord(fixture: Fixture): Record {
    val record = Record.new()
        .insert("case_name", fixture.caseName)
        .insert("sku", fixture.sku)
        .insert("expected_status", fixture.expectedStatus)
    fixture.quantity?.let { record.insert("quantity", it) }
    return record
}

/** Parameters for one fixture. A missing quantity is left out, so the target sees it as absent. */
private fun testParams(fixture: Fixture): Map<String, JsonElement> = buildMap<String, JsonElement> {
    put("sku", JsonPrimitive(fixture.sku))
    fixture.quantity?.let { put("quantity", JsonPrimitive(it)) }
}

/**
 * Runs every fixture through the coupled test function, logs each result, and
 * promotes the target only when every case matches its expected status.
 */
private suspend fun runSuite(client: EkoDBClient, fixtures: List<Fixture>): SuiteVerdict {
    // Mock fixture collection: the suite's inputs are stored, so a failing run can be inspected.
    for (fixture in fixtures) {
        client.insert(FIXTURES, fixtureRecord(fixture))
    }

    val failed = mutableListOf<String>()
    for (fixture in fixtures) {
        val observed = try {
            client.callFunction(TEST_FUNCTION, testParams(fixture))
            201
        } catch (e: Exception) {
            (e as? EkoDBHttpException)?.statusCode ?: 500
        }
        val passed = observed == fixture.expectedStatus
        client.insert(
            TEST_LOGS,
            Record.new()
                .insert("run_id", RUN_ID)
                .insert("case_name", fixture.caseName)
                .insert("function_label", TARGET)
                .insert("expected_status", fixture.expectedStatus)
                .insert("observed_status", observed)
                .insert("passed", passed),
        )
        println("  ${if (passed) "pass" else "FAIL"} ${fixture.caseName}: expected ${fixture.expectedStatus}, observed $observed")
        if (!passed) failed += fixture.caseName
    }

    val status = if (failed.isEmpty()) "promoted" else "blocked"
    client.insert(
        REGISTRY,
        Record.new()
            .insert("function_label", TARGET)
            .insert("status", status)
            .insert("run_id", RUN_ID)
            .insert("failed_cases", failed.size),
    )
    return SuiteVerdict(status, failed)
}

/** Runs [action] and records a failure instead of throwing, so every cleanup step still runs. */
private suspend fun attempt(cleanupErrors: MutableList<Exception>, action: suspend () -> Unit) {
    try {
        action()
    } catch (failure: Exception) {
        cleanupErrors += failure
    }
}

private suspend fun runTddBlueprint(client: EkoDBClient) {
    val labels = listOf(TEST_FUNCTION, TARGET)
    val collections = listOf(FIXTURES, ORDERS, TEST_LOGS, REGISTRY)

    val primaryError = runCatching {
        println("--- 1. Collections ---")
        client.createCollection(ORDERS, ordersSchema().build())
        client.createCollection(FIXTURES, fixturesSchema().build())
        client.createCollection(TEST_LOGS, logSchema().build())
        client.createCollection(REGISTRY, registrySchema().build())
        println()

        println("--- 2. Target and coupled test function ---")
        client.saveFunction(targetFunction(TARGET))
        client.saveFunction(testFunction(TEST_FUNCTION))
        println("Saved $TARGET and $TEST_FUNCTION.\n")

        println("--- 3. Suite with a wrong expectation must block promotion ---")
        val blocked = runSuite(client, BAD_SUITE)
        println("Verdict: ${blocked.status} (failed: ${blocked.failed.joinToString(", ")})")
        check(blocked.status == "blocked" && blocked.failed.size == 1) {
            "The gate did not block the function on the wrong expectation"
        }
        println()

        println("--- 4. Correct suite promotes the function ---")
        val promoted = runSuite(client, GOOD_SUITE)
        println("Verdict: ${promoted.status}")
        check(promoted.status == "promoted") { "Expected promotion, got: ${promoted.failed.joinToString(", ")}" }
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
    println("=== Self-healing Functions Blueprint (Kotlin) ===\n")

    val dotenv = dotenv { ignoreIfMissing = true }
    val client = EkoDBClient.builder()
        .baseUrl(dotenv["API_BASE_URL"] ?: "http://localhost:8080")
        .apiKey(dotenv["API_BASE_KEY"] ?: "a-test-api-key-from-ekodb-0123456789")
        .build()
    try {
        runTddBlueprint(client)
    } finally {
        client.close()
    }

    println("\nBlueprint complete.")
}
