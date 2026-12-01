"""Binding-topology CLI, envelope and failure-contract consumer tests
(specodelic-hh64).

The labeled refusals (D3/D7: out-of-scope corpora, malformed
contracts), the --json envelope contract (sorted hub_tests = the 20q3
probe order, CLRT-001) and the graph_views bindings subcommand's exit
codes. Split from binding_topology_cases.py to honor the script-role
structural ratchet; both files are re-imported by test_graph_views.py.
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import binding_topology  # noqa: E402
import graph_views  # noqa: E402
from binding_topology_cases import (  # noqa: E402
    contract,
    cargo,
    run_bindings_cli,
    write_contracts,
)


class TestBindingTopologyEnvelope(unittest.TestCase):
    """The --json envelope: hub_tests IS the machine-readable probe
    order (CLRT-001)."""

    def test_envelope_carries_sorted_hub_list_and_counts(self):
        files = {f"s{i}.toml": contract(f"s{i}", cargo("t0")) for i in range(12)}
        files["odd.toml"] = contract("odd", cargo("t1"))
        d = write_contracts(files)
        env = graph_views.binding_topology_envelope(d)
        self.assertTrue(env["ok"])
        data = env["data"]
        self.assertEqual(data["scenario_count"], 13)
        self.assertEqual(data["test_count"], 2)
        self.assertEqual(data["binding_count"], 13)
        self.assertEqual(data["hub_min_fanout"], 10)
        self.assertEqual(
            data["hub_tests"], [{"test": "cargo: t0", "fanout": 12}]
        )
        return None  # explicit non-void: no self-field mutation

    def test_envelope_refuses_before_output(self):
        d = tempfile.mkdtemp(prefix="binding_topology_empty_")
        with self.assertRaises(binding_topology.OutOfScopeRefused):
            graph_views.binding_topology_envelope(d)
        return None  # explicit non-void: no self-field mutation


class TestBindingTopologyCli(unittest.TestCase):
    """The graph_views bindings subcommand: exit codes and output."""

    def test_cli_renders_mermaid_to_stdout(self):
        d = write_contracts({"alpha.toml": contract("alpha", cargo("t0"))})
        run = run_bindings_cli(d)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("flowchart LR", run.stdout)
        return None  # explicit non-void: no self-field mutation

    def test_cli_json_emits_parsable_envelope(self):
        d = write_contracts({"alpha.toml": contract("alpha", cargo("t0"))})
        run = run_bindings_cli(d, "--json")
        self.assertEqual(run.returncode, 0, run.stderr)
        env = json.loads(run.stdout)
        self.assertTrue(env["ok"])
        self.assertEqual(env["data"]["scenario_count"], 1)
        return None  # explicit non-void: no self-field mutation

    def test_cli_usage_error_exits_2(self):
        run = run_bindings_cli()
        self.assertEqual(run.returncode, 2)
        return None  # explicit non-void: no self-field mutation

    def test_cli_empty_corpus_exits_1_with_label(self):
        d = tempfile.mkdtemp(prefix="binding_topology_empty_")
        run = run_bindings_cli(d)
        self.assertEqual(run.returncode, 1)
        self.assertIn("out_of_scope_refused", run.stderr)
        return None  # explicit non-void: no self-field mutation

    def test_cli_refuses_malformed_contract_with_label(self):
        d = write_contracts({"bad.toml": "id = \nnot toml ="})
        run = run_bindings_cli(d)
        self.assertEqual(run.returncode, 1)
        self.assertIn("artifact_invalid", run.stderr)
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    import unittest

    unittest.main()


class TestBindingTopologyRefusals(unittest.TestCase):
    """Refusals fire BEFORE any output (D3/D7 house rule)."""

    def test_empty_corpus_is_refused(self):
        d = tempfile.mkdtemp(prefix="binding_topology_empty_")
        with self.assertRaises(binding_topology.OutOfScopeRefused):
            graph_views.render_binding_topology(d)
        return None  # explicit non-void: no self-field mutation

    def test_non_directory_is_refused(self):
        with self.assertRaises(binding_topology.OutOfScopeRefused):
            graph_views.render_binding_topology(
                str(Path(__file__).parent / "no_such_dir_bindings")
            )
        return None  # explicit non-void: no self-field mutation

    def test_malformed_toml_is_refused_naming_the_file(self):
        d = write_contracts({"bad.toml": "id = \nnot toml ="})
        with self.assertRaises(binding_topology.ArtifactInvalid) as ctx:
            graph_views.render_binding_topology(d)
        self.assertIn("bad.toml", str(ctx.exception))
        return None  # explicit non-void: no self-field mutation

    def test_contract_without_id_is_refused(self):
        d = write_contracts(
            {"noid.toml": contract("", cargo("x"))}
        )
        with self.assertRaises(binding_topology.ArtifactInvalid) as ctx:
            graph_views.render_binding_topology(d)
        self.assertIn("noid.toml", str(ctx.exception))
        return None  # explicit non-void: no self-field mutation

    def test_test_entry_without_flags_or_command_is_refused(self):
        d = write_contracts(
            {
                "alpha.toml": contract(
                    "alpha", "[[tests.cargo]]\nflags = 3\n"
                )
            }
        )
        with self.assertRaises(binding_topology.ArtifactInvalid):
            graph_views.render_binding_topology(d)
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    import unittest

    unittest.main()
