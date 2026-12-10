"""Scenario loading and validation."""

from __future__ import annotations

import copy
import json
import tempfile
import unittest
from pathlib import Path

from benchmarks.prompt_to_backend.scenarios import (
    SCENARIO_DIR,
    ScenarioError,
    load_scenarios,
    parse_scenario,
)

_VALID = {
    "id": "sample",
    "title": "Sample",
    "prompt": "Build something.",
    "assertions": [
        {"id": "a_one", "description": "First."},
        {"id": "a_two", "description": "Second."},
    ],
}


class CommittedScenariosTest(unittest.TestCase):
    def test_four_starter_scenarios_load_in_id_order(self) -> None:
        scenarios = load_scenarios(SCENARIO_DIR)
        self.assertEqual(
            [scenario.scenario_id for scenario in scenarios],
            [
                "auth_billing_starter",
                "blog_cms",
                "multi_tenant_ai_saas",
                "shopping_cart",
            ],
        )

    def test_every_scenario_has_a_prompt_and_unique_assertions(self) -> None:
        for scenario in load_scenarios(SCENARIO_DIR):
            with self.subTest(scenario=scenario.scenario_id):
                self.assertTrue(scenario.prompt.strip())
                self.assertTrue(scenario.assertions)
                ids = [assertion.assertion_id for assertion in scenario.assertions]
                self.assertEqual(len(ids), len(set(ids)))


class ParseScenarioTest(unittest.TestCase):
    def test_parses_a_valid_scenario(self) -> None:
        scenario = parse_scenario(_VALID, "sample.json")
        self.assertEqual(scenario.scenario_id, "sample")
        self.assertEqual(
            [assertion.assertion_id for assertion in scenario.assertions],
            ["a_one", "a_two"],
        )

    def test_rejects_malformed_scenarios(self) -> None:
        cases = {
            "not an object": [],
            "missing prompt": lambda d: d.pop("prompt"),
            "blank title": lambda d: d.update(title="   "),
            "no assertions": lambda d: d.update(assertions=[]),
            "duplicate assertion id": lambda d: d["assertions"].append(
                {"id": "a_one", "description": "Dup."}
            ),
            "assertion without description": lambda d: d["assertions"][0].pop(
                "description"
            ),
        }
        for name, mutate in cases.items():
            with self.subTest(case=name):
                data = copy.deepcopy(_VALID)
                if callable(mutate):
                    mutate(data)
                else:
                    data = mutate
                with self.assertRaises(ScenarioError):
                    parse_scenario(data, "bad.json")


class LoadScenariosTest(unittest.TestCase):
    def test_file_stem_must_match_scenario_id(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "other.json").write_text(json.dumps(_VALID), encoding="utf-8")
            with self.assertRaises(ScenarioError):
                load_scenarios(Path(tmp))

    def test_empty_directory_is_an_error(self) -> None:
        with tempfile.TemporaryDirectory() as tmp, self.assertRaises(ScenarioError):
            load_scenarios(Path(tmp))


if __name__ == "__main__":
    unittest.main()
