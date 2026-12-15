---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:plan]
---

# PLAN: binding topology view (hh64) — minimal TDD plan

Desired behavior (scripts/binding_topology.py + graph_views.py bindings subcommand):
- `bindings <contracts_dir>` renders deterministic Mermaid: one scenario node per contract, one rounded test node per distinct (runner, flags/command) test, solid edges per distinct (scenario,test) pair; hub tests (fan-out ≥ HUB_MIN_FANOUT=10) carry `(fan-out N)` + hub class; sorted hub comment table (rank, test, fan-out) = rendered copy of the envelope hub list; byte-identical re-render.
- `--json` emits genesis envelope `{ok, envelope_version, data}`; `data.hub_tests` sorted fan-out desc (tie: test id) — the probe order for specodelic-20q3; counts included.
- Only active contracts (status=active, empty superseded_by) contribute bindings; non-active/no-tests contracts render as `:::dangling` nodes with no edges (never omitted).
- Refusals before output: zero contracts or non-directory → out_of_scope_refused; malformed TOML / missing id / bad tests shape → artifact_invalid naming the file.

Out of scope: no lint gates, no Rust changes, no openspec change, no contract authoring, dot output, upstream ah port.

Test cases (scripts/binding_topology_cases.py, unittest; re-imported by test_graph_views.py):
1. renders scenarios and tests as distinct nodes
2. duplicate test entries within one contract draw one edge, count once, duplicate_entries=1
3. same flags under two runners are two distinct test nodes
4. hub annotation + sorted hub comment table (patched threshold)
5. determinism: render twice byte-identical
6. dangling contract binds nothing, annotated
7. contract without tests renders dangling, not refused
8. malformed TOML → artifact_invalid naming file
9. empty corpus → out_of_scope_refused
10. --json envelope carries sorted hub list + counts
11. CLI: mermaid 0 / --json 0 / usage 2 / empty dir 1 with label

Narrow test command: `python3 -m unittest discover -s scripts -p 'test_binding_topology.py'` (via test_graph_views.py re-import: `-p 'test_graph_views.py'`)
Full verification: `python3 -m unittest discover -s scripts -p 'test_*.py'` + live-corpus render (graph_views.py bindings .espectacular, twice, diff empty).

Files: scripts/binding_topology.py (exists — written pre-gate; tests written RED against it now, failures will be fixed as GREEN), scripts/graph_views.py (bindings CLI), scripts/test_graph_views.py (re-import), scripts/binding_topology_cases.py (new).

