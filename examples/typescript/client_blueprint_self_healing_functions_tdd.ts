/**
 * Self-healing functions blueprint, test-first promotion (TypeScript)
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
 * environment or in a .env file in examples/typescript):
 *   cd examples/typescript && npx tsx client_blueprint_self_healing_functions_tdd.ts
 */

import {
  EkoDBClient,
  FieldTypeSchemaBuilder,
  SchemaBuilder,
  Stage,
  type UserFunction,
} from "@ekodb/ekodb-client";
import * as dotenv from "dotenv";

dotenv.config();

const BASE_URL = process.env.API_BASE_URL || "http://localhost:8080";
const API_KEY =
  process.env.API_BASE_KEY || "a-test-api-key-from-ekodb-0123456789";

const RUN_ID = `${process.pid}_${Date.now()}`;
const TARGET = `bp_intake_${RUN_ID}`;
const TEST_FUNCTION = `test_${TARGET}`;
const FIXTURES = `test_${TARGET}_fixtures`;
const ORDERS = "blueprint_tdd_orders_ts";
const TEST_LOGS = "blueprint_tdd_function_test_logs_ts";
const REGISTRY = "blueprint_tdd_registry_ts";

interface Fixture {
  case_name: string;
  sku: string;
  quantity?: number;
  expected_status: number;
}

/** Correct expectations: the valid order is accepted, the order without quantity is refused. */
const GOOD_SUITE: Fixture[] = [
  {
    case_name: "valid_order",
    sku: "SKU-100",
    quantity: 3,
    expected_status: 201,
  },
  { case_name: "missing_quantity", sku: "SKU-101", expected_status: 400 },
];

/** Same cases, but one expectation is wrong, so the gate must block. */
const BAD_SUITE: Fixture[] = [
  ...GOOD_SUITE,
  { case_name: "wrong_expectation", sku: "SKU-102", expected_status: 201 },
];

function ordersSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("sku", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "status",
      new FieldTypeSchemaBuilder("String").required().enums(["accepted"]),
    );
}

function fixturesSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("case_name", new FieldTypeSchemaBuilder("String").required())
    .addField("sku", new FieldTypeSchemaBuilder("String").required())
    .addField("quantity", new FieldTypeSchemaBuilder("Integer"))
    .addField(
      "expected_status",
      new FieldTypeSchemaBuilder("Integer").required(),
    );
}

function logSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("run_id", new FieldTypeSchemaBuilder("String").required())
    .addField("case_name", new FieldTypeSchemaBuilder("String").required())
    .addField("function_label", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "expected_status",
      new FieldTypeSchemaBuilder("Integer").required(),
    )
    .addField(
      "observed_status",
      new FieldTypeSchemaBuilder("Integer").required(),
    )
    .addField("passed", new FieldTypeSchemaBuilder("Boolean").required());
}

function registrySchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("function_label", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "status",
      new FieldTypeSchemaBuilder("String")
        .required()
        .enums(["promoted", "blocked"]),
    )
    .addField("run_id", new FieldTypeSchemaBuilder("String").required())
    .addField("failed_cases", new FieldTypeSchemaBuilder("Integer").required());
}

/** Target: validates the order and writes it. The required parameters are the contract. */
function targetFunction(label: string): UserFunction {
  return {
    label,
    name: "Order intake",
    parameters: { sku: { required: true }, quantity: { required: true } },
    functions: [
      Stage.insert(ORDERS, { sku: "{{sku}}", status: "accepted" }),
      Stage.returnResponse(
        { sku: "{{sku}}", quantity: "{{quantity}}", status: "accepted" },
        201,
      ),
    ],
  };
}

/**
 * Coupled test function: runs the target with the fixture's inputs. It shares
 * the target's required parameters, so an input the target refuses is refused
 * here too, and the harness sees the same status.
 */
function testFunction(label: string): UserFunction {
  return {
    label,
    name: "Test: order intake against fixtures",
    parameters: { sku: { required: true }, quantity: { required: true } },
    functions: [
      Stage.callFunction(TARGET, {
        sku: "{{sku}}",
        quantity: "{{quantity}}",
      }),
      Stage.returnResponse({ checked: true }, 201),
    ],
  };
}

/** Status code carried by an SDK error ("... status 400 ..."), or undefined. */
function statusOf(error: unknown): number | undefined {
  if (
    typeof error === "object" &&
    error !== null &&
    "status" in error &&
    typeof (error as { status?: unknown }).status === "number"
  ) {
    return (error as { status: number }).status;
  }
  const message = error instanceof Error ? error.message : String(error);
  const match = /status (\d{3})/.exec(message);
  return match ? Number(match[1]) : undefined;
}

interface SuiteVerdict {
  status: "promoted" | "blocked";
  failed: string[];
}

/**
 * Runs every fixture through the coupled test function, logs each result, and
 * promotes the target only when every case matches its expected status.
 */
async function runSuite(
  client: EkoDBClient,
  fixtures: Fixture[],
): Promise<SuiteVerdict> {
  // Mock fixture collection: the suite's inputs are stored, so a failing run can be inspected.
  for (const fixture of fixtures) {
    await client.insert(FIXTURES, { ...fixture });
  }

  const failed: string[] = [];
  for (const fixture of fixtures) {
    let observed: number;
    try {
      await client.callFunction(TEST_FUNCTION, {
        sku: fixture.sku,
        quantity: fixture.quantity,
      });
      observed = 201;
    } catch (error) {
      observed = statusOf(error) ?? 500;
    }
    const passed = observed === fixture.expected_status;
    await client.insert(TEST_LOGS, {
      run_id: RUN_ID,
      case_name: fixture.case_name,
      function_label: TARGET,
      expected_status: fixture.expected_status,
      observed_status: observed,
      passed,
    });
    console.log(
      `  ${passed ? "pass" : "FAIL"} ${fixture.case_name}: expected ${fixture.expected_status}, observed ${observed}`,
    );
    if (!passed) failed.push(fixture.case_name);
  }

  const status = failed.length === 0 ? "promoted" : "blocked";
  await client.insert(REGISTRY, {
    function_label: TARGET,
    status,
    run_id: RUN_ID,
    failed_cases: failed.length,
  });
  return { status, failed };
}

async function main() {
  console.log("=== Self-healing Functions Blueprint (TypeScript) ===\n");

  const client = new EkoDBClient(BASE_URL, API_KEY);
  await client.init();

  const labels = [TEST_FUNCTION, TARGET];
  const collections = [FIXTURES, ORDERS, TEST_LOGS, REGISTRY];
  let primaryError: unknown;

  try {
    console.log("--- 1. Collections ---");
    await client.createCollection(ORDERS, ordersSchema());
    await client.createCollection(FIXTURES, fixturesSchema());
    await client.createCollection(TEST_LOGS, logSchema());
    await client.createCollection(REGISTRY, registrySchema());
    console.log("");

    console.log("--- 2. Target and coupled test function ---");
    await client.saveUserFunction(targetFunction(TARGET));
    await client.saveUserFunction(testFunction(TEST_FUNCTION));
    console.log(`Saved ${TARGET} and ${TEST_FUNCTION}.\n`);

    console.log(
      "--- 3. Suite with a wrong expectation must block promotion ---",
    );
    const blocked = await runSuite(client, BAD_SUITE);
    console.log(
      `Verdict: ${blocked.status} (failed: ${blocked.failed.join(", ")})`,
    );
    if (blocked.status !== "blocked" || blocked.failed.length !== 1) {
      throw new Error(
        "The gate did not block the function on the wrong expectation",
      );
    }
    console.log("");

    console.log("--- 4. Correct suite promotes the function ---");
    const promoted = await runSuite(client, GOOD_SUITE);
    console.log(`Verdict: ${promoted.status}`);
    if (promoted.status !== "promoted") {
      throw new Error(`Expected promotion, got: ${promoted.failed.join(", ")}`);
    }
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

main().catch((error) => {
  console.error("Blueprint failed:", error);
  process.exit(1);
});
