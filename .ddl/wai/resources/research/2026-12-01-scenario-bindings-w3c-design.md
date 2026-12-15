# Scenario↔model correspondence via structured bindings, grounded in W3C standards

Date: 2026-12-01 · Status: design note, pre-proposal · REVISED after Rule-of-5 review (same day; verdict NEEDS_REVISION → revisions applied; 4 CRITICAL/HIGH findings REVIEW_REQUIRED, verified mechanically against the corpus) · Tickets: specodelic-lksd, specodelic-a950, specodelic-pxjn (+ new W3C-projections ticket) · Related: specodelic-hh64, specodelic-20q3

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
  corpus-wide — zero new **id-resolution** code (resolution reused; the
  schema/parser/lint deltas are real and inventoried below).
- v1 restriction: all four cells cite OWN-FILE rows only (cross-file typed
  refs are corpus-wide, but the view projects one file's machine — a
  foreign frame has no lifeline; cross-file stays future).
- `on` names TRANSITIONS. SCXML-style event terms are a separate, deferred
  column — do not conflate the two (multiple transitions may later share
  one trigger; nothing in v1 needs that).

### Format delta inventory (new code IS involved — count it)

1. New row kind `scenario_binding` declared in the Schema-as-data
   (`row_shape_closed` reads field sets from it — an undeclared column is
   a lint failure).
2. Four new Reference Typing rows: given→State, on→Transition,
   asserts→State, verifies→Constraint (all own-file).
3. Parser support for the table + rows.
4. Format-doc sync: the Reference Typing table in the format doc must
   equal the Schema value row (`linter.schema_matches_typing_table`).
5. New lint rules (see §3): slug↔heading correspondence, binding-ref
   resolution (reuses total_refs machinery), file-scope coverage,
   unbound-scenario hint.
6. Single-root scope decision: binding rows are leaves referencing
   own-file rows (like guards — outbound edges, no reachability path).

### Slug canonicalization (pinned in ONE place)

Binding rows key scenarios by slug. The slug algorithm currently lives
implicitly in espectacular's contract-TOML naming (title → lowercase,
space→hyphen). The format spec change must pin THE canonicalization so
spk and espectacular cannot drift; new lint rule
`scenario_binding_targets_declared_scenario`: every binding row's slug
must match exactly one `#### Scenario:` heading in the same file
(verified: 687 scenario blocks exist; all carry an EARS-style trigger
bullet, so the heading is the stable join key).
- Column semantics (Reference-Typing typed fields, house style):
  - `given` → State (optional; "in state X")
  - `on` → Transition (optional; the action(s) the scenario fires)
  - `asserts` → State (resulting state(s))
  - `verifies` → Constraint (what the scenario claims to check)
- Conservative: the whole table is optional per file; absent table = file
  opts out (advisory hint, like unannotated scenarios). Placement (end of
  Requirements, one table per file) is PROVISIONAL — see open question 1.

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
advisory→`sh:Warning` — which mirrors the linter's existing
failure/warnings channel split; extension_point→`sh:Info` is an ADDITION
(extension points fire no findings today — nothing in the current channel
split corresponds). The coverage rule (below) is SHACL's "shape targets
nothing" failure, scenario-flavored. Adopting the vocabulary aligns kinds
with a standard even if we never emit SHACL.

**RDF 1.1 Turtle** — projection format: `spk graph --format turtle` emits
the typed reference graph as triples (row ids as IRIs `spk:<file>.<row>`;
predicates from the Reference Typing table: tracesTo, derivesFrom, observes,
asserts, verifies, …). Benefits: SPARQL answers ad-hoc corpus questions
without new code; standard SHACL engines can validate emitted shapes. The
TSV edge list remains the single projection boundary — Turtle is another
derived view (`derived_views_only` respected).

### 3. The compliance pipeline (what "matching" becomes)

1. **Lint** (structural, new rules, advisory-first):
   - binding slug matches exactly one `#### Scenario:` heading in the
     owning file (no silent no-op bindings — see slug section above)
   - binding refs resolve + kind-compatible (reuse existing rules;
     existence only — NOT reachability: the format declares no initial
     state, so "reachable in the machine" is undefined; SCXML has
     `<initial>`, we don't. Initial-state declaration is future SCXML
     alignment, not v1.)
   - coverage (FILE-SCOPE in v1): per scenario,
     `verifies ∩ owning-file Constraints ≠ ∅` — a scenario verifying
     nothing checkable is the same failure shape as an unconsulted
     checklist item. (REVISION: the original requirement-scoped rule is
     NOT computable — requirement headers carry no ids (204 headers,
     zero `[[req.*]]` links corpus-wide) and constraints trace only to
     the intent. Requirement-scoped coverage needs requirement ids: a
     format revision, filed as the named follow-up ticket.)
   - unbound-scenario hint: in a file that CARRIES a bindings table, each
     scenario without a binding row gets a per-scenario advisory hint —
     partial annotation must be visible, never silently complete-looking
2. **Project**: `spk graph --view scenario <slug>` — PARSE-LEVEL
   projection (graph.spec's boundary: "requires parsed, not linted"), NOT
   a lint-gated transform. Rationale: the view is an authoring aid,
   consulted mid-change when lint is expectedly red; a lint-gated view
   could never render a dangling binding, making the red-dashed acceptance
   unreachable (corpus_scope_operational would refuse the corpus first).
   given-state → highlighted transitions → asserted states; `verifies`
   constraints as precondition frames; dangling refs red-dashed, no
   phantom nodes (reachable precisely BECAUSE the boundary is
   parse-level). Deterministic, build-time, never committed.
3. **Correspondence stays separated**: spec bindings say what a scenario
   *exercises* (behavior truth, spk's beat); espectacular contract TOMLs
   say which *tests* pin it (test truth, ah's beat). Neither parses prose.

### 4. Future (named, not specced)

- Model-checker trace vs scenario binding comparison (stateright
  counterexample traces already name transitions + violated invariant — a
  scenario binding is nearly a trace oracle).
- `on`/event column if shared-trigger semantics ever matter.

## Ticket impact (post-review)

- **lksd**: pivoted — bindings live in the spec (§1), not contract TOMLs.
  Review adds to its scope: format delta inventory items (schema row kind,
  Reference Typing rows, doc-sync) and the slug↔heading rule.
- **a950**: simpler — view consumes spec bindings + projection directly;
  the ah-export-vs-spk-render question dissolves. Review pins the
  boundary: parse-level projection, not lint-gated transform (this is what
  makes the red-dashed dangling acceptance renderable).
- **pxjn**: coverage rule is a spk lint rule (advisory), FILE-SCOPED in
  v1; requirement-scoped coverage is the follow-up motivating requirement
  ids (new ticket).
- **hh64, 20q3**: unchanged, orthogonal (test-binding topology).
- **3x5l**: W3C projections (SCXML + Turtle compile/graph targets, SHACL
  severity vocabulary) — review adds: pin the SCXML effect encoding for
  `emits` (name the element) in the ticket's acceptance.
- NEW (review): requirement-ids ticket — the format revision that unlocks
  requirement-scoped coverage.

## Revision 2 — post-adversarial-evaluation (2026-12-01)

Adversarial stakeholder evaluation (three-tier) ran against this design;
survivability BRITTLE, three kill risks. Fixes applied to the ticket set:

1. **Provenance grading** (Tiger 1 / View-Truster): binding rows gain an
   optional `status` cell (draft | confirmed, default draft) IN V1 — cheap
   now, a 687-row migration later. The scenario card renders drafts hatched
   + badged; the view visibly grades its own confidence. (lksd + a950)
2. **Conform reconciliation** (Tiger 2 / divergent ledgers): bindings are
   the CLAIM, conform verdict records are the EVIDENCE (verification-claims
   pattern); divergence = advisory naming both. Deliberately NO
   prose-similarity checking — drift is detected via evidence, not NLP.
   New ticket specodelic-vkxv. ALSO: the nearest prior art was `conform`
   (structured oracle scenario records vs executable Model claims) — found
   by the evaluation, now reconciled instead of duplicated.
3. **Saturation guard** (Green-Washer): verifies citing >~40% of the
   file's constraints (constant pinned in proposal) or on citing every
   transition ⇒ advisory 'uninformative binding'. (pxjn)
4. **Binding-on-touch policy** (Elephant / stalled corpus): adoption
   engine changes from waves to 'a Model-touching change annotates the
   scenarios it touches, same change, draft status OK'. Wave 1 re-scoped
   to hub scenarios (≥10 of 29, selected by Model-traced requirements +
   top fan-in). (wlkt.1 + wlkt.2)
5. **Lazy resolution** (lint hot path): bindings lint-walked only in
   table-carrying files. (lksd design constraint)
6. **Scenario card unification** (Council consensus / 7th mechanism): the
   view joins bindings (claim) + archetype (class) + conform verdict
   (evidence) + contract tests (test truth) — bindings become a join key
   over existing mechanisms, not a parallel registry. (a950 re-scope)

Prior-art investigation inputs (verified in-repo): conform (nearest
neighbor), Properties derives_from+generators, espectacular archetypes
(PF/SA/BP/CE/NR — SA overlaps on/asserts semantics), ah sync (machine-
derived contracts from Properties rows), kernel bindings, graph views.
External (unverified, from knowledge): Gherkin/Cucumber, ReqIF/DOORS,
SysML v2 verify/satisfy, GSN, SCXML/SHACL/RDF (adopted as anchors).

## Open questions (for the human) — each with the author's lean

1. Bindings table placement: one table at end of Requirements vs inline
   under each scenario? **Lean: end-of-Requirements single table** — the
   checklist-mapping precedent (one manifest keyed by item id), and it
   keeps the binding layer visually separate from prose (matching its
   data-not-prose role).
2. Required-ness: table optional with advisory hint vs required per file?
   **Lean: optional + advisory** — the corpus is at 0% today; a required
   table reds every file on landing day (pxjn's original rationale), and
   the unbound-scenario hint makes adoption visible per capability so
   escalation can be decided on rollout data.
3. `spk:` IRI prefix — namespace decision. **Lean: punt to the openspec
   change proposal** but decide it THERE (not deferred past it): the
   Turtle target needs a stable scheme before `--format turtle` ships;
   propose `https://specodelic.dev/ns/<rev>/` versioned with the format
   revision, so predicates are unambiguous across revisions.
