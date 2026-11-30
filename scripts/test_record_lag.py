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
        self.assertNotIn("KAYA_SKIP", self.lefthook)  # anti-goal: no bypass env
        return None  # explicit non-void: no self-field mutation

    def test_ci_installs_kaya_pinned_and_runs_gates(self):
        self.assertIn("kaya@0.4.1", self.ci)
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
