---
tags: [pipeline-run:tdd-ro5-2026-11-30-graph-states-view, pipeline-step:green]
---

GREEN: cargo test --test cli graph_states_view — 4/4 pass (folded machines, self-loop counts once, no_states note, violations annotated). just test-smart full affected selection passed (159s). clippy -D warnings clean, cargo fmt applied. Dogfood: openspec/specs --view states --format mermaid byte-identical across reruns; wiring view unchanged; TSV/dot renderers pinned.
