---
id: graph.views.layer
kind: intent
statement: "WHEN the graph artifact is derived, THE precedence view SHALL render every cross-file State-target guard as one precedence arrow between the two machines' lifelines, derived from the artifact's edge rows alone, and SHALL annotate Constraint-target guards as precondition frames and unresolvable guards as red-dashed dangling elements — a view never cleaner than its artifact."
---

<!-- Error labels are file-id-namespaced (error-contract): an error
(effect) Constraint's expr reads `<owning-file-id>.<variant_head>(field, …)`
and the owning id is THIS file's own id — `graph.views.layer.` — so a failure label
here reads `graph.views.layer.<variant_head>(field, …)`. The archive companion re-keys
that namespace to the deployed spec id when it attaches the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| process_lifecycle | invariant | `the capability advances through its declared lifecycle states under the repo's change process — each stage transition fires only when its stage gate holds` | [[graph.views.layer]] |
| state_guards_are_arrows | invariant | every cross-file `transitions.guard` edge row whose target kind is State renders exactly one precedence arrow from the target state's owning file to the guarded transition's owning file, labeled with both the target state id and the guarded transition id — the raw edge's direction flips, and the label carries both ids so the flip is auditable against `--format edges` | [[graph.views.layer]] |
| constraint_guards_are_frames | invariant | every cross-file guard edge row whose target kind is Constraint renders as a labeled precondition frame on the guarded file's lifeline and never as a precedence arrow — a Constraint citation asserts an invariant holds (always-or-never), and an arrow would assert an ordering the format does not specify | [[graph.views.layer]] |
| dangling_guard_annotated | invariant | every guard edge row whose target does not resolve in the rendered corpus renders as a red-dashed annotation element naming the unresolved target, and the guarded transition draws no precedence arrow — a slice render never reads as if a guard were absent (the states view's specodelic-szen contract class) | [[graph.views.layer]] |
| precedence_view_shape | invariant | a corpus with zero cross-file guard edges renders the labeled `no_precedence` element and exits 0; re-running over an unchanged corpus is byte-identical (sorted lifelines, sorted arrows, no timestamps) | [[graph.views.layer]] |

## Model

### States
- `proposed`
- `approved`
- `implemented`
- `archived`

### Transitions

| id          | from        | to          | guard                                                                                     |
|-------------|-------------|-------------|--------------------------------------------------------------------------------------------|
| approve     | proposed    | approved    | [[graph.views.layer.process_lifecycle]] ∧ `proposal reviewed and approved by the maintainer`  |
| implement   | approved    | implemented | [[graph.views.layer.process_lifecycle]] ∧ `all tasks.md items complete; spk lint, view tests, and openspec validate --strict pass`  |
| archive     | implemented | archived    | [[graph.views.layer.process_lifecycle]] ∧ `just archive-change id=add-precedence-view ran with the dual-format recipe`  |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| state_guard_arrows_checked | unit | [[graph.views.layer.state_guards_are_arrows]] | `corpus_with_parsed_and_queryable_guards()` | `arrows(view) == {specodelic→orchestrate, specodelic→graph, graph→refactor} ∧ every arrow label names its guarded transition id` |
| constraint_guard_frames_checked | unit | [[graph.views.layer.constraint_guards_are_frames]] | `live_corpus_rendered()` | `rename's lifeline carries 2 precondition frames ∧ zero arrows between rename and either linter file` |
| dangling_guard_checked | unit | [[graph.views.layer.dangling_guard_annotated]] | `refactor_slice_without_graph()` | `render contains one red-dashed element naming graph.queryable ∧ no refactor precedence arrow` |
| empty_and_deterministic_checked | unit | [[graph.views.layer.precedence_view_shape]] | `guard_free_corpus_rendered_twice()` | `render_1 == render_2 == the labeled no_precedence element` |
| process_lifecycle_checked | unit | [[graph.views.layer.process_lifecycle]] | `lifecycle_model_present()` | `check(file) == passed` |

## Requirements

### Requirement: Cross-machine precedence view

`spk graph --view precedence` SHALL render every cross-file guard edge
whose target is a State as one precedence arrow from the target state's
owning file to the guarded transition's owning file, labeled with the
target state id and the guarded transition id, derived from the graph
artifact alone.

#### Scenario: State guards render as precedence arrows

- **WHEN** the corpus carries `orchestrate.start_lint` guarded by
  `[[specodelic.parsed]]` and `refactor.analyze` guarded by
  `[[graph.queryable]]`
- **THEN** the view renders lifelines for specodelic, orchestrate,
  graph, and refactor, with an arrow specodelic→orchestrate labeled
  `reaches parsed — start_lint may fire` and an arrow graph→refactor
  labeled `reaches queryable — analyze may fire`
- **VERIFIES** [[graph.views.layer.state_guards_are_arrows]]

#### Scenario: Raw edge flip is auditable

- **WHEN** the precedence view is rendered next to `--format edges`
- **THEN** every arrow's label names the guarded transition id and the
  target state id of exactly one recorded `transitions.guard` edge row
- **VERIFIES** [[graph.views.layer.state_guards_are_arrows]]

### Requirement: Constraint-target guards render as frames, never arrows

A cross-file guard whose target is a Constraint SHALL render as a labeled
precondition frame on the guarded file's lifeline, never as a precedence
arrow — a Constraint citation asserts an invariant holds, which has no
position in time.

#### Scenario: Rename's checker citations are frames

- **WHEN** the view renders over the live corpus (rename's accept/reject
  transitions guard on `linter.graph_shape.acyclic` and
  `linter.referential_integrity.ref_resolves`)
- **THEN** rename's lifeline carries two precondition frames naming the
  checker constraints, and no arrow between rename and either linter file
- **VERIFIES** [[graph.views.layer.constraint_guards_are_frames]]

### Requirement: Dangling guards annotate, never silently clean

A cross-file guard whose target does not resolve in the rendered corpus
SHALL render as a red-dashed annotation element naming the unresolved
target (specodelic-szen contract class) — a slice render never reads as
if a guard were absent.

#### Scenario: Slice render annotates the missing target

- **WHEN** the view runs over a slice containing `refactor` but not
  `graph`
- **THEN** the output carries a red-dashed dangling element naming
  `graph.queryable`, and refactor's lifeline shows no precedence arrow
  for the unresolvable guard
- **VERIFIES** [[graph.views.layer.dangling_guard_annotated]]

### Requirement: Empty and deterministic projection

A corpus with zero cross-file guards SHALL render the labeled
`no_precedence` element and exit 0; re-running over an unchanged corpus
SHALL be byte-identical.

#### Scenario: Guard-free corpus

- **WHEN** the view runs over a corpus whose guard edges are all
  same-file
- **THEN** the output is the labeled `no_precedence` element and the
  command exits 0
- **VERIFIES** [[graph.views.layer.precedence_view_shape]]

#### Scenario: Byte-stable re-runs

- **WHEN** the view runs twice over an unchanged corpus
- **THEN** both outputs are byte-identical
- **VERIFIES** [[graph.views.layer.precedence_view_shape]]
