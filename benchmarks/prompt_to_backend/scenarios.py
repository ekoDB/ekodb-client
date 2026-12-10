"""Load and validate the starter prompt scenarios."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

SCENARIO_DIR = Path(__file__).resolve().parent / "scenarios"


class ScenarioError(ValueError):
    """Raised when a scenario file is malformed."""


@dataclass(frozen=True)
class Assertion:
    assertion_id: str
    description: str


@dataclass(frozen=True)
class Scenario:
    scenario_id: str
    title: str
    prompt: str
    assertions: tuple[Assertion, ...]


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise ScenarioError(message)


def _non_empty_str(data: dict[str, Any], key: str, source: str) -> str:
    value = data.get(key)
    _require(
        isinstance(value, str) and value.strip(),
        f"{source}: {key} must be a non-empty string",
    )
    return value


def parse_scenario(data: Any, source: str) -> Scenario:
    _require(isinstance(data, dict), f"{source}: scenario must be a JSON object")
    scenario_id = _non_empty_str(data, "id", source)
    title = _non_empty_str(data, "title", source)
    prompt = _non_empty_str(data, "prompt", source)
    raw = data.get("assertions")
    _require(
        isinstance(raw, list) and raw, f"{source}: assertions must be a non-empty list"
    )
    assertions: list[Assertion] = []
    seen: set[str] = set()
    for entry in raw:
        _require(isinstance(entry, dict), f"{source}: each assertion must be an object")
        assertion_id = _non_empty_str(entry, "id", source)
        description = _non_empty_str(entry, "description", source)
        _require(
            assertion_id not in seen,
            f"{source}: duplicate assertion id {assertion_id!r}",
        )
        seen.add(assertion_id)
        assertions.append(Assertion(assertion_id=assertion_id, description=description))
    return Scenario(
        scenario_id=scenario_id,
        title=title,
        prompt=prompt,
        assertions=tuple(assertions),
    )


def load_scenarios(directory: Path = SCENARIO_DIR) -> tuple[Scenario, ...]:
    """Load every scenario file, sorted by id. The file stem must equal the id."""
    paths = sorted(directory.glob("*.json"))
    _require(paths, f"no scenario files in {directory}")
    scenarios: list[Scenario] = []
    for path in paths:
        source = path.name
        data = json.loads(path.read_text(encoding="utf-8"))
        scenario = parse_scenario(data, source)
        _require(
            scenario.scenario_id == path.stem,
            f"{source}: id {scenario.scenario_id!r} must match the file name",
        )
        scenarios.append(scenario)
    ids = [scenario.scenario_id for scenario in scenarios]
    _require(len(ids) == len(set(ids)), "duplicate scenario ids")
    return tuple(scenarios)
