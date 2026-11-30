---
tags: [pipeline-run:tdd-ro5-2026-11-30-precedence-view, pipeline-step:green]
---

GREEN: cargo test --test cli graph_precedence_view 4/4 (3 live arrows + phrase labels, frame-not-arrow, dangling annotation, no_precedence note, determinism); graph_states_view 6/6; clippy -D warnings 0 errors; live corpus --view precedence byte-identical reruns; states view byte-unchanged; just test-smart passed. Found and fixed during GREEN: DanglingRef.column now carries the edge-kind spelling (transitions.guard) via ResolvedLink::Dangling.kind — the schema column name ('guard') never matches the edge namespace.
