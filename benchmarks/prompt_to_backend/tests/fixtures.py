"""Scripted drivers and a fake clock for the runner tests.

These never call a model or a database. Each script is consumed in order, so a
test that under-supplies a script fails loudly as an error run rather than
silently reusing a value.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence

from benchmarks.prompt_to_backend.drivers import BuildOutcome
from benchmarks.prompt_to_backend.scenarios import Scenario


class ScriptedBuild:
    """Replays a build script per (scenario id, arm). An Exception entry is raised."""

    def __init__(
        self, script: Mapping[tuple[str, str], Sequence[BuildOutcome | Exception]]
    ):
        self._script = {key: list(steps) for key, steps in script.items()}
        self.calls: list[tuple[str, str]] = []

    def build(self, scenario: Scenario, arm: str) -> BuildOutcome:
        key = (scenario.scenario_id, arm)
        self.calls.append(key)
        step = self._script[key].pop(0)
        if isinstance(step, Exception):
            raise step
        return step


class ScriptedVerify:
    """Replays a verdict map per (scenario id, arm)."""

    def __init__(self, script: Mapping[tuple[str, str], Sequence[Mapping[str, bool]]]):
        self._script = {key: list(steps) for key, steps in script.items()}

    def verify(self, scenario: Scenario, arm: str) -> Mapping[str, bool]:
        return self._script[(scenario.scenario_id, arm)].pop(0)


class StepClock:
    """Advances by a fixed step on every call, so each run's elapsed time is the step."""

    def __init__(self, step: float = 1.5):
        self._step = step
        self._now = 0.0
        self.calls = 0

    def __call__(self) -> float:
        self.calls += 1
        self._now += self._step
        return self._now
