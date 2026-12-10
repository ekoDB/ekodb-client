"""Regression tests for the substitute review round on the Slice 1 PR.

Each class reproduces one defect the round found and asserts the corrected
behaviour. No model or database is called.
"""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path
from typing import Any

from benchmarks.prompt_to_backend.credits import RATES_PATH, RateError, load_rates
from benchmarks.prompt_to_backend.drivers import BuildOutcome
from benchmarks.prompt_to_backend.runner import (
    LlmPricing,
    RunConfig,
    _run_once,
    run_benchmark,
)
from benchmarks.prompt_to_backend.scenarios import parse_scenario
from benchmarks.prompt_to_backend.schema_check import (
    SchemaError,
    load_schema,
    validate,
)
from benchmarks.prompt_to_backend.tests.fixtures import (
    ScriptedBuild,
    ScriptedVerify,
    StepClock,
)

PRICING = LlmPricing(input_usd_per_mtok=3.0, output_usd_per_mtok=15.0)


def _scenario() -> Any:
    return parse_scenario(
        {
            "id": "sample",
            "title": "Sample",
            "prompt": "Build it.",
            "assertions": [{"id": "check_0", "description": "Check 0."}],
        },
        "sample.json",
    )


def _config(**overrides: object) -> RunConfig:
    values: dict[str, object] = {
        "ekodb_version": "0.0.0-test",
        "skills_version": "0.0.0-test",
        "model": "test-model",
        "runs": 1,
        "pricing": PRICING,
        "evidence": "fixture",
        "generated_at": "2026-12-10T00:00:00Z",
    }
    values.update(overrides)
    return RunConfig(**values)  # type: ignore[arg-type]


class RefBesideSiblingKeywordsTest(unittest.TestCase):
    def test_a_ref_with_a_sibling_keyword_is_rejected(self) -> None:
        schema = {
            "$defs": {"positive": {"type": "integer"}},
            "$ref": "#/$defs/positive",
            "minimum": 1,
        }
        with self.assertRaises(SchemaError):
            validate(0, schema)

    def test_a_bare_ref_still_validates(self) -> None:
        schema = {
            "$defs": {"positive": {"type": "integer", "minimum": 1}},
            "$ref": "#/$defs/positive",
        }
        self.assertEqual(validate(5, schema), [])
        self.assertNotEqual(validate(0, schema), [])


class NonFiniteNumbersTest(unittest.TestCase):
    def test_a_rates_file_with_bare_infinity_is_rejected(self) -> None:
        data = json.loads(RATES_PATH.read_text(encoding="utf-8"))
        self.assertTrue(_set_first_usd_per_unit(data, float("inf")))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "rates.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            with self.assertRaises(RateError):
                load_rates(path)

    def test_a_non_finite_price_is_refused_before_any_run(self) -> None:
        config = _config(
            pricing=LlmPricing(
                input_usd_per_mtok=float("inf"), output_usd_per_mtok=15.0
            )
        )
        with self.assertRaises(ValueError):
            run_benchmark(
                [_scenario()],
                ScriptedBuild({}),
                ScriptedVerify({}),
                config,
                load_rates(RATES_PATH),
                clock=StepClock(),
            )


class FailedRunSpendTest(unittest.TestCase):
    def test_a_verify_failure_keeps_the_spend_the_build_incurred(self) -> None:
        scenario = _scenario()
        build = ScriptedBuild({("sample", "ekodb"): [BuildOutcome(5000, 2000)]})
        run = _run_once(
            scenario, "ekodb", 0, build, _RaisingVerify(), PRICING, StepClock()
        )
        self.assertEqual(run["status"], "error")
        self.assertEqual(run["input_tokens"], 5000)
        self.assertEqual(run["output_tokens"], 2000)
        # 5000 input at $3/M plus 2000 output at $15/M.
        self.assertAlmostEqual(run["usd_cost"], 0.045, places=9)
        self.assertIn("verifier down", run["error"])

    def test_a_build_failure_records_no_spend(self) -> None:
        scenario = _scenario()
        build = ScriptedBuild({("sample", "ekodb"): [RuntimeError("build failed")]})
        run = _run_once(
            scenario, "ekodb", 0, build, _RaisingVerify(), PRICING, StepClock()
        )
        self.assertEqual(run["status"], "error")
        self.assertIsNone(run["input_tokens"])
        self.assertIsNone(run["output_tokens"])
        self.assertIsNone(run["usd_cost"])


class NonFiniteSchemaBoundTest(unittest.TestCase):
    def test_a_schema_file_with_a_nan_bound_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "schema.json"
            path.write_text(
                json.dumps({"type": "number", "minimum": float("nan")}),
                encoding="utf-8",
            )
            with self.assertRaises(SchemaError):
                load_schema(path)


class InvalidBuildOutcomeTest(unittest.TestCase):
    def test_an_invalid_build_outcome_records_no_spend(self) -> None:
        scenario = _scenario()
        build = ScriptedBuild({("sample", "ekodb"): [BuildOutcome(-1, 2000)]})
        run = _run_once(
            scenario, "ekodb", 0, build, _RaisingVerify(), PRICING, StepClock()
        )
        self.assertEqual(run["status"], "error")
        self.assertIsNone(run["input_tokens"])
        self.assertIsNone(run["output_tokens"])
        self.assertIsNone(run["usd_cost"])


class _RaisingVerify:
    def verify(self, scenario: Any, arm: str) -> dict[str, bool]:
        raise RuntimeError("verifier down")


def _set_first_usd_per_unit(node: Any, value: float) -> bool:
    if isinstance(node, dict):
        if "usd_per_unit" in node:
            node["usd_per_unit"] = value
            return True
        return any(_set_first_usd_per_unit(child, value) for child in node.values())
    if isinstance(node, list):
        return any(_set_first_usd_per_unit(child, value) for child in node)
    return False


if __name__ == "__main__":
    unittest.main()
