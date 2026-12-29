"""Driver interfaces the runner calls. Implementations are injected.

The runner never talks to a model or a database itself. A build driver runs
one arm's prompt through the agent (the ``eko`` CLI or the MCP server) and
reports the token usage the model provider returned. A verify driver runs the
scenario's live assertions against the backend that was built and reports
which assertion ids passed.

Live drivers require explicit spend/write opt-ins. CI injects synthetic process
responses and loopback HTTP backends; it never invokes a paid model or writes to
an external ekoDB instance.
"""

from __future__ import annotations

import json
import math
import os
import stat
import subprocess
import uuid
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol

from .scenarios import Scenario

ARMS = ("ekodb", "traditional")


@dataclass(frozen=True)
class BuildOutcome:
    """Token usage the model provider reported for one build of one arm."""

    input_tokens: int
    output_tokens: int
    error: str | None = None
    prompt: str | None = None
    usage_metadata: dict | None = None


class BuildDriver(Protocol):
    def build(self, scenario: Scenario, arm: str) -> BuildOutcome:
        """Build the backend for ``scenario`` using the named arm's approach."""


class VerifyDriver(Protocol):
    def verify(self, scenario: Scenario, arm: str) -> Mapping[str, bool]:
        """Run the scenario's live assertions; map each assertion id to pass or fail.

        An assertion id missing from the mapping counts as failed.
        """


CONTRACT_PATH = Path(__file__).with_name("http_contract.md")
REPO_ROOT = Path(__file__).resolve().parents[2]
BASELINE = "Node.js HTTP service + PostgreSQL + MinIO, using Docker Compose"
ARM_INSTRUCTIONS = {
    "ekodb": "Build with ekoDB stored functions and native storage. Read the installed eko skills. Use the eko CLI with the supplied --profile and --url for every operation. Expose path-routed HTTP functions. Use no extra application or storage services.",
    "traditional": f"Build a conventional backend using {BASELINE}. Do not use ekoDB or its skills. Write compose.yaml and application source here. Start services under the assigned Compose project and loopback port.",
}
COMMON_INSTRUCTIONS = "Use only this disposable workspace and the assigned namespace/project. Never modify existing resources or call external billing or AI services. Do not delegate, create agents, change the model or read unrelated projects. Implement real persistence, not canned responses. Do not seed data: the verifier seeds once. Leave the backend running for verification. Never print credentials."


def _check_private_directory(path: Path):
    info = path.lstat()
    if (
        not stat.S_ISDIR(info.st_mode)
        or info.st_uid != os.getuid()
        or stat.S_IMODE(info.st_mode) != 0o700
    ):
        raise ValueError(
            "workspace directories must be owned, non-symlink directories with mode 0700"
        )


def _check_path_components(path: Path):
    # Check lexically, before resolve() could hide a symlink component.
    for component in (path, *path.parents):
        try:
            info = component.lstat()
        except FileNotFoundError:
            continue
        if not stat.S_ISDIR(info.st_mode):
            raise ValueError(
                "workspace path components must be non-symlink directories"
            )
        if info.st_mode & 0o022 and not info.st_mode & stat.S_ISVTX:
            raise ValueError(
                "workspace path components must not be group/world writable"
            )


def _private_directory(path: Path):
    """Create missing components individually, never following directory links."""
    _check_path_components(path)
    if not path.parent.exists():
        _private_directory(path.parent)
    try:
        path.mkdir(mode=0o700)
    except FileExistsError:
        pass
    _check_private_directory(path)


@dataclass(frozen=True)
class LiveSettings:
    model: str
    ekodb_url: str
    ekodb_profile: str
    traditional_url: str
    workspace_root: Path
    max_budget_usd: float = 2.0
    timeout_seconds: int = 900

    def validate(self):
        from urllib.parse import urlsplit

        from .assertions import check_url

        check_url(self.ekodb_url)
        check_url(self.traditional_url)
        baseline = urlsplit(self.traditional_url)
        if (
            baseline.hostname not in ("127.0.0.1", "localhost", "::1")
            or not baseline.port
        ):
            raise ValueError("traditional_url requires an explicit loopback port")
        for value in (self.model, self.ekodb_profile):
            if (
                not isinstance(value, str)
                or not value
                or value.startswith("-")
                or any(c.isspace() or not c.isprintable() for c in value)
            ):
                raise ValueError("model and profile must be non-empty identifiers")
        root = self.workspace_root
        if not root.is_absolute() or root.resolve().is_relative_to(REPO_ROOT):
            raise ValueError("workspace_root must be absolute and outside the checkout")
        _check_path_components(root)
        if root.exists():
            _check_private_directory(root)
        price = self.max_budget_usd
        if (
            isinstance(price, bool)
            or not isinstance(price, (int, float))
            or not math.isfinite(price)
            or price <= 0
        ):
            raise ValueError("max_budget_usd must be positive and finite")
        if (
            isinstance(self.timeout_seconds, bool)
            or not isinstance(self.timeout_seconds, int)
            or self.timeout_seconds <= 0
        ):
            raise ValueError("timeout_seconds must be a positive integer")


def full_prompt(scenario: Scenario) -> str:
    contract = CONTRACT_PATH.read_text(encoding="utf-8")
    return (
        scenario.prompt
        if scenario.prompt.endswith(contract)
        else scenario.prompt + "\n\n" + contract
    )


def parse_provider_result(result: dict, model: str, prompt: str) -> BuildOutcome:
    """Use only the provider envelope; never trust token counts in model text.

    Claude reports uncached input separately from cache reads and writes. All
    three counters are preserved and summed for the input-token metric.
    """
    usage, models = result.get("usage"), result.get("modelUsage")
    if not isinstance(usage, dict):
        raise TypeError("provider result lacks usage")
    names = (
        "input_tokens",
        "output_tokens",
        "cache_read_input_tokens",
        "cache_creation_input_tokens",
    )
    counts = {}
    for name in names:
        value = usage.get(name)
        if isinstance(value, bool) or not isinstance(value, int) or value < 0:
            raise ValueError(f"provider usage {name} must be a non-negative integer")
        counts[name] = value
    error = None
    if not isinstance(models, dict) or set(models) != {model}:
        error = "provider reported a different or mixed model"
    if result.get("is_error") is not False or result.get("subtype") != "success":
        error = "model build did not complete successfully"
    if result.get("permission_denials"):
        error = "model build reported denied tool permissions"
    return BuildOutcome(
        counts["input_tokens"]
        + counts["cache_read_input_tokens"]
        + counts["cache_creation_input_tokens"],
        counts["output_tokens"],
        error,
        prompt,
        counts,
    )


class LiveBuildDriver:
    """Reuse installed CLIs; construction performs checks but no writes/processes."""

    def __init__(
        self,
        settings: LiveSettings,
        *,
        allow_paid=False,
        allow_live_writes=False,
        run_command=subprocess.run,
    ):
        settings.validate()
        self.settings = settings
        self.authorized = allow_paid is True and allow_live_writes is True
        self.run_command = run_command
        self.run_id = "ptb_" + uuid.uuid4().hex
        self.targets: dict[tuple[str, str], str] = {}
        self.workspaces: list[Path] = []
        self.active_compose: tuple[Path, str] | None = None
        self.ekodb_version = self.skills_version = self.agent_version = None

    def _authorize(self):
        if not self.authorized:
            raise PermissionError("paid calls and live writes require explicit opt-ins")

    def _run(self, args: list[str], cwd: Path, prompt=None, *, allow_failure=False):
        self._authorize()
        try:
            result = self.run_command(
                args,
                cwd=cwd,
                input=prompt,
                text=True,
                capture_output=True,
                timeout=self.settings.timeout_seconds,
                check=False,
            )
        except (OSError, subprocess.TimeoutExpired) as exc:
            raise RuntimeError(f"{args[0]} failed or exceeded the deadline") from exc
        if result.returncode and not allow_failure:
            raise RuntimeError(f"{args[0]} exited with status {result.returncode}")
        # Never put raw command output into artifact errors; it can hold keys.
        return result

    def _workspace(self, name):
        self._authorize()
        self.settings.validate()
        root = self.settings.workspace_root
        _private_directory(root)
        run = root / self.run_id
        _private_directory(run)
        path = run / name
        path.mkdir(exist_ok=False, mode=0o700)
        _check_private_directory(path)
        self.workspaces.append(path)
        self._run(["git", "init", "--quiet"], path)
        return path

    def _skills(self, path):
        result = self._run(
            [
                "eko",
                "skills",
                "update",
                "--offline",
                "--scope",
                "project",
                "--agent",
                "claude-code",
                "--format",
                "json",
            ],
            path,
        )
        version = json.loads(result.stdout).get("skills_version")
        if not isinstance(version, str) or not version.strip():
            raise ValueError("eko skills did not report its installed version")
        return version

    def preflight(self):
        self._authorize()
        if not os.environ.get("ANTHROPIC_API_KEY"):
            raise ValueError(
                "isolated bare mode requires ANTHROPIC_API_KEY in the environment"
            )
        path = self._workspace("preflight")
        result = self._run(
            [
                "eko",
                "health",
                "--profile",
                self.settings.ekodb_profile,
                "--url",
                self.settings.ekodb_url,
                "--format",
                "json",
            ],
            path,
        )
        health = json.loads(result.stdout)
        version = health.get("version")
        if (
            not isinstance(version, str)
            or not version.strip()
            or health.get("status") != "ok"
        ):
            raise ValueError("target ekoDB must report healthy status and version")
        self.ekodb_version = version
        self.skills_version = self._skills(path)
        self.agent_version = self._run(["claude", "--version"], path).stdout.strip()
        if not self.agent_version:
            raise ValueError("coding agent did not report its version")

    def build(self, scenario: Scenario, arm: str) -> BuildOutcome:
        self._authorize()
        if self.active_compose is not None:
            raise RuntimeError("previous registered Compose cleanup is incomplete")
        if self.ekodb_version is None or self.skills_version is None:
            raise ValueError("preflight must succeed before building")
        if arm not in ARMS:
            raise ValueError("unknown benchmark arm")
        short = {
            "shopping_cart": "cart",
            "blog_cms": "blog",
            "multi_tenant_ai_saas": "saas",
            "auth_billing_starter": "auth",
        }[scenario.scenario_id]
        namespace = f"{self.run_id}_{short}_{'eko' if arm == 'ekodb' else 'trad'}_{len(self.workspaces)}"
        path = self._workspace(namespace)
        if arm == "ekodb":
            if self._skills(path) != self.skills_version:
                raise ValueError("installed skills changed during the benchmark")
            base = self.settings.ekodb_url.rstrip("/") + "/api/route/" + namespace
            deployment = f"eko --profile {self.settings.ekodb_profile} --url {self.settings.ekodb_url}\nHTTP route prefix: /{namespace}"
        else:
            self.active_compose = (path, namespace)
            base = self.settings.traditional_url.rstrip("/") + "/" + namespace
            deployment = f"Compose project: {namespace}\nHTTP base URL: {base}"
        self.targets[(scenario.scenario_id, arm)] = base
        prompt = "\n\n".join(
            (
                full_prompt(scenario),
                COMMON_INSTRUCTIONS,
                ARM_INSTRUCTIONS[arm],
                deployment,
                f"Namespace for all resources: {namespace}",
            )
        )
        result = self._run(
            [
                "claude",
                "-p",
                "--bare",
                "--add-dir",
                str(path),
                "--model",
                self.settings.model,
                "--output-format",
                "json",
                "--max-budget-usd",
                str(self.settings.max_budget_usd),
                "--max-turns",
                "80",
                "--tools",
                "Bash,Read,Write,Edit,Glob,Grep",
                "--allowedTools",
                "Bash,Read,Write,Edit,Glob,Grep",
                "--strict-mcp-config",
                "--mcp-config",
                '{"mcpServers":{}}',
            ],
            path,
            prompt,
            allow_failure=True,
        )
        outcome = parse_provider_result(
            json.loads(result.stdout), self.settings.model, prompt
        )
        if result.returncode and outcome.error is None:
            from dataclasses import replace

            outcome = replace(outcome, error="coding agent exited unsuccessfully")
        return outcome

    def cleanup(self):
        """Stop only the Compose project registered before this run's build.

        Volumes and ekoDB resources are retained for inspection. Nothing outside
        this randomly assigned project is selected for removal.
        """
        if self.active_compose is not None:
            path, project = self.active_compose
            self._authorize()
            self.settings.validate()
            _check_private_directory(self.settings.workspace_root / self.run_id)
            _check_private_directory(path)
            compose = path / "compose.yaml"
            try:
                info = compose.lstat()
            except FileNotFoundError:
                info = None
            if info is not None:
                if (
                    not stat.S_ISREG(info.st_mode)
                    or info.st_uid != os.getuid()
                    or info.st_mode & 0o022
                ):
                    raise ValueError(
                        "compose.yaml must be an owned, non-symlink regular file without group/world writes"
                    )
                self._run(
                    ["docker", "compose", "-p", project, "-f", "compose.yaml", "down"],
                    path,
                )
            self.active_compose = None

    def finish_run(self):
        self.cleanup()


class LiveVerifyDriver:
    def __init__(self, build: LiveBuildDriver):
        self.build = build

    def verify(self, scenario: Scenario, arm: str) -> Mapping[str, bool]:
        from .assertions import verify_http

        self.build._authorize()
        return verify_http(scenario, self.build.targets[(scenario.scenario_id, arm)])
