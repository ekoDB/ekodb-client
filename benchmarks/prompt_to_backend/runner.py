"""Run every scenario against both arms and assemble the versioned artifact.

``run_benchmark`` is the library entry point. It takes its drivers, rates and
clock as arguments, so the same code runs against a live backend in Slice 2
and against fixture drivers in CI. Every artifact is validated against
schema/prompt_to_backend.schema.json before it is returned.

Failure handling: a run that raises is recorded with status ``error`` and its
message, and it is excluded from every average and median. It is never
counted as a pass or given zero cost. An arm with no successful run has a null
summary, and the scenario comparison is null.
"""

from __future__ import annotations

import math
import time
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from statistics import mean, median
from typing import Any

from .credits import PlatformRate, RateTable, credits_saved
from .drivers import ARMS, BuildDriver, BuildOutcome, VerifyDriver
from .scenarios import Scenario
from .schema_check import assert_valid

ARTIFACT_SCHEMA_VERSION = "1.1"
CREDITS_FORMULA = (
    "credits_saved[P] = (mean_usd[traditional] - mean_usd[ekodb]) / usd_per_unit[P]"
)
TOKENS_FORMULA = (
    "tokens_saved_avg = mean(input_tokens + output_tokens)[traditional]"
    " - mean(input_tokens + output_tokens)[ekodb]"
)
EVIDENCE_LEVELS = ("live", "fixture")


@dataclass(frozen=True)
class LlmPricing:
    """Model prices per million tokens, supplied by the operator and recorded in the artifact."""

    input_usd_per_mtok: float
    output_usd_per_mtok: float

    def cost(self, input_tokens: int, output_tokens: int) -> float:
        return (
            input_tokens * self.input_usd_per_mtok
            + output_tokens * self.output_usd_per_mtok
        ) / 1_000_000


@dataclass(frozen=True)
class RunConfig:
    ekodb_version: str
    skills_version: str
    model: str
    runs: int
    pricing: LlmPricing
    evidence: str
    generated_at: str
    execution: Mapping[str, str] | None = None


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def _validate_config(config: RunConfig) -> None:
    for name in ("ekodb_version", "skills_version", "model", "generated_at"):
        value = getattr(config, name)
        _require(
            isinstance(value, str) and value.strip(),
            f"{name} must be a non-empty string",
        )
    _require(
        isinstance(config.runs, int)
        and not isinstance(config.runs, bool)
        and config.runs >= 1,
        "runs must be an integer of at least 1",
    )
    _require(
        config.evidence in EVIDENCE_LEVELS, f"evidence must be one of {EVIDENCE_LEVELS}"
    )
    for name in ("input_usd_per_mtok", "output_usd_per_mtok"):
        price = getattr(config.pricing, name)
        _require(
            isinstance(price, (int, float))
            and not isinstance(price, bool)
            and math.isfinite(price)
            and price >= 0,
            f"{name} must be a finite non-negative number",
        )


def _check_outcome(outcome: BuildOutcome) -> None:
    for name in ("input_tokens", "output_tokens"):
        value = getattr(outcome, name)
        _require(
            isinstance(value, int) and not isinstance(value, bool) and value >= 0,
            f"{name} must be a non-negative integer",
        )


def _run_once(
    scenario: Scenario,
    arm: str,
    index: int,
    build: BuildDriver,
    verify: VerifyDriver,
    pricing: LlmPricing,
    clock: Callable[[], float],
) -> dict[str, Any]:
    started = clock()
    built: BuildOutcome | None = None
    try:
        outcome = build.build(scenario, arm)
        _check_outcome(outcome)
        built = outcome
        if outcome.error is not None:
            raise RuntimeError(outcome.error)
        verdicts = verify.verify(scenario, arm)
        passed = sum(
            1
            for assertion in scenario.assertions
            if verdicts.get(assertion.assertion_id) is True
        )
    # Per-run failure isolation: any driver error is recorded as an error run, never a pass.
    except Exception as exc:  # noqa: BLE001
        # Spend the build already incurred stays on the failed run, so the artifact
        # still accounts for it. Failed runs remain out of every average.
        result = {
            "run_index": index,
            "status": "error",
            "input_tokens": built.input_tokens if built is not None else None,
            "output_tokens": built.output_tokens if built is not None else None,
            "usd_cost": (
                pricing.cost(built.input_tokens, built.output_tokens)
                if built is not None
                else None
            ),
            "wall_clock_seconds": None,
            "assertions_passed": None,
            "assertions_total": len(scenario.assertions),
            "error": f"{type(exc).__name__}: {exc}",
            "build_prompt": built.prompt if built is not None else None,
            "usage_metadata": built.usage_metadata if built is not None else None,
            "assertion_results": None,
        }
    else:
        elapsed = clock() - started
        verified = passed == len(scenario.assertions)
        result = {
            "run_index": index,
            "status": "ok" if verified else "error",
            "input_tokens": outcome.input_tokens,
            "output_tokens": outcome.output_tokens,
            "usd_cost": pricing.cost(outcome.input_tokens, outcome.output_tokens),
            "wall_clock_seconds": elapsed,
            "assertions_passed": passed,
            "assertions_total": len(scenario.assertions),
            "error": None if verified else "verification assertions failed",
            "build_prompt": outcome.prompt,
            "usage_metadata": outcome.usage_metadata,
            "assertion_results": {
                assertion.assertion_id: verdicts.get(assertion.assertion_id) is True
                for assertion in scenario.assertions
            },
        }

    # Resource teardown happens after the measured build/verification interval.
    finish = getattr(build, "finish_run", None)
    if finish is not None:
        try:
            finish()
        except Exception as exc:  # noqa: BLE001
            result["status"] = "error"
            previous = result["error"] + "; " if result["error"] else ""
            result["error"] = (
                previous + f"registered cleanup failed ({type(exc).__name__})"
            )
    return result


def _summarise(runs: Sequence[dict[str, Any]]) -> dict[str, Any] | None:
    ok = [run for run in runs if run["status"] == "ok"]
    if not ok:
        return None
    return {
        "runs_total": len(runs),
        "runs_ok": len(ok),
        "avg_input_tokens": mean(run["input_tokens"] for run in ok),
        "avg_output_tokens": mean(run["output_tokens"] for run in ok),
        "avg_usd_cost": mean(run["usd_cost"] for run in ok),
        "median_wall_clock_seconds": median(run["wall_clock_seconds"] for run in ok),
        "assertions_passed": sum(run["assertions_passed"] for run in ok),
        "assertions_total": sum(run["assertions_total"] for run in ok),
    }


def _comparison(
    ekodb: dict[str, Any] | None,
    traditional: dict[str, Any] | None,
    platforms: Sequence[PlatformRate],
) -> dict[str, Any] | None:
    if ekodb is None or traditional is None:
        return None
    tokens_saved = (
        traditional["avg_input_tokens"] + traditional["avg_output_tokens"]
    ) - (ekodb["avg_input_tokens"] + ekodb["avg_output_tokens"])
    usd_saved = traditional["avg_usd_cost"] - ekodb["avg_usd_cost"]
    return {
        "tokens_saved_avg": tokens_saved,
        "usd_saved_avg": usd_saved,
        "credits_saved": {
            platform.platform_id: {
                "unit_label": platform.unit_label,
                "value": credits_saved(usd_saved, platform),
            }
            for platform in platforms
        },
    }


def run_benchmark(
    scenarios: Sequence[Scenario],
    build: BuildDriver,
    verify: VerifyDriver,
    config: RunConfig,
    rates: RateTable,
    clock: Callable[[], float] = time.perf_counter,
    progress: Callable[[str], None] | None = None,
) -> dict[str, Any]:
    """Run every scenario on both arms and return the validated artifact."""
    _validate_config(config)
    _require(len(scenarios) > 0, "at least one scenario is required")
    scenario_entries: list[dict[str, Any]] = []
    total = len(scenarios) * len(ARMS) * config.runs
    completed = 0
    for scenario in scenarios:
        arms: dict[str, Any] = {}
        for arm in ARMS:
            runs = []
            for index in range(config.runs):
                label = f"[{completed + 1}/{total}] {scenario.scenario_id} ({arm}) run {index + 1}/{config.runs}"
                if progress is not None:
                    progress(label + " started")
                started = time.perf_counter()
                result = _run_once(
                    scenario, arm, index, build, verify, config.pricing, clock
                )
                runs.append(result)
                completed += 1
                if progress is not None:
                    elapsed = result["wall_clock_seconds"]
                    if elapsed is None:
                        elapsed = time.perf_counter() - started
                    cost = result["usd_cost"]
                    usd = "unknown" if cost is None else f"{cost:.6f}"
                    passed = result["assertions_passed"]
                    assertions = "unknown" if passed is None else str(passed)
                    progress(
                        f"{label} status={result['status']} assertions={assertions}/{result['assertions_total']} elapsed={elapsed:.1f}s USD={usd}"
                    )
            arms[arm] = {"runs": runs, "summary": _summarise(runs)}
        scenario_entries.append(
            {
                "id": scenario.scenario_id,
                "title": scenario.title,
                "prompt": scenario.prompt,
                "assertions_total": len(scenario.assertions),
                "arms": arms,
                "comparison": _comparison(
                    arms["ekodb"]["summary"],
                    arms["traditional"]["summary"],
                    rates.platforms,
                ),
            }
        )
    artifact: dict[str, Any] = {
        "schema_version": ARTIFACT_SCHEMA_VERSION,
        "generated_at": config.generated_at,
        "evidence": config.evidence,
        "ekodb_version": config.ekodb_version,
        "skills_version": config.skills_version,
        "model": config.model,
        "llm_pricing": {
            "input_usd_per_mtok": config.pricing.input_usd_per_mtok,
            "output_usd_per_mtok": config.pricing.output_usd_per_mtok,
        },
        "rates": {
            "as_of": rates.as_of,
            "platforms": {
                platform.platform_id: {
                    "display_name": platform.display_name,
                    "unit_label": platform.unit_label,
                    "usd_per_unit": platform.usd_per_unit,
                }
                for platform in rates.platforms
            },
        },
        "methodology": {
            "credits_formula": CREDITS_FORMULA,
            "tokens_saved_formula": TOKENS_FORMULA,
        },
        "scenarios": scenario_entries,
    }
    if config.execution is not None:
        artifact["methodology"]["execution"] = dict(config.execution)
    assert_valid(artifact)
    return artifact
