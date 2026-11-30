---
tags: [pipeline-run:tdd-ro5-2026-11-30-graph-states-view, pipeline-step:red]
---

RED: command=cargo test --test cli graph_states_view — all 4 tests fail with clap 'invalid value states for --view <VIEW>' (possible values: wiring); failure is the missing view selector, not setup breakage.
