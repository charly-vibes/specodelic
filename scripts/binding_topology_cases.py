"""Binding-topology rendering consumer tests (specodelic-hh64).

Feeds .espectacular-shaped contract TOMLs to the bindings renderer and
pins: distinct scenario/test identities, duplicate-entry dedup (one
edge, one binding), runner-distinct test identities, hub (fan-out N)
annotations plus the sorted hub comment table (CLRT-001), byte-identical
re-render, dangling-status inheritance, and the labeled refusals. The
--json envelope contract (sorted hub_tests = the 20q3 probe order) is
pinned here too. Re-imported by test_graph_views.py.
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).parent))

import binding_topology  # noqa: E402
import graph_views  # noqa: E402

CONTRACT = '''id = "{cid}"
description = ""
archetype = "PF"
status = "{status}"
superseded_by = "{sup}"
authored_with = "0.9.2"

{tests}
'''


def cargo(flags):
    return f'[[tests.cargo]]\nflags = "{flags}"\n'


def shell(command):
    return f'[[tests.shell]]\ncommand = "{command}"\n'


def write_contracts(files):
    """Materialize contract files (name → TOML text) into a fresh temp
    dir; returns the dir path."""
    d = tempfile.mkdtemp(prefix="binding_topology_")
    for name, text in files.items():
        target = Path(d) / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    return d


def contract(cid, tests, status="active", sup=""):
    return CONTRACT.format(cid=cid, tests=tests, status=status, sup=sup)


def run_bindings_cli(contracts_dir=None, *args):
    argv = [sys.executable, str(Path(__file__).parent / "graph_views.py"), "bindings"]
    if contracts_dir is not None:
        argv.append(contracts_dir)
    argv.extend(args)
    return subprocess.run(
        argv,
        capture_output=True,
        text=True,
    )


class TestBindingTopologyProjection(unittest.TestCase):
    """The bipartite projection keeps distinct identities (hh64)."""

    def test_renders_scenarios_and_tests_as_distinct_nodes(self):
        d = write_contracts(
            {
                "alpha.toml": contract("alpha", cargo("oracle_test")),
                "beta.toml": contract("beta", cargo("other_test")),
            }
        )
        out = graph_views.render_binding_topology(d)
        self.assertIn('"alpha"', out)
        self.assertIn('"beta"', out)
        self.assertIn("cargo: oracle_test", out)
        self.assertIn("cargo: other_test", out)
        # One scenario node and one test node per side — never collapsed.
        self.assertEqual(len([ln for ln in out.splitlines() if '"alpha"' in ln]), 1)
        self.assertEqual(len([ln for ln in out.splitlines() if '"beta"' in ln]), 1)
        return None  # explicit non-void: no self-field mutation

    def test_duplicate_test_entries_draw_one_edge_and_count_once(self):
        # D2's multiplicity rule at the contract layer: the same test
        # listed twice in one contract draws one edge and counts one
        # binding — distinct (scenario, test) pairs, not raw entries.
        d = write_contracts(
            {"alpha.toml": contract("alpha", cargo("oracle_test") + cargo("oracle_test"))}
        )
        out = graph_views.render_binding_topology(d)
        edges = [ln for ln in out.splitlines() if "-->" in ln]
        self.assertEqual(len(edges), 1, f"duplicate entries draw once:\n{out}")
        # Fan-out annotations ride hub tests only; below the threshold the
        # label stays bare — the envelope carries the counts.
        self.assertNotIn("(fan-out", out)
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["binding_count"], 1)
        self.assertEqual(env["data"]["raw_binding_entries"], 2)
        self.assertEqual(env["data"]["duplicate_entries"], 1)
        return None  # explicit non-void: no self-field mutation

    def test_same_flags_under_two_runners_are_two_tests(self):
        # A test's identity is (runner, payload): the same flags string
        # under cargo and shell are two distinct test nodes, each bound
        # by its own edge.
        d = write_contracts(
            {"alpha.toml": contract("alpha", cargo("check_x") + shell("check_x"))}
        )
        out = graph_views.render_binding_topology(d)
        self.assertIn("cargo: check_x", out)
        self.assertIn("shell: check_x", out)
        self.assertEqual(len([ln for ln in out.splitlines() if "-->" in ln]), 2)
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["test_count"], 2)
        return None  # explicit non-void: no self-field mutation

    def test_renderer_is_deterministic(self):
        d = write_contracts(
            {
                "alpha.toml": contract("alpha", cargo("oracle_test")),
                "beta.toml": contract("beta", cargo("oracle_test") + cargo("other")),
            }
        )
        self.assertEqual(
            graph_views.render_binding_topology(d),
            graph_views.render_binding_topology(d),
        )
        return None  # explicit non-void: no self-field mutation

    def test_hub_annotation_and_sorted_hub_table(self):
        # Three tests at fan-out 3/2/1 with a patched threshold of 2:
        # only the 3- and 2-fan-out tests are hubs, the table sorts
        # fan-out descending (tie → test id), and the rendered table
        # mirrors the envelope's hub_tests list (CLRT-001).
        tests_text = "".join(
            cargo(f"t{n}") for n in range(3)
        )
        files = {
            f"s{i}.toml": contract(f"s{i}", tests_text) for i in range(3)
        }
        files["solo.toml"] = contract("solo", cargo("t0") + cargo("t9"))
        d = write_contracts(files)
        with mock.patch.object(binding_topology, "HUB_MIN_FANOUT", 2):
            out = graph_views.render_binding_topology(d)
            env = graph_views.binding_topology_envelope(d)
        # Fixture math: s0/s1/s2 bind t0+t1+t2; solo binds t0+t9 — so
        # t0=4, t1=3, t2=3, t9=1; threshold 2 makes t0/t1/t2 hubs.
        self.assertIn("cargo: t0 (fan-out 4)", out)
        self.assertIn("cargo: t1 (fan-out 3)", out)
        self.assertNotIn("cargo: t9 (fan-out", out)
        table = [ln for ln in out.splitlines() if ln.startswith("%%") and ". " in ln]
        self.assertEqual(len(table), 3, f"three hub rows in the rendered table:\n{out}")
        self.assertIn("t0", table[0])
        self.assertIn("t1", table[1])
        self.assertIn("t2", table[2])
        self.assertEqual(
            [h["test"] for h in env["data"]["hub_tests"]],
            ["cargo: t0", "cargo: t1", "cargo: t2"],
        )
        self.assertEqual(env["data"]["hub_min_fanout"], 2)
        return None  # explicit non-void: no self-field mutation

    def test_dangling_contract_binds_nothing_and_is_annotated(self):
        # Status inheritance (hh64): a non-active contract renders as a
        # dangling node with no edges — never silently omitted, never
        # counted as demand for its tests.
        d = write_contracts(
            {
                "old.toml": contract(
                    "old", cargo("oracle_test"), status="dangling"
                ),
                "live.toml": contract("live", cargo("oracle_test")),
            }
        )
        out = graph_views.render_binding_topology(d)
        self.assertIn('"old"', out)
        self.assertIn(":::dangling", out)
        self.assertEqual(len([ln for ln in out.splitlines() if "-->" in ln]), 1)
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["dangling_scenarios"], 1)
        self.assertEqual(env["data"]["active_scenarios"], 1)
        return None  # explicit non-void: no self-field mutation

    def test_superseded_contract_binds_nothing(self):
        d = write_contracts(
            {
                "old.toml": contract(
                    "old", cargo("oracle_test"), sup="new"
                ),
                "live.toml": contract("live", cargo("oracle_test")),
            }
        )
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["binding_count"], 1)
        return None  # explicit non-void: no self-field mutation

    def test_contract_without_tests_is_dangling_not_refused(self):
        # A contract is data, not an artifact claiming structure it
        # lacks: zero tests renders a dangling node, the labeled
        # no_bindings note shows when nothing binds at all (D3: never
        # silently clean).
        d = write_contracts({"alpha.toml": contract("alpha", "")})
        out = graph_views.render_binding_topology(d)
        self.assertIn('"alpha"', out)
        self.assertIn("no_bindings", out)
        return None  # explicit non-void: no self-field mutation


    def test_labels_escape_arbitrary_contract_text(self):
        # CORR-001: a shell command payload carries a double quote — the
        # label must ride the mermaid_escape contract (mirrors
        # src/graph.rs) so the quoted label context cannot be broken
        # out of.
        d = write_contracts(
            {
                "alpha.toml": contract(
                    "alpha", '[[tests.shell]]\ncommand = "grep \\"docs\\" wf.yml"\n'
                )
            }
        )
        out = graph_views.render_binding_topology(d)
        label = [ln for ln in out.splitlines() if "wf.yml" in ln][0]
        self.assertIn("&quot;docs&quot;", label, f"quote escaped as entity: {label}")
        # No raw double quote inside the label text itself.
        inner = label.split('("', 1)[1].rsplit('")', 1)[0]
        self.assertNotIn('"', inner)
        return None  # explicit non-void: no self-field mutation

    def test_duplicate_ids_render_as_distinct_nodes(self):
        # CORR-002: the same scenario slug legitimately recurs across
        # domains (15 live slugs are shared) — node identity is the
        # contract FILE, so both render as distinct nodes with
        # disambiguated labels and their own edges; nothing merges.
        d = write_contracts(
            {
                "x/alpha.toml": contract("same", cargo("t0")),
                "y/alpha.toml": contract("same", cargo("t1")),
            }
        )
        out = graph_views.render_binding_topology(d)
        self.assertEqual(len([ln for ln in out.splitlines() if "-->" in ln]), 2)
        self.assertIn('"same (x/alpha.toml)"', out)
        self.assertIn('"same (y/alpha.toml)"', out)
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["scenario_count"], 2)
        self.assertEqual(env["data"]["binding_count"], 2)
        return None  # explicit non-void: no self-field mutation

    def test_subdir_config_toml_is_a_contract_not_skipped(self):
        # EDGE-001: only the ROOT config.toml is infrastructure; a
        # contract named config.toml in a subdirectory is a contract.
        d = write_contracts(
            {"sub/config.toml": contract("nested", cargo("t0"))}
        )
        out = graph_views.render_binding_topology(d)
        self.assertIn('"nested"', out)
        env = graph_views.binding_topology_envelope(d)
        self.assertEqual(env["data"]["scenario_count"], 1)
        return None  # explicit non-void: no self-field mutation

    def test_unreadable_contract_file_is_labeled_refusal(self):
        # EDGE-002: a non-UTF8 (or OS-unreadable) contract file refuses
        # as artifact_invalid naming the file — never a raw traceback.
        d = write_contracts({"bin.toml": "id = \n\xff\xfe"})
        (Path(d) / "bin.toml").write_bytes(b'id = "x"\n\xff\xfe\x00')
        with self.assertRaises(binding_topology.ArtifactInvalid) as ctx:
            graph_views.render_binding_topology(d)
        self.assertIn("bin.toml", str(ctx.exception))
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    import unittest

    unittest.main()
