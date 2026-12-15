---
tags: [pipeline-run:tdd-ro5-2026-11-30-graph-states-view, pipeline-step:plan]
---

PLAN graph-states-view: (1) RED: failing CLI test pinning 'spk graph --view states --format mermaid' over a two-file fixture corpus — per-file subgraphs, transitions folded to labeled edges (from/to solid, guard dashed), distinct-source fan-in labels, violations as annotated rows, no_transitions note. (2) GREEN: states_projection core + mermaid renderer in src/graph.rs, 'states' added to the --view enum in src/main.rs. (3) dogfood: run over openspec/specs, just lint-specs, just test-smart. (4) spec delta backfill filed as bd issue (graph-views owns view surface).
