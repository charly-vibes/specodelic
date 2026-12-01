# Scenario↔model correspondence via structured bindings, grounded in W3C standards

Date: 2026-12-01 · Status: design note, pre-proposal · Tickets: specodelic-lksd, specodelic-a950, specodelic-pxjn (+ new W3C-projections ticket) · Related: specodelic-hh64, specodelic-20q3

## Problem

687 scenarios are EARS-shaped prose (`#### Scenario:` + WHEN/THEN bullets).
The Model layer (States, Transitions+guards) and Constraints are structured.
Nothing links them, so "does this scenario comply with the constraints?" is
answered by reading prose against tables. Matching prose to model elements
(NLP-style) is fragile and violates the format's own rule: views derive from
artifacts, never from prose.

## Key insight

**The lexicon already exists — it is just unbound.** Entities = State rows +
Constraint rows; actions = Transition rows (each carries an id, from/to, and
a guard). We do NOT need a new vocabulary section declaring nouns/verbs; two
names for the same row is drift. What is missing is the **scenario→model
binding as data**. (Naming: avoid "vocabulary" — packs already own that term
for schema-level kinds/fields, `openspec/specs/packs/spec.md`.)

## Design

### 1. Scenario bindings table (spec-side, structured, per file)

One table per file under Requirements, keyed by scenario slug (slugs are
stable — espectacular contract TOMLs are already named by them):

```markdown
### Scenario bindings

| scenario                                        | given                      | on                          | asserts                    | verifies                                    |
|-------------------------------------------------|----------------------------|-----------------------------|----------------------------|---------------------------------------------|
| violation-bearing-corpus-projects-annotated-rows |                            | [[graph.views.project]]     |                            | [[graph.views.violations_annotated]]        |
| states-view-renders-folded-machines             | [[graph.views.artifact_ok]]| [[graph.views.render_states]] | [[graph.views.rendered]]  | [[graph.views.transitions_fold_to_edges]]   |
```

- All reference cells are `[[links]]` → the EXISTING typed-reference
  machinery (`total_refs`, `ref_kind_compatible`) type-checks them
  corpus-wide, zero new resolution code.
- Column semantics (Reference-Typing typed fields, house style):
  - `given` → State (optional; "in state X")
  - `on` → Transition (optional; the action(s) the scenario fires)
  - `asserts` → State (resulting state(s))
  - `verifies` → Constraint (what the scenario claims to check)
- Conservative: the whole table is optional per file; absent table = file
  opts out (advisory hint, like unannotated scenarios).

### 2. W3C grounding — three standards, three touchpoints

**SCXML (W3C Rec, State Chart XML)** — semantics anchor for the Model:
transition = (event, condition, target). Our transitions are (guard, from,
to) — and SCXML explicitly allows **eventless/guard-only transitions**, so
today's files are already SCXML-shaped in the semantic model. New compile
target: `spk compile --format scxml` (States→states, transitions→
`<transition cond=… >`, `emits` cells→onentry effects, mirroring
`linter.terminal_states_emit`). Standard tooling interop; event column can
land later only if scenarios need shared-trigger semantics — not v1.

**SHACL (W3C Rec)** — constraints-as-shapes: constraint kinds map to
`sh:severity` vocabulary — invariant/effect→`sh:Violation`,
advisory→`sh:Warning`, extension_point→`sh:Info` — which is exactly the
linter's existing failure/warnings channel split. The coverage rule (below)
is SHACL's "shape targets nothing" failure, scenario-flavored. Adopting the
vocabulary aligns kinds with a standard even if we never emit SHACL.

**RDF 1.1 Turtle** — projection format: `spk graph --format turtle` emits
the typed reference graph as triples (row ids as IRIs `spk:<file>.<row>`;
predicates from the Reference Typing table: tracesTo, derivesFrom, observes,
asserts, verifies, …). Benefits: SPARQL answers ad-hoc corpus questions
without new code; standard SHACL engines can validate emitted shapes. The
TSV edge list remains the single projection boundary — Turtle is another
derived view (`derived_views_only` respected).

### 3. The compliance pipeline (what "matching" becomes)

1. **Lint** (structural, new rules, advisory-first):
   - binding refs resolve + kind-compatible (reuse existing rules)
   - `every_event_used` analog: a transition named in `on` exists and is
     reachable in its file's machine (no fictional actions)
   - coverage: per scenario, `verifies ∩ constraints-traced-by-its-
     requirement ≠ ∅` — a scenario verifying nothing checkable is the same
     failure shape as an unconsulted checklist item
2. **Project**: `spk graph --view scenario <slug>` — given-state →
   highlighted transitions → asserted states; `verifies` constraints as
   precondition frames; dangling refs red-dashed, no phantom nodes.
   Deterministic, build-time, never committed.
3. **Correspondence stays separated**: spec bindings say what a scenario
   *exercises* (behavior truth, spk's beat); espectacular contract TOMLs
   say which *tests* pin it (test truth, ah's beat). Neither parses prose.

### 4. Future (named, not specced)

- Model-checker trace vs scenario binding comparison (stateright
  counterexample traces already name transitions + violated invariant — a
  scenario binding is nearly a trace oracle).
- `on`/event column if shared-trigger semantics ever matter.

## Ticket impact

- **lksd**: pivoted — bindings live in the spec (§1), not contract TOMLs.
- **a950**: simpler — view consumes spec bindings + projection directly;
  the ah-export-vs-spk-render question dissolves.
- **pxjn**: coverage rule is a spk lint rule (advisory), not an ah check.
- **hh64, 20q3**: unchanged, orthogonal (test-binding topology).
- NEW: W3C projections ticket (SCXML + Turtle compile/graph targets,
  SHACL severity vocabulary mapping).

## Open questions (for the human)

1. Bindings table placement: one table at end of Requirements (proposed;
   checklist-mapping precedent) vs inline under each scenario?
2. Required-ness: table optional with advisory hint (proposed) vs required
   per file?
3. `spk:` IRI prefix — namespace punt to the openspec change proposal.
