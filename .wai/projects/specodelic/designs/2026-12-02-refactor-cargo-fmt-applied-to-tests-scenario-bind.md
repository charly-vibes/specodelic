---
tags: [pipeline-run:tdd-ro5-2026-12-02-add-binding-status-and-h2-revision-24-bindings-status-cell-h2-placement-specodelic-ebdg-specodelic-kbrg, pipeline-step:refactor]
---

REFACTOR: cargo fmt applied to tests/scenario_bindings.rs (single wrapping diff); fmt-check clean; clippy --all-targets -D warnings clean (pre-existing manifest proptest unused-dependency warning untouched); scenario tests 20/20 after fmt. No structural refactors needed — the GREEN surface is one table row, one walk, one catalog entry.
