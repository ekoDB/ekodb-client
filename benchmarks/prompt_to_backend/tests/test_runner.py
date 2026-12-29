"""Runner behaviour, with scripted drivers and a fake clock. No model or database is called."""

from __future__ import annotations

import copy
import unittest

from benchmarks.prompt_to_backend.credits import RATES_PATH, RateTable, load_rates
from benchmarks.prompt_to_backend.drivers import BuildOutcome
from benchmarks.prompt_to_backend.runner import LlmPricing, RunConfig, run_benchmark
from benchmarks.prompt_to_backend.scenarios import Scenario, parse_scenario
from benchmarks.prompt_to_backend.schema_check import validate
from benchmarks.prompt_to_backend.tests.fixtures import (
    ScriptedBuild,
    ScriptedVerify,
    StepClock,
)

# $3 per million input tokens and $15 per million output tokens, so the per-run
# costs below are easy to check by hand.
PRICING = LlmPricing(input_usd_per_mtok=3.0, output_usd_per_mtok=15.0)


def _config(**overrides: object) -> RunConfig:
    values: dict[str, object] = {
        "ekodb_version": "0.0.0-test",
        "skills_version": "0.0.0-test",
        "model": "test-model",
        "runs": 2,
        "pricing": PRICING,
        "evidence": "fixture",
        "generated_at": "2026-12-10T00:00:00Z",
    }
    values.update(overrides)
    return RunConfig(**values)  # type: ignore[arg-type]


def _scenario(scenario_id: str = "sample", assertion_count: int = 2) -> Scenario:
    data = {
        "id": scenario_id,
        "title": "Sample",
        "prompt": "Build it.",
        "assertions": [
            {"id": f"check_{index}", "description": f"Check {index}."}
            for index in range(assertion_count)
        ],
    }
    return parse_scenario(data, f"{scenario_id}.json")


def _rates() -> RateTable:
    return load_rates(RATES_PATH)


def _all_pass(scenario: Scenario) -> dict[str, bool]:
    return {assertion.assertion_id: True for assertion in scenario.assertions}


class RunnerHappyPathTest(unittest.TestCase):
    def setUp(self) -> None:
        self.scenario = _scenario()
        self.build = ScriptedBuild(
            {
                ("sample", "ekodb"): [BuildOutcome(100, 50), BuildOutcome(100, 50)],
                ("sample", "traditional"): [
                    BuildOutcome(1000, 500),
                    BuildOutcome(1000, 500),
                ],
            }
        )
        self.verify = ScriptedVerify(
            {
                ("sample", "ekodb"): [
                    _all_pass(self.scenario),
                    _all_pass(self.scenario),
                ],
                ("sample", "traditional"): [
                    _all_pass(self.scenario),
                    _all_pass(self.scenario),
                ],
            }
        )
        self.clock = StepClock(step=1.5)
        self.artifact = run_benchmark(
            [self.scenario],
            self.build,
            self.verify,
            _config(),
            _rates(),
            clock=self.clock,
        )
        self.entry = self.artifact["scenarios"][0]

    def test_artifact_is_stamped_and_schema_valid(self) -> None:
        self.assertEqual(validate(self.artifact), [])
        self.assertEqual(self.artifact["ekodb_version"], "0.0.0-test")
        self.assertEqual(self.artifact["skills_version"], "0.0.0-test")
        self.assertEqual(self.artifact["model"], "test-model")
        self.assertEqual(self.artifact["evidence"], "fixture")

    def test_every_arm_runs_the_configured_number_of_times(self) -> None:
        self.assertEqual(len(self.entry["arms"]["ekodb"]["runs"]), 2)
        self.assertEqual(len(self.entry["arms"]["traditional"]["runs"]), 2)
        self.assertEqual(len(self.build.calls), 4)

    def test_run_cost_is_computed_from_the_token_prices(self) -> None:
        ekodb_run = self.entry["arms"]["ekodb"]["runs"][0]
        # (100 * $3 + 50 * $15) / 1,000,000
        self.assertAlmostEqual(ekodb_run["usd_cost"], 0.00105)
        traditional_summary = self.entry["arms"]["traditional"]["summary"]
        # (1000 * $3 + 500 * $15) / 1,000,000
        self.assertAlmostEqual(traditional_summary["avg_usd_cost"], 0.0105)

    def test_summary_averages_and_median(self) -> None:
        summary = self.entry["arms"]["ekodb"]["summary"]
        self.assertEqual(summary["runs_total"], 2)
        self.assertEqual(summary["runs_ok"], 2)
        self.assertAlmostEqual(summary["avg_input_tokens"], 100.0)
        self.assertAlmostEqual(summary["avg_output_tokens"], 50.0)
        self.assertAlmostEqual(summary["median_wall_clock_seconds"], 1.5)

    def test_assertions_are_counted_across_successful_runs(self) -> None:
        summary = self.entry["arms"]["ekodb"]["summary"]
        self.assertEqual(summary["assertions_passed"], 4)
        self.assertEqual(summary["assertions_total"], 4)

    def test_comparison_gives_tokens_and_dollars_saved_and_credits_per_platform(
        self,
    ) -> None:
        comparison = self.entry["comparison"]
        self.assertAlmostEqual(comparison["tokens_saved_avg"], 1350.0)
        self.assertAlmostEqual(comparison["usd_saved_avg"], 0.0105 - 0.00105)
        credits = comparison["credits_saved"]
        self.assertEqual(sorted(credits), ["bolt", "cursor", "lovable"])
        self.assertAlmostEqual(credits["lovable"]["value"], (0.0105 - 0.00105) / 0.25)
        self.assertAlmostEqual(credits["cursor"]["value"], 0.0105 - 0.00105)
        self.assertEqual(credits["lovable"]["unit_label"], "credit")

    def test_clock_is_read_twice_per_run(self) -> None:
        self.assertEqual(self.clock.calls, 2 * 2 * 2)

    def test_rates_are_recorded_in_the_artifact(self) -> None:
        self.assertEqual(self.artifact["rates"]["as_of"], "2026-12-29")
        self.assertAlmostEqual(
            self.artifact["rates"]["platforms"]["lovable"]["usd_per_unit"], 0.25
        )


class RunnerFailureHandlingTest(unittest.TestCase):
    def test_a_raising_build_is_recorded_as_an_error_and_excluded_from_averages(
        self,
    ) -> None:
        scenario = _scenario()
        build = ScriptedBuild(
            {
                ("sample", "ekodb"): [
                    BuildOutcome(100, 50),
                    RuntimeError("model timed out"),
                ],
                ("sample", "traditional"): [BuildOutcome(10, 5), BuildOutcome(10, 5)],
            }
        )
        verify = ScriptedVerify(
            {
                ("sample", "ekodb"): [_all_pass(scenario)],
                ("sample", "traditional"): [_all_pass(scenario), _all_pass(scenario)],
            }
        )
        artifact = run_benchmark(
            [scenario], build, verify, _config(), _rates(), clock=StepClock()
        )
        ekodb = artifact["scenarios"][0]["arms"]["ekodb"]
        failed = ekodb["runs"][1]
        self.assertEqual(failed["status"], "error")
        self.assertIsNone(failed["usd_cost"])
        self.assertIsNone(failed["assertions_passed"])
        self.assertIn("model timed out", failed["error"])
        self.assertEqual(ekodb["summary"]["runs_ok"], 1)
        self.assertEqual(ekodb["summary"]["runs_total"], 2)
        self.assertEqual(ekodb["summary"]["assertions_total"], 2)
        self.assertEqual(validate(artifact), [])

    def test_an_arm_with_no_successful_run_has_null_summary_and_comparison(
        self,
    ) -> None:
        scenario = _scenario()
        build = ScriptedBuild(
            {
                ("sample", "ekodb"): [RuntimeError("a"), RuntimeError("b")],
                ("sample", "traditional"): [BuildOutcome(10, 5), BuildOutcome(10, 5)],
            }
        )
        verify = ScriptedVerify(
            {("sample", "traditional"): [_all_pass(scenario), _all_pass(scenario)]}
        )
        artifact = run_benchmark(
            [scenario], build, verify, _config(), _rates(), clock=StepClock()
        )
        entry = artifact["scenarios"][0]
        self.assertIsNone(entry["arms"]["ekodb"]["summary"])
        self.assertIsNone(entry["comparison"])
        self.assertEqual(validate(artifact), [])

    def test_an_assertion_missing_from_the_verdict_counts_as_failed(self) -> None:
        scenario = _scenario(assertion_count=3)
        build = ScriptedBuild(
            {
                ("sample", "ekodb"): [BuildOutcome(1, 1)],
                ("sample", "traditional"): [BuildOutcome(1, 1)],
            }
        )
        verify = ScriptedVerify(
            {
                ("sample", "ekodb"): [{"check_0": True, "check_1": False}],
                ("sample", "traditional"): [_all_pass(scenario)],
            }
        )
        artifact = run_benchmark(
            [scenario], build, verify, _config(runs=1), _rates(), clock=StepClock()
        )
        run = artifact["scenarios"][0]["arms"]["ekodb"]["runs"][0]
        self.assertEqual(run["assertions_passed"], 1)
        self.assertEqual(run["assertions_total"], 3)
        self.assertEqual(run["status"], "error")
        self.assertIsNone(artifact["scenarios"][0]["arms"]["ekodb"]["summary"])
        self.assertIsNone(artifact["scenarios"][0]["comparison"])
        self.assertIsNotNone(run["usd_cost"])

    def test_negative_token_counts_are_an_error_not_a_negative_cost(self) -> None:
        scenario = _scenario()
        build = ScriptedBuild(
            {
                ("sample", "ekodb"): [BuildOutcome(-5, 1)],
                ("sample", "traditional"): [BuildOutcome(1, 1)],
            }
        )
        verify = ScriptedVerify(
            {
                ("sample", "ekodb"): [_all_pass(scenario)],
                ("sample", "traditional"): [_all_pass(scenario)],
            }
        )
        artifact = run_benchmark(
            [scenario], build, verify, _config(runs=1), _rates(), clock=StepClock()
        )
        run = artifact["scenarios"][0]["arms"]["ekodb"]["runs"][0]
        self.assertEqual(run["status"], "error")
        self.assertIsNone(run["usd_cost"])


class RunnerConfigTest(unittest.TestCase):
    def _run(self, config: RunConfig, scenarios=None) -> None:
        scenario = _scenario()
        build = ScriptedBuild({})
        verify = ScriptedVerify({})
        run_benchmark(
            scenarios if scenarios is not None else [scenario],
            build,
            verify,
            config,
            _rates(),
            clock=StepClock(),
        )

    def test_rejects_invalid_run_counts(self) -> None:
        for runs in (0, -1, True, 1.5):
            with self.subTest(runs=runs), self.assertRaises(ValueError):
                self._run(_config(runs=runs))

    def test_rejects_unknown_evidence_levels(self) -> None:
        with self.assertRaises(ValueError):
            self._run(_config(evidence="production"))

    def test_rejects_blank_version_and_model_strings(self) -> None:
        for field in ("ekodb_version", "skills_version", "model", "generated_at"):
            with self.subTest(field=field), self.assertRaises(ValueError):
                self._run(_config(**{field: "  "}))

    def test_rejects_boolean_and_non_numeric_prices_before_drivers(self) -> None:
        for price in (True, False, "1", None):
            for name in ("input_usd_per_mtok", "output_usd_per_mtok"):
                with self.subTest(price=price, name=name):
                    values = {"input_usd_per_mtok": 1, "output_usd_per_mtok": 1}
                    values[name] = price
                    build = ScriptedBuild({})
                    verify = ScriptedVerify({})
                    with self.assertRaises(ValueError):
                        run_benchmark(
                            [_scenario()],
                            build,
                            verify,
                            _config(pricing=LlmPricing(**values)),
                            _rates(),
                        )
                    self.assertEqual(build.calls, [])

    def test_rejects_negative_prices(self) -> None:
        with self.assertRaises(ValueError):
            self._run(
                _config(
                    pricing=LlmPricing(input_usd_per_mtok=-1, output_usd_per_mtok=1)
                )
            )

    def test_rejects_an_empty_scenario_list(self) -> None:
        with self.assertRaises(ValueError):
            self._run(_config(), scenarios=[])


class RunnerDoesNotMutateInputsTest(unittest.TestCase):
    def test_scenarios_and_rates_are_unchanged_after_a_run(self) -> None:
        scenario = _scenario()
        rates = _rates()
        before = copy.deepcopy(scenario)
        build = ScriptedBuild(
            {
                ("sample", "ekodb"): [BuildOutcome(1, 1)],
                ("sample", "traditional"): [BuildOutcome(2, 2)],
            }
        )
        verify = ScriptedVerify(
            {
                ("sample", "ekodb"): [_all_pass(scenario)],
                ("sample", "traditional"): [_all_pass(scenario)],
            }
        )
        run_benchmark(
            [scenario], build, verify, _config(runs=1), rates, clock=StepClock()
        )
        self.assertEqual(scenario, before)
        self.assertEqual(rates, _rates())


if __name__ == "__main__":
    unittest.main()
