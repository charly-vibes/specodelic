---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-coverage-gate-specodelic-pxjn-three-advisory-rules-in-the-scenario-bindings-family, pipeline-step:green]
---

GREEN-adjacent enabling edit in current green step: src/main.rs graph-view match gained unreachable  arms — A950's new variant made the pre-existing match non-exhaustive; the scenario view already dispatches above the match, so the arms are exhaustiveness-only. Unblocks cargo test for the whole tree.
