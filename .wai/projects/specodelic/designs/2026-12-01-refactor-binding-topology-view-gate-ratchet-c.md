---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:green]
---

# REFACTOR: binding topology view — gate-ratchet compliance

pretender 0.12.0 gate (shrink-only ratchet) flagged the new files:
- scripts/binding_topology.py load_contract(): cyclomatic 16 > 15 → split validation into _checked_scalar/_checked_entry/_contract_entries; project(): cyclomatic 18 > 15 → per-contract fold extracted into _absorb_contract; file trimmed to 300 lines (unused local failure-label constants dropped — graph_views already re-exports view_common's).
- scripts/binding_topology_cases.py: file_lines 329 > 300 → envelope/CLI classes split into binding_topology_cli_cases.py (repo's own *_cases split precedent), both re-imported by test_graph_views.py.

Verification: pretender check → 35 known (baselined), 0 NEW; cargo test --test pretender_gate → 4 passed (head_passes_gate ok); unittest scripts suite 260/260 OK; live-corpus render byte-identical to the pre-refactor render (cmp bind1/bind3).

