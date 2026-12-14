/**
 * Business command center blueprint (TypeScript)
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
 * environment or in a .env file in examples/typescript):
 *   cd examples/typescript && npx tsx client_blueprint_business_command_center.ts
 */

import {
  EkoDBClient,
  FieldTypeSchemaBuilder,
  SchemaBuilder,
  Stage,
  getValue,
  type UserFunction,
} from "@ekodb/ekodb-client";
import * as dotenv from "dotenv";

dotenv.config();

const REGIONS = ["emea", "amer", "apac"];
const PROJECTS = "blueprint_cc_projects_ts";
const TEAM = "blueprint_cc_team_ts";
const CACHE_KEY = "blueprint_cc_kpi_snapshot_ts";
const CACHE_TTL_SECS = 300;
const RUN_ID = `${process.pid}_${Date.now()}`;

interface ProjectRecord {
  name: string;
  region: string;
  status: string;
  budget: number;
  spent: number;
  delivered_tasks: number;
  planned_tasks: number;
}

interface TeamRecord {
  name: string;
  region: string;
  capacity_hours: number;
  allocated_hours: number;
}

interface RegionKpi {
  region: string;
  projects: number;
  budget_burn_pct: number;
  delivery_pct: number;
  capacity_pct: number;
}

interface Snapshot {
  regions: RegionKpi[];
}

function percent(part: number, whole: number): number {
  if (!Number.isFinite(part) || !Number.isFinite(whole) || whole <= 0) {
    return 0;
  }
  return Math.round((part / whole) * 1000) / 10;
}

function projectSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("name", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "region",
      new FieldTypeSchemaBuilder("String").required().enums([...REGIONS]),
    )
    .addField(
      "status",
      new FieldTypeSchemaBuilder("String")
        .required()
        .enums(["on_track", "at_risk", "done"]),
    )
    .addField(
      "budget",
      new FieldTypeSchemaBuilder("Float").required().range(0, 100000000),
    )
    .addField(
      "spent",
      new FieldTypeSchemaBuilder("Float").required().range(0, 100000000),
    )
    .addField(
      "delivered_tasks",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 1000000),
    )
    .addField(
      "planned_tasks",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 1000000),
    );
}

function teamSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("name", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "region",
      new FieldTypeSchemaBuilder("String").required().enums([...REGIONS]),
    )
    .addField(
      "capacity_hours",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 400),
    )
    .addField(
      "allocated_hours",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 400),
    );
}

const PROJECT_SEED: ProjectRecord[] = [
  {
    name: "Ledger migration",
    region: "emea",
    status: "on_track",
    budget: 420000,
    spent: 260000,
    delivered_tasks: 34,
    planned_tasks: 40,
  },
  {
    name: "Checkout rebuild",
    region: "emea",
    status: "at_risk",
    budget: 180000,
    spent: 171000,
    delivered_tasks: 12,
    planned_tasks: 30,
  },
  {
    name: "Partner portal",
    region: "amer",
    status: "on_track",
    budget: 300000,
    spent: 120000,
    delivered_tasks: 22,
    planned_tasks: 25,
  },
  {
    name: "Data platform",
    region: "apac",
    status: "done",
    budget: 250000,
    spent: 248000,
    delivered_tasks: 50,
    planned_tasks: 50,
  },
];

const TEAM_SEED: TeamRecord[] = [
  {
    name: "Platform A",
    region: "emea",
    capacity_hours: 320,
    allocated_hours: 300,
  },
  {
    name: "Platform B",
    region: "amer",
    capacity_hours: 280,
    allocated_hours: 150,
  },
  {
    name: "Platform C",
    region: "apac",
    capacity_hours: 200,
    allocated_hours: 190,
  },
];

/**
 * Stored function: budget, spend and delivery totals for each region. The
 * group stage sums the project fields on the server.
 */
function budgetByRegionFunction(label: string): UserFunction {
  return {
    label,
    name: "Budget and delivery totals by region",
    parameters: {},
    functions: [
      Stage.findAll(PROJECTS),
      Stage.group(
        ["region"],
        [
          { output_field: "projects", operation: "Count" as const },
          {
            output_field: "total_budget",
            operation: "Sum" as const,
            input_field: "budget",
          },
          {
            output_field: "total_spent",
            operation: "Sum" as const,
            input_field: "spent",
          },
          {
            output_field: "delivered_tasks",
            operation: "Sum" as const,
            input_field: "delivered_tasks",
          },
          {
            output_field: "planned_tasks",
            operation: "Sum" as const,
            input_field: "planned_tasks",
          },
        ],
      ),
    ],
  };
}

/** Stored function: hours allocated against capacity for each region. */
function teamCapacityFunction(label: string): UserFunction {
  return {
    label,
    name: "Team capacity totals by region",
    parameters: {},
    functions: [
      Stage.findAll(TEAM),
      Stage.group(
        ["region"],
        [
          { output_field: "people", operation: "Count" as const },
          {
            output_field: "capacity_hours",
            operation: "Sum" as const,
            input_field: "capacity_hours",
          },
          {
            output_field: "allocated_hours",
            operation: "Sum" as const,
            input_field: "allocated_hours",
          },
        ],
      ),
    ],
  };
}

/** Runs both stored functions and derives the per-region percentages. */
async function buildSnapshot(
  client: EkoDBClient,
  budgetLabel: string,
  capacityLabel: string,
): Promise<Snapshot> {
  const budgetResult = await client.callFunction(budgetLabel);
  const capacityResult = await client.callFunction(capacityLabel);

  const capacityByRegion = new Map<string, Record<string, any>>();
  for (const row of capacityResult.records) {
    capacityByRegion.set(String(getValue(row.region)), row);
  }

  const regions: RegionKpi[] = budgetResult.records.map((row) => {
    const region = String(getValue(row.region));
    const capacity = capacityByRegion.get(region);
    return {
      region,
      projects: Number(getValue(row.projects)),
      budget_burn_pct: percent(
        Number(getValue(row.total_spent)),
        Number(getValue(row.total_budget)),
      ),
      delivery_pct: percent(
        Number(getValue(row.delivered_tasks)),
        Number(getValue(row.planned_tasks)),
      ),
      capacity_pct: percent(
        Number(getValue(capacity?.allocated_hours) ?? 0),
        Number(getValue(capacity?.capacity_hours) ?? 0),
      ),
    };
  });

  regions.sort((a, b) => a.region.localeCompare(b.region));
  return { regions };
}

async function main() {
  console.log("=== Business Command Center Blueprint (TypeScript) ===\n");

  const client = new EkoDBClient(
    process.env.API_BASE_URL || "http://localhost:8080",
    process.env.API_BASE_KEY || "",
  );
  await client.init();

  const budgetLabel = `bp_budget_${RUN_ID}`;
  const capacityLabel = `bp_cap_${RUN_ID}`;
  const functionLabels = [budgetLabel, capacityLabel];
  let chatId: string | undefined;
  let primaryError: unknown;

  try {
    console.log("--- 1. Collections with strict schemas ---");
    await client.createCollection(PROJECTS, projectSchema());
    await client.createCollection(TEAM, teamSchema());
    for (const project of PROJECT_SEED) {
      await client.insert(PROJECTS, { ...project });
    }
    for (const member of TEAM_SEED) {
      await client.insert(TEAM, { ...member });
    }
    console.log(
      `Seeded ${PROJECT_SEED.length} projects and ${TEAM_SEED.length} team records.\n`,
    );

    console.log("--- 2. Stored functions compute the KPIs ---");
    await client.saveUserFunction(budgetByRegionFunction(budgetLabel));
    await client.saveUserFunction(teamCapacityFunction(capacityLabel));

    let snapshot: Snapshot;
    if (await client.kvExists(CACHE_KEY)) {
      console.log(
        "Cache hit: serving the KPI snapshot from the key-value store.\n",
      );
      snapshot = (await client.kvGet(CACHE_KEY)) as Snapshot;
    } else {
      console.log("Cache miss: computing the KPI snapshot from the functions.");
      snapshot = await buildSnapshot(client, budgetLabel, capacityLabel);
      await client.kvSet(CACHE_KEY, snapshot, CACHE_TTL_SECS);
      console.log(`Cached for ${CACHE_TTL_SECS} seconds.\n`);
    }

    if (snapshot.regions.length !== REGIONS.length) {
      throw new Error(
        `Expected KPIs for ${REGIONS.length} regions, got ${snapshot.regions.length}`,
      );
    }
    for (const kpi of snapshot.regions) {
      console.log(
        `${kpi.region.toUpperCase()}: ${kpi.projects} projects, ` +
          `burn ${kpi.budget_burn_pct}%, delivery ${kpi.delivery_pct}%, ` +
          `capacity ${kpi.capacity_pct}%`,
      );
    }

    console.log("\n--- 3. Native AI chat writes the executive brief ---");
    const session = await client.createChatSession({
      collections: [{ collection_name: PROJECTS, fields: [] }],
      llm_provider: "openai",
      llm_model: "gpt-6-luna",
      max_tokens: 4096,
      system_prompt:
        "You write short executive briefs. Use only the figures you are given.",
    });
    chatId = session.chat_id;
    const response = await client.chatMessage(chatId, {
      message: `Write a three-sentence brief for an operations lead from these KPIs: ${JSON.stringify(snapshot)}`,
    });
    console.log(response.responses.join("\n"));
  } catch (error) {
    primaryError = error;
  } finally {
    const cleanupErrors: unknown[] = [];
    const attempt = async (action: () => Promise<unknown>) => {
      try {
        await action();
      } catch (error) {
        cleanupErrors.push(error);
      }
    };
    if (chatId) await attempt(() => client.deleteChatSession(chatId as string));
    for (const label of functionLabels) {
      await attempt(() => client.deleteUserFunction(label));
    }
    await attempt(() => client.kvDelete(CACHE_KEY));
    await attempt(() => client.deleteCollection(PROJECTS));
    await attempt(() => client.deleteCollection(TEAM));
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
