"""Driver interfaces the runner calls. Implementations are injected.

The runner never talks to a model or a database itself. A build driver runs
one arm's prompt through the agent (the ``eko`` CLI or the MCP server) and
reports the token usage the model provider returned. A verify driver runs the
scenario's live assertions against the backend that was built and reports
which assertion ids passed.

Slice 1 ships only these interfaces and the tests' fixture drivers. The live
drivers are Slice 2, and CI never supplies one: CI cannot make paid model
calls or write to an ekoDB instance.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Protocol

from .scenarios import Scenario

ARMS = ("ekodb", "traditional")


@dataclass(frozen=True)
class BuildOutcome:
    """Token usage the model provider reported for one build of one arm."""

    input_tokens: int
    output_tokens: int


class BuildDriver(Protocol):
    def build(self, scenario: Scenario, arm: str) -> BuildOutcome:
        """Build the backend for ``scenario`` using the named arm's approach."""
        ...


class VerifyDriver(Protocol):
    def verify(self, scenario: Scenario, arm: str) -> Mapping[str, bool]:
        """Run the scenario's live assertions; map each assertion id to pass or fail.

        An assertion id missing from the mapping counts as failed.
        """
        ...
