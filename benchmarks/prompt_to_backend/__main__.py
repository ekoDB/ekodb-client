"""Preview by default; live builds require two explicit operator opt-ins."""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from dataclasses import replace
from datetime import UTC, datetime
from pathlib import Path

from .credits import load_rates
from .drivers import (
    ARM_INSTRUCTIONS,
    BASELINE,
    COMMON_INSTRUCTIONS,
    REPO_ROOT,
    LiveBuildDriver,
    LiveSettings,
    LiveVerifyDriver,
    full_prompt,
)
from .runner import LlmPricing, RunConfig, _validate_config, run_benchmark
from .scenarios import load_scenarios
from .schema_check import assert_valid


def _constant(token):
    raise ValueError("configuration contains a non-standard JSON number")


def _progress(message):
    print(message, file=sys.stderr, flush=True)


def load_config(path: Path):
    data = json.loads(path.read_text(encoding="utf-8"), parse_constant=_constant)
    allowed = {
        "model",
        "ekodb_url",
        "ekodb_profile",
        "traditional_url",
        "workspace_root",
        "max_budget_usd",
        "timeout_seconds",
        "runs",
        "llm_pricing",
        "estimated_input_tokens_per_build",
        "estimated_output_tokens_per_build",
    }
    if not isinstance(data, dict) or set(data) - allowed:
        raise ValueError("configuration must be an object with supported fields only")
    pricing = LlmPricing(**data["llm_pricing"])
    runs = data.get("runs", 1)
    _validate_config(
        RunConfig(
            "preview", "preview", data["model"], runs, pricing, "fixture", "preview"
        )
    )
    settings = LiveSettings(
        **{
            key: value
            for key, value in data.items()
            if key in LiveSettings.__dataclass_fields__ and key != "workspace_root"
        },
        workspace_root=Path(data["workspace_root"]).expanduser(),
    )
    settings.validate()
    estimates = []
    for key in (
        "estimated_input_tokens_per_build",
        "estimated_output_tokens_per_build",
    ):
        value = data[key]
        if isinstance(value, bool) or not isinstance(value, int) or value < 0:
            raise ValueError("estimated token budgets must be non-negative integers")
        estimates.append(value)
    return settings, pricing, runs, estimates


def preview(settings, pricing, runs, estimates, scenarios):
    calls = len(scenarios) * 2 * runs
    return {
        "mode": "dry-run",
        "model": settings.model,
        "builds": calls,
        "estimated_input_tokens": calls * estimates[0],
        "estimated_output_tokens": calls * estimates[1],
        "estimated_usd": calls * pricing.cost(*estimates),
        "agent_budget_usd_total": calls * settings.max_budget_usd,
        "budget_note": "Estimates are assumptions, not measurements. Agent caps are checked after responses and may overshoot; configure a provider spending limit before authorizing.",
        "baseline": BASELINE,
        "arm_instructions": ARM_INSTRUCTIONS,
        "common_instructions": COMMON_INSTRUCTIONS,
        "prompts": {s.scenario_id: s.prompt for s in scenarios},
        "execution": "No process, network call, model call, deployment or artifact write occurs in dry-run mode.",
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--execute", action="store_true")
    parser.add_argument("--allow-paid-model-calls", action="store_true")
    parser.add_argument("--allow-live-writes", action="store_true")
    parser.add_argument(
        "--output", type=Path, default=REPO_ROOT / "benchmarks/prompt_to_backend.json"
    )
    args = parser.parse_args(argv)
    try:
        if args.dry_run and args.execute:
            raise ValueError("choose dry-run or execute")
        settings, pricing, runs, estimates = load_config(args.config)
        scenarios = tuple(replace(s, prompt=full_prompt(s)) for s in load_scenarios())
        rates = load_rates()
        if not args.execute:
            print(
                json.dumps(
                    preview(settings, pricing, runs, estimates, scenarios),
                    indent=2,
                    allow_nan=False,
                )
            )
            return 0
        if not args.allow_paid_model_calls or not args.allow_live_writes:
            raise ValueError(
                "execute requires --allow-paid-model-calls and --allow-live-writes"
            )
        build = LiveBuildDriver(settings, allow_paid=True, allow_live_writes=True)
        _progress("Preflight started")
        build.preflight()
        _progress("Preflight complete")
        config = RunConfig(
            build.ekodb_version,
            build.skills_version,
            settings.model,
            runs,
            pricing,
            "live",
            datetime.now(UTC).isoformat(),
            execution={
                "agent": str(build.agent_version),
                "baseline": BASELINE,
                "ekodb_instructions": ARM_INSTRUCTIONS["ekodb"],
                "traditional_instructions": ARM_INSTRUCTIONS["traditional"],
                "usage_source": "Claude Code provider result.usage, not model-generated text; cache input categories preserved per run.",
                "cost_basis": "All cached/uncached input normalized to the supplied input list price; output at supplied output price. Estimated spend equivalent, not an invoice.",
                "ordering": "Scenarios sorted by id; ekodb then traditional, each repeated runs times. No automatic build retries.",
                "timing": "Includes skill installation, build agent, seed and HTTP assertions; excludes one-time preflight and post-timing Compose shutdown.",
                "provisioning": "Operator supplies an empty disposable ekoDB instance and local Docker. Generated traditional services start inside the timed build. Existing Docker images may be cached; versions/images are operator environment inputs.",
            },
        )
        cleanup_error = None
        try:
            artifact = run_benchmark(
                scenarios,
                build,
                LiveVerifyDriver(build),
                config,
                rates,
                progress=_progress,
            )
        finally:
            try:
                build.cleanup()
            except Exception as exc:  # noqa: BLE001
                cleanup_error = type(exc).__name__
        if cleanup_error is not None:
            artifact["methodology"]["execution"][
                "cleanup_status"
            ] = f"registered Compose cleanup failed ({cleanup_error}); inspect the retained workspace"
        assert_valid(artifact)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(
            mode="w",
            encoding="utf-8",
            dir=args.output.parent,
            prefix=".prompt-to-backend-",
            delete=False,
        ) as handle:
            temporary = Path(handle.name)
            json.dump(artifact, handle, indent=2, allow_nan=False)
            handle.write("\n")
        temporary.replace(args.output)
        print(f"Wrote schema-validated live artifact: {args.output}")
        return (
            1
            if cleanup_error is not None
            or any(
                r["status"] != "ok"
                for s in artifact["scenarios"]
                for a in s["arms"].values()
                for r in a["runs"]
            )
            else 0
        )
    except (
        OSError,
        ValueError,
        TypeError,
        KeyError,
        PermissionError,
        RuntimeError,
    ) as exc:
        detail = (
            str(exc)
            if type(exc) in (ValueError, RuntimeError, PermissionError)
            else type(exc).__name__
        )
        parser.exit(2, f"benchmark refused or failed: {detail}\n")


if __name__ == "__main__":
    raise SystemExit(main())
