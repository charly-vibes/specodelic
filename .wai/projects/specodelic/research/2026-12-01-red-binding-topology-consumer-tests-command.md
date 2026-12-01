---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:red]
---

# RED: binding topology consumer tests

command = `python3 -m unittest discover -s scripts -p 'test_graph_views.py'` (79 tests)
result = FAILED (failures=4, errors=15) — all 19 are the expected missing behavior:
15 × AttributeError `module 'graph_views' has no attribute 'render_binding_topology'/'binding_topology_envelope'` (the consumer re-export surface does not exist yet) and 4 × CLI tests exiting 2 with the graph_views usage line (no `bindings` subcommand wired). No setup breakage: the 58 pre-existing tests still pass.

Note (gate disclosure): scripts/binding_topology.py itself was written pre-pipeline (remediated by starting tdd-ro5); the RED run still fails on the genuinely missing surface — graph_views re-exports + `bindings` CLI subcommand — which is the remaining production delta.

