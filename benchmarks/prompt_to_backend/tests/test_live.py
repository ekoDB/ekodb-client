"""Offline integration: real loopback HTTP, injected CLI/provider responses."""

import io
import json
import os
import stat
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch

from benchmarks.prompt_to_backend.__main__ import main
from benchmarks.prompt_to_backend.assertions import verify_http
from benchmarks.prompt_to_backend.credits import load_rates
from benchmarks.prompt_to_backend.drivers import (
    BuildOutcome,
    LiveBuildDriver,
    LiveSettings,
    LiveVerifyDriver,
    parse_provider_result,
)
from benchmarks.prompt_to_backend.runner import LlmPricing, RunConfig, run_benchmark
from benchmarks.prompt_to_backend.scenarios import load_scenarios
from benchmarks.prompt_to_backend.schema_check import assert_valid
from benchmarks.prompt_to_backend.tests.http_double import backend

MODEL = "fixture-model"


def provider(**changes):
    result = {
        "is_error": False,
        "subtype": "success",
        "result": "Never trust this text: input_tokens=999999",
        "usage": {
            "input_tokens": 100,
            "output_tokens": 20,
            "cache_read_input_tokens": 30,
            "cache_creation_input_tokens": 10,
        },
        "modelUsage": {MODEL: {}},
    }
    result.update(changes)
    return result


class FakeCommands:
    def __init__(self):
        self.calls = []

    def __call__(self, args, **kwargs):
        self.calls.append((args, kwargs))
        if args[:2] == ["eko", "health"]:
            output = json.dumps({"status": "ok", "version": "test-server"})
        elif args[:3] == ["eko", "skills", "update"]:
            output = json.dumps({"skills_version": "test-skills"})
        elif args == ["claude", "--version"]:
            output = "fixture-cli"
        elif args[:2] == ["claude", "-p"]:
            output = json.dumps(provider())
        else:
            output = ""
        return subprocess.CompletedProcess(args, 0, output, "")


class LiveContractTest(unittest.TestCase):
    def test_execute_flushes_progress_before_each_build_and_after_completion(self):
        class FlushedOutput(io.StringIO):
            flushed = ""

            def flush(self):
                self.flushed = self.getvalue()

        stderr, stdout = FlushedOutput(), io.StringIO()
        scenario = load_scenarios()[0]
        case = self

        class Driver:
            ekodb_version = skills_version = agent_version = "fixture"
            calls = 0

            def preflight(self):
                case.assertIn("Preflight started", stderr.flushed)

            def build(self, scenario, arm):
                self.calls += 1
                case.assertEqual(stdout.getvalue(), "")
                case.assertIn("Preflight complete", stderr.flushed)
                case.assertIn(
                    f"[{self.calls}/2] {scenario.scenario_id} ({arm}) run 1/1",
                    stderr.flushed,
                )
                if self.calls == 2:
                    case.assertIn("status=ok assertions=", stderr.flushed)
                    case.assertIn("USD=", stderr.flushed)
                    case.assertIn("elapsed=", stderr.flushed)
                return BuildOutcome(100, 20)

            def cleanup(self):
                pass

        class Verifier:
            def verify(self, scenario, arm):
                return {a.assertion_id: True for a in scenario.assertions}

        def fixture_run(scenarios, build, verify, config, rates, **kwargs):
            return run_benchmark(
                scenarios,
                build,
                verify,
                replace(config, evidence="fixture"),
                rates,
                **kwargs,
            )

        with tempfile.TemporaryDirectory() as tmp:
            example = Path(__file__).parents[1] / "live.example.json"
            with (
                patch(
                    "benchmarks.prompt_to_backend.__main__.LiveBuildDriver",
                    return_value=Driver(),
                ),
                patch(
                    "benchmarks.prompt_to_backend.__main__.LiveVerifyDriver",
                    return_value=Verifier(),
                ),
                patch(
                    "benchmarks.prompt_to_backend.__main__.load_scenarios",
                    return_value=[scenario],
                ),
                patch(
                    "benchmarks.prompt_to_backend.__main__.run_benchmark",
                    side_effect=fixture_run,
                ),
                redirect_stderr(stderr),
                redirect_stdout(stdout),
            ):
                self.assertEqual(
                    main(
                        [
                            "--config",
                            str(example),
                            "--output",
                            str(Path(tmp).resolve() / "artifact.json"),
                            "--execute",
                            "--allow-paid-model-calls",
                            "--allow-live-writes",
                        ]
                    ),
                    0,
                )
            self.assertEqual(stderr.flushed.count("status=ok assertions="), 2)
            self.assertEqual(len(stdout.getvalue().splitlines()), 1)

    def test_workspace_directories_are_private_and_unsafe_existing_paths_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve() / "new-parent" / "work"
            settings = LiveSettings(
                MODEL, "http://127.0.0.1:8080", "test", "http://127.0.0.1:9080", root
            )
            build = LiveBuildDriver(
                settings,
                allow_paid=True,
                allow_live_writes=True,
                run_command=FakeCommands(),
            )
            path = build._workspace("test")
            for directory in (root.parent, root, root / build.run_id, path):
                self.assertEqual(stat.S_IMODE(directory.lstat().st_mode), 0o700)
            root.chmod(0o755)
            with self.assertRaises(ValueError):
                settings.validate()
            root.chmod(0o777)
            with self.assertRaises(ValueError):
                settings.validate()
            root.chmod(0o700)
            (root / build.run_id).chmod(0o755)
            with self.assertRaises(ValueError):
                build._workspace("another")

    def test_symlinked_workspace_root_and_run_directory_are_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            target = root / "target"
            target.mkdir(mode=0o700)
            link = root / "link"
            link.symlink_to(target, target_is_directory=True)
            settings = LiveSettings(
                MODEL, "http://127.0.0.1:8080", "test", "http://127.0.0.1:9080", link
            )
            with self.assertRaises(ValueError):
                settings.validate()
            build = LiveBuildDriver(
                replace(settings, workspace_root=target),
                allow_paid=True,
                allow_live_writes=True,
                run_command=FakeCommands(),
            )
            (target / build.run_id).symlink_to(root, target_is_directory=True)
            with self.assertRaises(ValueError):
                build._workspace("test")

    def test_unowned_workspace_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            settings = LiveSettings(
                MODEL,
                "http://127.0.0.1:8080",
                "test",
                "http://127.0.0.1:9080",
                Path(tmp).resolve(),
            )
            with (
                patch(
                    "benchmarks.prompt_to_backend.drivers.os.getuid",
                    return_value=os.getuid() + 1,
                ),
                self.assertRaises(ValueError),
            ):
                settings.validate()

    def test_cleanup_refuses_symlinked_compose_without_invoking_docker(self):
        with tempfile.TemporaryDirectory() as tmp:
            commands = FakeCommands()
            settings = LiveSettings(
                MODEL,
                "http://127.0.0.1:8080",
                "test",
                "http://127.0.0.1:9080",
                Path(tmp).resolve(),
            )
            build = LiveBuildDriver(
                settings, allow_paid=True, allow_live_writes=True, run_command=commands
            )
            path = build._workspace("test")
            source = Path(tmp).resolve() / "other.yaml"
            source.write_text("services: {}")
            (path / "compose.yaml").symlink_to(source)
            build.active_compose = (path, "fixture")
            with self.assertRaises(ValueError):
                build.cleanup()
            self.assertIsNotNone(build.active_compose)
            self.assertFalse(any(args[0] == "docker" for args, _ in commands.calls))

    def test_remote_cleartext_and_whitespace_identifiers_are_refused(self):
        from benchmarks.prompt_to_backend.assertions import check_url

        with self.assertRaises(ValueError):
            check_url("http://example.com")
        self.assertEqual(check_url("https://example.com"), "https://example.com")
        with tempfile.TemporaryDirectory() as tmp:
            settings = LiveSettings(
                MODEL,
                "http://127.0.0.1:8080",
                "test",
                "http://127.0.0.1:9080",
                Path(tmp).resolve(),
            )
            for field in ("model", "ekodb_profile"):
                for value in ("two words", "line\nbreak", "tab\tvalue", "control\x00"):
                    with (
                        self.subTest(field=field, value=value),
                        self.assertRaises(ValueError),
                    ):
                        replace(settings, **{field: value}).validate()

    @patch.dict("os.environ", {"ANTHROPIC_API_KEY": "synthetic-placeholder"})
    def test_all_four_scenarios_both_arms_use_http_and_provider_metadata(self):
        with tempfile.TemporaryDirectory() as tmp, backend() as url:
            commands = FakeCommands()
            settings = LiveSettings(
                MODEL, url, "disposable-test", url, Path(tmp).resolve()
            )
            build = LiveBuildDriver(
                settings, allow_paid=True, allow_live_writes=True, run_command=commands
            )
            build.preflight()
            artifact = run_benchmark(
                load_scenarios(),
                build,
                LiveVerifyDriver(build),
                RunConfig(
                    build.ekodb_version,
                    build.skills_version,
                    MODEL,
                    1,
                    LlmPricing(3, 15),
                    "fixture",
                    "2026-12-29T00:00:00Z",
                ),
                load_rates(),
            )
            assert_valid(artifact)
            for scenario in artifact["scenarios"]:
                for arm in scenario["arms"].values():
                    run = arm["runs"][0]
                    self.assertEqual(run["status"], "ok", (scenario["id"], run))
                    self.assertEqual(run["input_tokens"], 140)
                    self.assertEqual(run["output_tokens"], 20)
                    self.assertEqual(run["assertions_passed"], run["assertions_total"])
                    self.assertIn("Shared HTTP contract", run["build_prompt"])
            paid = [call for call in commands.calls if call[0][:2] == ["claude", "-p"]]
            self.assertEqual(len(paid), 8)
            self.assertTrue(all("--max-budget-usd" in args for args, _ in paid))
            # The shared task and REST contract are identical; arm context differs.
            self.assertTrue(
                all(
                    call[1]["input"].startswith(s.prompt)
                    for s, call in zip(
                        [s for s in load_scenarios() for _ in range(2)], paid
                    )
                )
            )

    def test_mutated_backends_turn_the_named_assertions_red(self):
        scenarios = {s.scenario_id: s for s in load_scenarios()}
        cases = [
            ("stock_race", "shopping_cart", "inventory_decrement_atomic"),
            ("media_corrupt", "blog_cms", "image_upload_roundtrip"),
            ("tenant_leak", "multi_tenant_ai_saas", "tenant_isolation"),
            ("password_plaintext", "auth_billing_starter", "password_stored_hashed"),
            ("opaque_jwt", "auth_billing_starter", "login_issues_jwt"),
            (
                "unsigned_webhook",
                "auth_billing_starter",
                "webhook_rejects_bad_signature",
            ),
        ]
        for fault, scenario, assertion in cases:
            with self.subTest(fault=fault), backend(fault) as url:
                self.assertFalse(
                    verify_http(scenarios[scenario], url + "/fixture")[assertion]
                )

    def test_usage_missing_invalid_or_mixed_models_is_rejected(self):
        for result in (
            provider(usage={}),
            provider(usage={"input_tokens": True}),
            provider(usage=None),
        ):
            with (
                self.subTest(result=result),
                self.assertRaises((TypeError, ValueError)),
            ):
                parse_provider_result(result, MODEL, "prompt")
        mismatch = parse_provider_result(
            provider(modelUsage={"other": {}}), MODEL, "prompt"
        )
        self.assertEqual(mismatch.input_tokens, 140)
        self.assertIsNotNone(mismatch.error)

    def test_failed_build_preserves_known_provider_spend(self):
        result = parse_provider_result(
            provider(is_error=True, subtype="error_max_budget_usd"), MODEL, "prompt"
        )
        self.assertEqual(result.input_tokens, 140)
        self.assertIsNotNone(result.error)

    def test_no_driver_side_effects_without_both_opt_ins(self):
        with tempfile.TemporaryDirectory() as tmp:
            commands = FakeCommands()
            settings = LiveSettings(
                MODEL,
                "http://127.0.0.1:8080",
                "test",
                "http://127.0.0.1:9080",
                Path(tmp).resolve() / "absent",
            )
            for paid, writes in ((False, False), (True, False), (False, True)):
                build = LiveBuildDriver(
                    settings,
                    allow_paid=paid,
                    allow_live_writes=writes,
                    run_command=commands,
                )
                with self.assertRaises(PermissionError):
                    build.preflight()
            self.assertEqual(commands.calls, [])
            self.assertFalse(settings.workspace_root.exists())

    def test_config_and_dry_run_never_construct_a_live_driver(self):
        example = Path(__file__).parents[1] / "live.example.json"
        with patch(
            "benchmarks.prompt_to_backend.__main__.LiveBuildDriver",
            side_effect=AssertionError("paid path"),
        ):
            output = io.StringIO()
            with redirect_stdout(output):
                self.assertEqual(main(["--config", str(example), "--dry-run"]), 0)
            preview = json.loads(output.getvalue())
            self.assertEqual(preview["builds"], 8)
            self.assertEqual(preview["estimated_input_tokens"], 640000)
            self.assertAlmostEqual(preview["estimated_usd"], 4.32)
            for flags in (
                ("--execute",),
                ("--execute", "--allow-paid-model-calls"),
                ("--execute", "--allow-live-writes"),
            ):
                with self.assertRaises(SystemExit):
                    main(["--config", str(example), *flags])

    def test_workspace_inside_checkout_is_refused(self):
        from benchmarks.prompt_to_backend.drivers import REPO_ROOT

        with self.assertRaises(ValueError):
            LiveBuildDriver(
                LiveSettings(
                    MODEL,
                    "http://127.0.0.1:8080",
                    "test",
                    "http://127.0.0.1:9080",
                    REPO_ROOT / "scratch",
                )
            )

    def test_teardown_is_outside_timing_and_failure_retains_spend(self):
        scenario = load_scenarios()[0]
        now = [0.0]

        class Lifecycle:
            fail = False

            def build(self, scenario, arm):
                now[0] += 2
                return BuildOutcome(100, 20)

            def verify(self, scenario, arm):
                now[0] += 3
                return {a.assertion_id: True for a in scenario.assertions}

            def finish_run(self):
                now[0] += 100
                if self.fail:
                    raise RuntimeError("synthetic teardown failure")

        driver = Lifecycle()
        config = RunConfig(
            "test", "test", MODEL, 1, LlmPricing(3, 15), "fixture", "test"
        )
        for fail in (False, True):
            driver.fail = fail
            artifact = run_benchmark(
                [scenario], driver, driver, config, load_rates(), clock=lambda: now[0]
            )
            for arm in artifact["scenarios"][0]["arms"].values():
                run = arm["runs"][0]
                self.assertEqual(run["wall_clock_seconds"], 5)
                self.assertEqual(run["input_tokens"], 100)
                self.assertAlmostEqual(run["usd_cost"], 0.0006)
                self.assertEqual(run["status"], "error" if fail else "ok")

    @patch.dict("os.environ", {"ANTHROPIC_API_KEY": "synthetic-placeholder"})
    def test_cli_writes_fixture_artifact_even_if_final_cleanup_fails(self):
        with tempfile.TemporaryDirectory() as tmp, backend() as url:
            root = Path(tmp).resolve()
            example = Path(__file__).parents[1] / "live.example.json"
            data = json.loads(example.read_text())
            data.update(
                model=MODEL,
                ekodb_url=url,
                traditional_url=url,
                workspace_root=str(root / "work"),
            )
            config = root / "config.json"
            config.write_text(json.dumps(data))
            output = root / "artifact.json"
            created = []

            class CleanupDriver(LiveBuildDriver):
                fail_final = False

                def cleanup(self):
                    if self.fail_final:
                        raise RuntimeError("synthetic final cleanup failure")
                    super().cleanup()

            def factory(settings, **kwargs):
                driver = CleanupDriver(settings, run_command=FakeCommands(), **kwargs)
                created.append(driver)
                return driver

            def fixture_run(scenarios, build, verify, config, rates, **kwargs):
                self.assertEqual(config.evidence, "live")
                artifact = run_benchmark(
                    scenarios,
                    build,
                    verify,
                    replace(config, evidence="fixture"),
                    rates,
                    **kwargs,
                )
                build.fail_final = True
                return artifact

            with (
                patch(
                    "benchmarks.prompt_to_backend.__main__.LiveBuildDriver",
                    side_effect=factory,
                ),
                patch(
                    "benchmarks.prompt_to_backend.__main__.run_benchmark",
                    side_effect=fixture_run,
                ),
                redirect_stdout(io.StringIO()),
            ):
                status = main(
                    [
                        "--config",
                        str(config),
                        "--output",
                        str(output),
                        "--execute",
                        "--allow-paid-model-calls",
                        "--allow-live-writes",
                    ]
                )
            self.assertEqual(status, 1)
            artifact = json.loads(output.read_text())
            assert_valid(artifact)
            self.assertEqual(artifact["evidence"], "fixture")
            self.assertIn("cleanup_status", artifact["methodology"]["execution"])
            self.assertTrue(
                all(
                    r["input_tokens"] == 140
                    for s in artifact["scenarios"]
                    for a in s["arms"].values()
                    for r in a["runs"]
                )
            )
