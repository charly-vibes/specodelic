---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:green]
---

# GREEN: binding topology view

Smallest change: graph_views.py re-exports binding_topology's render surface + wires the `bindings <contracts_dir> [--json]` subcommand (CONTRACT_HINT, refusal mapping); binding_topology.py got one real bug fix found by the tests (_hub_table_lines KeyError on an undefined name — the RED fixture caught it).

command = `python3 -m unittest discover -s scripts -p 'test_graph_views.py'` → OK (79 tests)
package = `python3 -m unittest discover -s scripts -p 'test_*.py'` → OK (260 tests)

Test-side fixes during GREEN (production was correct): hub-test fixture math (t0 fan-out 4, not 3), hub-only annotation pinned below threshold, CLI helper must forward *args (argv lost --json), usage test uses a no-arg invocation. Stale same-second bytecode caused one phantom failure (rm __pycache__).

