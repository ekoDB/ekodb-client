/**
 * Realtime dispatch blueprint (TypeScript)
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
 * Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
 * environment or in a .env file in examples/typescript):
 *   cd examples/typescript && npx tsx client_blueprint_realtime_dispatch_wss.ts
 */

import {
  EkoDBClient,
  FieldTypeSchemaBuilder,
  SchemaBuilder,
  Stage,
  WebSocketClient,
  getValue,
  queryExpression,
  type MutationNotification,
  type UserFunction,
} from "@ekodb/ekodb-client";
import * as dotenv from "dotenv";

dotenv.config();

const BASE_URL = process.env.API_BASE_URL || "http://localhost:8080";
const WS_URL = process.env.WS_BASE_URL || "ws://localhost:8080";
const API_KEY =
  process.env.API_BASE_KEY || "a-test-api-key-from-ekodb-0123456789";

const JOBS = "blueprint_dispatch_jobs_ts";
const ZONES = "blueprint_dispatch_zones_ts";
const LATE_AFTER_MINUTES = 30;
const LIVE_TIMEOUT_MS = 10000;
const RUN_ID = `${process.pid}_${Date.now()}`;

interface Waiter {
  match: (notification: MutationNotification) => boolean;
  resolve: (notification: MutationNotification) => void;
}

function jobSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("code", new FieldTypeSchemaBuilder("String").required().unique())
    .addField("zone", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "status",
      new FieldTypeSchemaBuilder("String")
        .required()
        .enums(["queued", "assigned", "rerouted", "done"]),
    )
    .addField("driver", new FieldTypeSchemaBuilder("String").required())
    .addField(
      "eta_minutes",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 1440),
    );
}

function zoneSchema(): SchemaBuilder {
  return new SchemaBuilder()
    .addField("zone", new FieldTypeSchemaBuilder("String").required().unique())
    .addField(
      "active_jobs",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 100000),
    )
    .addField(
      "capacity",
      new FieldTypeSchemaBuilder("Integer").required().range(0, 400),
    );
}

/**
 * Stored API function: assigns a job to a driver and bumps the zone counter.
 * Both writes happen on the server, so concurrent assignments do not lose
 * increments.
 */
function assignFunction(label: string): UserFunction {
  return {
    label,
    name: "Assign a job and count it in its zone",
    parameters: {
      zone_id: { required: true },
      job_id: { required: true },
      driver: { required: true },
    },
    functions: [
      Stage.increment(ZONES, "{{zone_id}}", "active_jobs", 1),
      Stage.updateById(JOBS, "{{job_id}}", {
        status: "assigned",
        driver: "{{driver}}",
      }),
      Stage.returnResponse({ status: "assigned" }, 200),
    ],
  };
}

/**
 * Stored API function, run on a schedule: moves every assigned job that is
 * running late back to the pool. The update fires a mutation for each job, so
 * the subscribed board sees the reroute live.
 */
function sweepFunction(label: string): UserFunction {
  return {
    label,
    name: "Reroute late assigned jobs to the pool",
    parameters: {},
    functions: [
      Stage.update(
        JOBS,
        queryExpression({
          type: "Logical",
          content: {
            operator: "And",
            expressions: [
              {
                type: "Condition",
                content: {
                  field: "eta_minutes",
                  operator: "Gt",
                  value: LATE_AFTER_MINUTES,
                },
              },
              {
                type: "Condition",
                content: { field: "status", operator: "Eq", value: "assigned" },
              },
            ],
          },
        }),
        { status: "rerouted", driver: "pool" },
      ),
      Stage.returnResponse({ status: "swept" }, 200),
    ],
  };
}

async function main() {
  console.log("=== Realtime Dispatch Blueprint (TypeScript) ===\n");

  const client = new EkoDBClient(BASE_URL, API_KEY);
  await client.init();

  const assignLabel = `bp_assign_ts_${RUN_ID}`;
  const sweepLabel = `bp_sweep_ts_${RUN_ID}`;
  const labels = [assignLabel, sweepLabel];
  let scheduleId: string | undefined;
  let ws: WebSocketClient | undefined;
  let subscribed = false;
  let primaryError: unknown;

  // Live updates arrive on the WebSocket stream. Waiters are resolved as the
  // matching notification comes in, so a caller can wait for one specific change.
  const waiters: Waiter[] = [];
  const nextMutation = (
    match: (notification: MutationNotification) => boolean,
  ): Promise<MutationNotification> =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(new Error("timed out waiting for a live update")),
        LIVE_TIMEOUT_MS,
      );
      waiters.push({
        match,
        resolve: (notification) => {
          clearTimeout(timer);
          resolve(notification);
        },
      });
    });

  try {
    console.log("--- 1. Collections with strict schemas ---");
    await client.createCollection(JOBS, jobSchema());
    await client.createCollection(ZONES, zoneSchema());
    const zoneIds = new Map<string, string>();
    for (const zone of ["north", "south"]) {
      const record = await client.insert(ZONES, {
        zone,
        active_jobs: 0,
        capacity: 100,
      });
      zoneIds.set(zone, String(getValue(record.id)));
    }
    console.log("Zones ready: north, south.\n");

    console.log("--- 2. Subscribe to live job changes over WebSocket ---");
    await client.refreshToken();
    const token = (await client.getToken())!;
    ws = new WebSocketClient(WS_URL, token);
    const stream = await ws.subscribe(JOBS);
    subscribed = true;
    stream.on("mutation", (notification: MutationNotification) => {
      for (const waiter of [...waiters]) {
        if (waiter.match(notification)) {
          waiters.splice(waiters.indexOf(waiter), 1);
          waiter.resolve(notification);
        }
      }
    });
    console.log("Subscribed to the jobs collection.\n");

    console.log("--- 3. Save the assign and sweep functions ---");
    await client.saveUserFunction(assignFunction(assignLabel));
    await client.saveUserFunction(sweepFunction(sweepLabel));
    console.log("Saved assign and sweep functions.\n");

    console.log("--- 4. Assign jobs and watch the board update ---");
    const late = await client.insert(JOBS, {
      code: `DL-${RUN_ID}-1`,
      zone: "north",
      status: "queued",
      driver: "unassigned",
      eta_minutes: 45,
    });
    const onTime = await client.insert(JOBS, {
      code: `DL-${RUN_ID}-2`,
      zone: "south",
      status: "queued",
      driver: "unassigned",
      eta_minutes: 10,
    });
    const lateId = String(getValue(late.id));
    // Match the update, not the insert that created the job.
    const liveLate = nextMutation(
      (n) => n.event === "update" && n.recordIds.includes(lateId),
    );
    await client.callFunction(assignLabel, {
      zone_id: zoneIds.get("north"),
      job_id: lateId,
      driver: "driver-7",
    });
    const update = await liveLate;
    console.log(`Live update received for the late job (${update.event}).`);

    console.log(
      "\n--- 5. Concurrent assignments keep the zone counter exact ---",
    );
    const burstA = await client.insert(JOBS, {
      code: `DL-${RUN_ID}-3`,
      zone: "north",
      status: "queued",
      driver: "unassigned",
      eta_minutes: 5,
    });
    const burstB = await client.insert(JOBS, {
      code: `DL-${RUN_ID}-4`,
      zone: "north",
      status: "queued",
      driver: "unassigned",
      eta_minutes: 8,
    });
    await Promise.all([
      client.callFunction(assignLabel, {
        zone_id: zoneIds.get("north"),
        job_id: String(getValue(burstA.id)),
        driver: "driver-8",
      }),
      client.callFunction(assignLabel, {
        zone_id: zoneIds.get("north"),
        job_id: String(getValue(burstB.id)),
        driver: "driver-9",
      }),
      client.callFunction(assignLabel, {
        zone_id: zoneIds.get("south"),
        job_id: String(getValue(onTime.id)),
        driver: "driver-10",
      }),
    ]);
    const north = await client.findById(ZONES, zoneIds.get("north") as string);
    const south = await client.findById(ZONES, zoneIds.get("south") as string);
    const northActive = getValue(north.active_jobs);
    const southActive = getValue(south.active_jobs);
    console.log(
      `Zone counters after the burst: north ${northActive}, south ${southActive}`,
    );
    if (northActive !== 3 || southActive !== 1) {
      throw new Error(
        `Expected north 3 and south 1, got north ${northActive} and south ${southActive}`,
      );
    }

    console.log("\n--- 6. Scheduled sweep reroutes the late job ---");
    const schedule = await client.createSchedule({
      name: `bp_sweep_${RUN_ID}`,
      function_label: sweepLabel,
      cron_expression: "0 * * * * *",
      enabled: true,
    });
    scheduleId = String(getValue(schedule.id));
    console.log(`Schedule created (every minute): ${scheduleId}`);

    const rerouted = nextMutation(
      (n) => n.event === "update" && n.recordIds.includes(lateId),
    );
    await client.callFunction(sweepLabel);
    const moved = await rerouted;
    const lateJob = await client.findById(JOBS, lateId);
    const lateStatus = getValue(lateJob.status);
    const lateDriver = getValue(lateJob.driver);
    console.log(
      `Sweep ran (${moved.event}). Late job is now ${lateStatus}, driver ${lateDriver}.`,
    );
    if (lateStatus !== "rerouted" || lateDriver !== "pool") {
      throw new Error(`Late job was not rerouted: ${JSON.stringify(lateJob)}`);
    }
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
    if (scheduleId)
      await attempt(() => client.deleteSchedule(scheduleId as string));
    for (const label of labels) {
      await attempt(() => client.deleteUserFunction(label));
    }
    if (ws && subscribed) ws.unsubscribe(JOBS);
    ws?.close();
    await attempt(() => client.deleteCollection(JOBS));
    await attempt(() => client.deleteCollection(ZONES));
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
