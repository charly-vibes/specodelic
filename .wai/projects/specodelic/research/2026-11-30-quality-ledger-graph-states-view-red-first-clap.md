---
tags: [pipeline-run:tdd-ro5-2026-11-30-graph-states-view, pipeline-step:quality-ledger]
---

QUALITY LEDGER graph-states-view: red-first (clap invalid-value failure pinned before implementation) -> green 4/4 CLI contract tests; fan-in multiplicity shared with scripts via the specodelic-3xc ruling (closed, test self_loop_transition_counts_once_in_fan_in); dogfood: openspec/specs --view states --format mermaid byte-identical reruns, wiring view unchanged, single_intent renders no_states note, typing_violations exits 1 with annotated rows; gates: clippy -D warnings clean, cargo fmt applied, just test-smart affected selection passed (159s).
