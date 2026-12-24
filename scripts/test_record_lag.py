#!/usr/bin/env python3
"""Tests for the record-lag gate (specodelic-47gw.5).

Unit tests cover the script's threshold/mode logic against a mocked
`kaya check` + `git rev-list`. Integration tests cover the wiring the
gate depends on: the justfile recipes and the lefthook pre-push hooks
that invoke them.
"""

from __future__ import annotations

import importlib.util
import io
import pathlib
import sys
import unittest
from contextlib import ExitStack, contextmanager, redirect_stderr, redirect_stdout
from unittest import mock

REPO = pathlib.Path(__file__).resolve().parent.parent

_spec = importlib.util.spec_from_file_location(
    "record_lag", REPO / "scripts" / "record-lag.py"
)
record_lag = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(record_lag)


def run_main(argv):
    """Run record_lag.main() with argv and return its exit code."""
    with mock.patch.object(sys, "argv", ["record-lag.py", *argv]):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = record_lag.main()
    return code, out.getvalue(), err.getvalue()


@contextmanager
def mock_env(frontier="abc123def456", count=0, check_ok=True):
    """Patch check_facts and commits_since with canned facts."""
    data = {"last_capture_commit": frontier} if frontier else {}
    check = (data, None) if check_ok else ({}, "kaya check failed: boom")
    with ExitStack() as stack:
        stack.enter_context(mock.patch.object(record_lag, "check_facts", return_value=check))
        stack.enter_context(mock.patch.object(record_lag, "commits_since", return_value=count))
        yield


class SubprocessPathTests(unittest.TestCase):
    """The gate's real failure surface: subprocess parsing, not math."""

    def test_rev_list_has_no_path_filter(self):
        # The git adapter imports every commit; a path filter would
        # undercount lag (RO5U finding 3).
        calls = []

        def fake_run(cmd, **kwargs):
            calls.append(cmd)
            return mock.Mock(returncode=0, stdout="2\n", stderr="")

        with mock.patch.object(record_lag.subprocess, "run", fake_run):
            record_lag.commits_since("abc123def456")
        self.assertEqual(
            calls[0],
            ["git", "rev-list", "--count", "abc123def456..HEAD"],
            "rev-list must count every commit — no path filter",
        )
        return None  # explicit non-void: no self-field mutation

    def test_check_facts_malformed_json_is_error(self):
        with mock.patch.object(
            record_lag.subprocess, "run",
            lambda cmd, **k: mock.Mock(returncode=0, stdout="not json", stderr=""),
        ):
            data, error = record_lag.check_facts()
        self.assertEqual(data, {})
        self.assertIn("no envelope", error)
        return None  # explicit non-void: no self-field mutation

    def test_check_facts_not_ok_envelope_is_error(self):
        envelope = '{"ok":false,"error":{"label":"x","message":"boom"}}'
        with mock.patch.object(
            record_lag.subprocess, "run",
            lambda cmd, **k: mock.Mock(returncode=0, stdout=envelope, stderr=""),
        ):
            data, error = record_lag.check_facts()
        self.assertEqual(data, {})
        self.assertIn("kaya check failed: x", error)
        return None  # explicit non-void: no self-field mutation

    def test_check_facts_non_string_frontier_is_error(self):
        envelope = '{"ok":true,"data":{"last_capture_commit":7}}'
        with mock.patch.object(
            record_lag.subprocess, "run",
            lambda cmd, **k: mock.Mock(returncode=0, stdout=envelope, stderr=""),
        ):
            _, error = record_lag.check_facts()
        self.assertIn("non-string", error)
        return None  # explicit non-void: no self-field mutation

    def test_commits_since_git_failure_is_error(self):
        with mock.patch.object(
            record_lag.subprocess, "run",
            lambda cmd, **k: mock.Mock(returncode=128, stdout="", stderr="fatal: bad range"),
        ):
            result = record_lag.commits_since("abc123def456")
        self.assertIn("cannot walk", result)
        return None  # explicit non-void: no self-field mutation

    def test_commits_since_non_integer_is_error(self):
        with mock.patch.object(
            record_lag.subprocess, "run",
            lambda cmd, **k: mock.Mock(returncode=0, stdout="lots\n", stderr=""),
        ):
            result = record_lag.commits_since("abc123def456")
        self.assertIn("non-integer", result)
        return None  # explicit non-void: no self-field mutation

    def test_default_bound_is_60(self):
        # All wired callers (justfile, lefthook, ci) use 60; a bare
        # script invocation must not enforce a secret stricter bound.
        # count=30 would fail under the upstream default of 25 but pass
        # under 60; count=61 must fail.
        def fake_run_for(count):
            def fake_run(cmd, **kwargs):
                if cmd[0] == "kaya":
                    return mock.Mock(returncode=0, stdout='{"ok":true,"data":{"last_capture_commit":"abc123def456"}}', stderr="")
                return mock.Mock(returncode=0, stdout=f"{count}\n", stderr="")
            return fake_run

        with mock.patch.object(record_lag.subprocess, "run", fake_run_for(30)):
            code, _, _ = run_main([])
        self.assertEqual(code, 0, "default bound must accept 30 commits of lag (is 60, not 25)")
        with mock.patch.object(record_lag.subprocess, "run", fake_run_for(61)):
            code, _, _ = run_main([])
        self.assertEqual(code, 1)
        return None  # explicit non-void: no self-field mutation


class LagUnitTests(unittest.TestCase):
    def test_negative_bound_rejected(self):
        code, _, err = run_main(["--bound", "-1"])
        self.assertEqual(code, 2)
        self.assertIn("non-negative", err)
        return None  # explicit non-void: no self-field mutation

    def test_check_failure_is_exit_2(self):
        with mock_env(check_ok=False):
            code, _, err = run_main(["--bound", "60"])
        self.assertEqual(code, 2)
        self.assertIn("kaya check failed", err)
        return None  # explicit non-void: no self-field mutation

    def test_within_bound_passes(self):
        with mock_env(count=3):
            code, out, _ = run_main(["--bound", "60"])
        self.assertEqual(code, 0)
        self.assertIn("3 commits", out)
        return None  # explicit non-void: no self-field mutation

    def test_exceeds_bound_fails_in_fail_mode(self):
        with mock_env(count=61):
            code, _, err = run_main(["--bound", "60", "--mode", "fail"])
        self.assertEqual(code, 1)
        self.assertIn("61 commits", err)
        return None  # explicit non-void: no self-field mutation

    def test_exceeds_bound_warns_in_warn_mode(self):
        with mock_env(count=61):
            code, _, _ = run_main(["--bound", "60", "--mode", "warn"])
        self.assertEqual(code, 0)
        return None  # explicit non-void: no self-field mutation

    def test_no_frontier_fails_in_fail_mode(self):
        with mock_env(frontier=None):
            code, _, _ = run_main(["--mode", "fail"])
        self.assertEqual(code, 1)
        return None  # explicit non-void: no self-field mutation

    def test_no_frontier_warns_in_warn_mode(self):
        with mock_env(frontier=None):
            code, _, _ = run_main(["--mode", "warn"])
        self.assertEqual(code, 0)
        return None  # explicit non-void: no self-field mutation

    def test_git_walk_failure_is_exit_2(self):
        with mock.patch.object(
            record_lag, "check_facts",
            return_value=({"last_capture_commit": "abc123def456"}, None),
        ):
            with mock.patch.object(
                record_lag, "commits_since", return_value="git cannot walk from abc123def456: x",
            ):
                code, _, _ = run_main(["--bound", "60"])
        self.assertEqual(code, 2)
        return None  # explicit non-void: no self-field mutation


class WiringIntegrationTests(unittest.TestCase):
    """The gate exists only if the recipes and hooks actually invoke it."""

    def setUp(self):
        self.justfile = (REPO / "justfile").read_text()
        self.lefthook = (REPO / "lefthook.yml").read_text()
        self.ci = (REPO / ".github" / "workflows" / "ci.yml").read_text()
        return None  # explicit non-void: no self-field mutation

    def test_justfile_record_recipes_exist(self):
        self.assertIn("record-verify:", self.justfile)
        self.assertIn("record-lag", self.justfile)
        self.assertIn("scripts/record-lag.py", self.justfile)
        return None  # explicit non-void: no self-field mutation

    def test_lefthook_pre_push_runs_record_gates(self):
        pre_push = self.lefthook.split("pre-push:", 1)[1]
        self.assertIn("record-verify", pre_push)
        self.assertIn("record-lag", pre_push)
        return None  # explicit non-void: no self-field mutation

    def test_ci_installs_kaya_pinned_and_runs_gates(self):
        # The fleet pass moved tool provisioning to the committed lock
        # (.ddl/tools.toml, applied by `ddl install`) — ci.yml no longer
        # cargo-installs kaya@0.4.1. The pin contract reads the lock now.
        tools = (REPO / ".ddl" / "tools.toml").read_text()
        self.assertIn('kaya = "0.4.2"', tools)
        self.assertIn("record-verify", self.ci)
        self.assertIn("record-lag", self.ci)
        return None  # explicit non-void: no self-field mutation

    def test_record_workflow_has_rebase_retry(self):
        record = (REPO / ".github" / "workflows" / "record.yml").read_text()
        self.assertIn("pull --rebase", record)
        self.assertIn("record-capture", record)
        self.assertIn("chore(record):", record)
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    unittest.main()
