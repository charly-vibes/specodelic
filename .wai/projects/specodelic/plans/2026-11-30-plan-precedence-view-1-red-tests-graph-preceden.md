---
tags: [pipeline-run:tdd-ro5-2026-11-30-precedence-view, pipeline-step:orient]
---

PLAN precedence-view: (1) RED tests/graph_precedence_view.rs — fixture corpus with 2 State guards + 1 Constraint guard + dangling case + guard-free corpus: pin 3-arrow shape, phrase labels, frames-not-arrows, dangling annotation, no_precedence note, determinism, existing-view byte-stability. (2) GREEN src/graph.rs precedence_projection + renderers; GraphView::Precedence in main.rs. (3) gates: fmt/clippy/test-smart + openspec validate --strict. (4) tasks.md checkoff, then just archive-change id=add-precedence-view, scenario contracts, close 2jwb.
