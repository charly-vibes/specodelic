# Tasks: add-precedence-view

## 1. Red — failing tests first

- [x] 1.1 Fixture test: full-corpus render's precedence mermaid carries
      exactly the 3 State-guard arrows (specodelic→graph,
      specodelic→orchestrate, graph→refactor) with state + transition in
      each label; pin labels against the delta scenario phrase templates
      (`reaches <state stem> — <transition> may fire`), not the edge
      list.
- [x] 1.2 Constraint-guard test: rename's two foreign-checker citations
      render as precondition frames, never arrows.
- [x] 1.3 Dangling test: slice render where a guard target is absent
      produces a red-dashed dangling element naming the target (D3).
- [x] 1.4 Empty test: corpus with zero cross-file guards renders the
      labeled `no_precedence` element, exit 0.
- [x] 1.5 Determinism test: two runs byte-identical; existing views'
      outputs byte-identical (no regression on states/wiring/raw).

## 2. Green — implementation

- [x] 2.1 `src/graph.rs`: `precedence_projection` pure core (filter
      `transitions.guard` edges to cross-file, split State/Constraint
      targets, lift lifelines from `owning_file`).
- [x] 2.2 Renderers: mermaid `sequenceDiagram` (D2 direction, D1 frames),
      dot digraph with frame nodes, edges TSV rows
      (`source=transition, field=guard, annotation=target state + flip`).
- [x] 2.3 `src/main.rs`: `GraphView::Precedence` variant + dispatch arms.

## 3. Gates

- [x] 3.1 `cargo fmt`, `clippy -D warnings`, `just test-smart`.
- [x] 3.2 Dogfood: full corpus + one slice; confirm no_precedence and
      dangling paths by construction (tempdir fixtures).

## 4. Spec deploy

- [x] 4.1 `layer.md` sidecar lint-clean (`spk lint`).
- [x] 4.2 `openspec validate --strict` over the change.
- [x] 4.3 `just archive-change id=add-precedence-view` once implementation
      is complete.
