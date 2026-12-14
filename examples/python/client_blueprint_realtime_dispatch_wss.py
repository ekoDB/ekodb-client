#!/usr/bin/env python3
"""
Realtime dispatch blueprint (Python)

Business problem: a dispatch desk assigns jobs to drivers across zones. The
board must update live as jobs change over WebSocket, zone load must be
counted correctly when several dispatchers assign at once, and a job that
runs late must be moved back to the pool without someone watching a screen.

It replaces: Kafka (the change stream), Pusher (live board updates), Redis
(the zone counters) and Temporal (the scheduled reroute).

What it does, end to end:
  1. Creates two collections with strict schemas: jobs and zones.
  2. Saves a stored API function that assigns a job and increments the zone
     counter atomically, and a sweep function that reroutes late jobs.
  3. Subscribes to the jobs collection over WebSocket so the board receives
     every change as it happens.
  4. Assigns jobs, including a concurrent burst into one zone, and checks the
     counter against the number of assignments.
  5. Creates a schedule that runs the sweep every minute. This example runs
     the sweep once by hand instead of waiting for the next tick, then deletes
     the schedule.
  6. Removes everything it created.

Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
environment or in a .env file in examples/python):
  cd examples/python && python3 client_blueprint_realtime_dispatch_wss.py
"""

import asyncio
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
WS_URL = os.getenv("WS_BASE_URL", "ws://localhost:8080")
API_KEY = os.getenv("API_BASE_KEY", "a-test-api-key-from-ekodb-0123456789")

JOBS = "blueprint_dispatch_jobs_py"
ZONES = "blueprint_dispatch_zones_py"
LATE_AFTER_MINUTES = 30
LIVE_TIMEOUT_SECS = 10
RUN_ID = f"{os.getpid()}_{int(time.time() * 1000)}"


def job_schema():
    return (
        SchemaBuilder()
        .add_field("code", FieldTypeSchemaBuilder("String").required().unique())
        .add_field("zone", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "status",
            FieldTypeSchemaBuilder("String")
            .required()
            .enums(["queued", "assigned", "rerouted", "done"]),
        )
        .add_field("driver", FieldTypeSchemaBuilder("String").required())
        .add_field(
            "eta_minutes",
            FieldTypeSchemaBuilder("Integer").required().range(0, 1440),
        )
        .build()
    )


def zone_schema():
    return (
        SchemaBuilder()
        .add_field("zone", FieldTypeSchemaBuilder("String").required().unique())
        .add_field(
            "active_jobs",
            FieldTypeSchemaBuilder("Integer").required().range(0, 100000),
        )
        .add_field(
            "capacity",
            FieldTypeSchemaBuilder("Integer").required().range(0, 400),
        )
        .build()
    )


def assign_function(label):
    """Stored API function: assigns a job to a driver and bumps the zone counter.
    Both writes happen on the server, so concurrent assignments do not lose
    increments."""
    return {
        "label": label,
        "name": "Assign a job and count it in its zone",
        "parameters": {
            "zone_id": {"required": True},
            "job_id": {"required": True},
            "driver": {"required": True},
        },
        "functions": [
            Stage.increment(ZONES, "{{zone_id}}", "active_jobs", 1),
            Stage.update_by_id(
                JOBS,
                "{{job_id}}",
                {"status": "assigned", "driver": "{{driver}}"},
            ),
            Stage.return_response({"status": "assigned"}, 200),
        ],
    }


def sweep_function(label):
    """Stored API function, run on a schedule: moves every assigned job that is
    running late back to the pool. The update fires a mutation for each job, so
    the subscribed board sees the reroute live."""
    late_and_assigned = {
        "type": "Logical",
        "content": {
            "operator": "And",
            "expressions": [
                {
                    "type": "Condition",
                    "content": {
                        "field": "eta_minutes",
                        "operator": "Gt",
                        "value": LATE_AFTER_MINUTES,
                    },
                },
                {
                    "type": "Condition",
                    "content": {
                        "field": "status",
                        "operator": "Eq",
                        "value": "assigned",
                    },
                },
            ],
        },
    }
    return {
        "label": label,
        "name": "Reroute late assigned jobs to the pool",
        "parameters": {},
        "functions": [
            Stage.update(
                JOBS,
                late_and_assigned,
                {"status": "rerouted", "driver": "pool"},
            ),
            Stage.return_response({"status": "swept"}, 200),
        ],
    }


async def next_mutation(receiver, match):
    """Reads the subscription until a notification matches, or the wait times out.
    Notifications that do not match are read and skipped."""

    async def scan():
        while True:
            notification = await receiver.recv()
            if notification is None:
                raise RuntimeError(
                    "the subscription ended before the live update arrived"
                )
            if match(notification):
                return notification

    try:
        return await asyncio.wait_for(scan(), timeout=LIVE_TIMEOUT_SECS)
    except asyncio.TimeoutError as error:
        raise TimeoutError("timed out waiting for a live update") from error


async def attempt(errors, action, *args):
    """Run one cleanup step. A failure is recorded so the remaining steps still run."""
    try:
        await action(*args)
    except Exception as error:
        errors.append(error)


async def main():
    print("=== Realtime Dispatch Blueprint (Python) ===\n")

    client = Client.new(BASE_URL, API_KEY)

    assign_label = f"bp_assign_ts_{RUN_ID}"
    sweep_label = f"bp_sweep_ts_{RUN_ID}"
    labels = [assign_label, sweep_label]
    schedule_id = None
    ws = None
    receiver = None
    primary_error = None
    cleanup_errors = []

    try:
        print("--- 1. Collections with strict schemas ---")
        await client.create_collection(JOBS, job_schema())
        await client.create_collection(ZONES, zone_schema())
        zone_ids = {}
        for zone in ["north", "south"]:
            record = await client.insert(
                ZONES, {"zone": zone, "active_jobs": 0, "capacity": 100}
            )
            zone_ids[zone] = str(get_value(record["id"]))
        print("Zones ready: north, south.\n")

        print("--- 2. Subscribe to live job changes over WebSocket ---")
        ws = await client.websocket(WS_URL)
        receiver = await ws.subscribe(JOBS)
        print("Subscribed to the jobs collection.\n")

        print("--- 3. Save the assign and sweep functions ---")
        await client.save_user_function(assign_function(assign_label))
        await client.save_user_function(sweep_function(sweep_label))
        print("Saved assign and sweep functions.\n")

        print("--- 4. Assign jobs and watch the board update ---")
        late = await client.insert(
            JOBS,
            {
                "code": f"DL-{RUN_ID}-1",
                "zone": "north",
                "status": "queued",
                "driver": "unassigned",
                "eta_minutes": 45,
            },
        )
        on_time = await client.insert(
            JOBS,
            {
                "code": f"DL-{RUN_ID}-2",
                "zone": "south",
                "status": "queued",
                "driver": "unassigned",
                "eta_minutes": 10,
            },
        )
        late_id = str(get_value(late["id"]))
        # Match the update, not the insert that created the job.
        live_late = asyncio.create_task(
            next_mutation(
                receiver,
                lambda n: n["event"] == "update" and late_id in n["record_ids"],
            )
        )
        await client.call_function(
            assign_label,
            {"zone_id": zone_ids["north"], "job_id": late_id, "driver": "driver-7"},
        )
        update = await live_late
        print(f"Live update received for the late job ({update['event']}).")

        print("\n--- 5. Concurrent assignments keep the zone counter exact ---")
        burst_a = await client.insert(
            JOBS,
            {
                "code": f"DL-{RUN_ID}-3",
                "zone": "north",
                "status": "queued",
                "driver": "unassigned",
                "eta_minutes": 5,
            },
        )
        burst_b = await client.insert(
            JOBS,
            {
                "code": f"DL-{RUN_ID}-4",
                "zone": "north",
                "status": "queued",
                "driver": "unassigned",
                "eta_minutes": 8,
            },
        )
        await asyncio.gather(
            client.call_function(
                assign_label,
                {
                    "zone_id": zone_ids["north"],
                    "job_id": str(get_value(burst_a["id"])),
                    "driver": "driver-8",
                },
            ),
            client.call_function(
                assign_label,
                {
                    "zone_id": zone_ids["north"],
                    "job_id": str(get_value(burst_b["id"])),
                    "driver": "driver-9",
                },
            ),
            client.call_function(
                assign_label,
                {
                    "zone_id": zone_ids["south"],
                    "job_id": str(get_value(on_time["id"])),
                    "driver": "driver-10",
                },
            ),
        )
        north = await client.find_by_id(ZONES, zone_ids["north"])
        south = await client.find_by_id(ZONES, zone_ids["south"])
        north_active = get_value(north["active_jobs"])
        south_active = get_value(south["active_jobs"])
        print(
            f"Zone counters after the burst: north {north_active}, "
            f"south {south_active}"
        )
        if north_active != 3 or south_active != 1:
            raise RuntimeError(
                f"Expected north 3 and south 1, got north {north_active} "
                f"and south {south_active}"
            )

        print("\n--- 6. Scheduled sweep reroutes the late job ---")
        schedule = await client.create_schedule(
            {
                "name": f"bp_sweep_{RUN_ID}",
                "function_label": sweep_label,
                "cron_expression": "0 * * * * *",
                "enabled": True,
            }
        )
        schedule_id = str(get_value(schedule["id"]))
        print(f"Schedule created (every minute): {schedule_id}")

        rerouted = asyncio.create_task(
            next_mutation(
                receiver,
                lambda n: n["event"] == "update" and late_id in n["record_ids"],
            )
        )
        await client.call_function(sweep_label)
        moved = await rerouted
        late_job = await client.find_by_id(JOBS, late_id)
        late_status = get_value(late_job["status"])
        late_driver = get_value(late_job["driver"])
        print(
            f"Sweep ran ({moved['event']}). Late job is now {late_status}, "
            f"driver {late_driver}."
        )
        if late_status != "rerouted" or late_driver != "pool":
            raise RuntimeError(f"Late job was not rerouted: {late_job}")
    except Exception as error:
        primary_error = error
    finally:
        if schedule_id is not None:
            await attempt(cleanup_errors, client.delete_schedule, schedule_id)
        for label in labels:
            await attempt(cleanup_errors, client.delete_user_function, label)
        if ws is not None and receiver is not None:
            await attempt(cleanup_errors, ws.ws_unsubscribe, JOBS)
        if ws is not None:
            await attempt(cleanup_errors, ws.close)
        await attempt(cleanup_errors, client.delete_collection, JOBS)
        await attempt(cleanup_errors, client.delete_collection, ZONES)

    # A failed cleanup fails the run: leftover collections would skew the next run.
    if primary_error is not None:
        raise primary_error
    if cleanup_errors:
        raise cleanup_errors[0]

    print("\nBlueprint complete.")


if __name__ == "__main__":
    asyncio.run(main())
