---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:quality-ledger]
---

# QUALITY LEDGER: binding topology view (hh64)

State: all tdd-ro5 steps complete through fix-review. The view ships: `python3 scripts/graph_views.py bindings <contracts_dir> [--json]`.

RO5U status: review verdict NEEDS_REVISION → all 1 Critical + 1 High + 3 Medium fixed and regression-tested; 1 Low (CLAR-001 proj-as-dict) deferred with reason (300-line script ratchet). Final gate: 0 new pretender findings, 264/264 scripts unittest OK, cargo pretender_gate 4 passed, live-corpus render byte-identical across runs.

Risks (known):
- The bindings view is unmeasured on a corpus whose contract statuses are all active — the dangling/no-bindings render paths have fixture coverage but no live instance.
- Implementation home (espectacular upstream vs spk export) deliberately still open; the projection consumes contract TOMLs directly so a home change cannot alter semantics.
- The live-corpus numbers moved vs the ticket text (687/395→687 scenarios/398 tests; bindings 791 distinct, 14 hubs) — the ticket's 787/773/18-duplicate split was a slug-join artifact; per-file counting is the correct model now.

Next: final pipeline steps (report/close); commit via the eval commit tool staging only my files (scripts/binding_topology.py, binding_topology_cases.py, binding_topology_cli_cases.py, graph_views.py, test_graph_views.py, .wai artifacts, .omp run files); then close specodelic-hh64 with evidence, after explicit commit authorization per the WAI autonomous-work policy (push always needs authorization).

