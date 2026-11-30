---
id: graph.views.layer
kind: intent
statement: "WHEN the graph artifact is derived, THE states view SHALL render per owning file a folded state machine in which each transition's from, to, and guard edge rows collapse onto one labeled solid edge with canonical ids, and SHALL count fan-in over distinct source transitions, annotate violations and dangling references, and render the labeled no_states element for a transition-free corpus — a view never cleaner than its artifact."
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
| transitions_fold_to_edges | invariant | every transition row's `transitions.from`, `transitions.to`, and `transitions.guard` edge rows render as ONE solid labeled edge (`transition id (guard citations)`) in the transition's owning file's subgraph, with canonical node ids throughout and no raw field edges exposed | [[graph.views.layer]] |
| fan_in_distinct_sources | invariant | a state's `(fan-in N)` suffix counts DISTINCT source transitions — a transition whose from- and to-edges land on the same state counts once (specodelic-3xc) | [[graph.views.layer]] |
| violations_and_dangling_annotated | invariant | typing violations render as red-dashed annotated elements; dangling references render as red-dashed elements naming the unresolved target; a half-folded transition (undeclared from/to cell) draws no solid edge and no phantom state node — a slice render never reads as if a guard were absent | [[graph.views.layer]] |
| states_view_shape | invariant | a corpus with no transition edges renders the labeled `no_states` element and exits 0; re-running over an unchanged corpus is byte-identical; exit codes otherwise inherit the projection `exit_code_mapping` | [[graph.views.layer]] |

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
| archive     | implemented | archived    | [[graph.views.layer.process_lifecycle]] ∧ `just archive-change id=add-states-view ran with the dual-format recipe`  |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| transitions_folded_checked | unit | [[graph.views.layer.transitions_fold_to_edges]] | `corpus_with_guarded_transition()` | `render contains one solid edge `f1.s1 -->|"f1.t1 (f1.c1)"| f1.s2` ∧ zero `transitions.from` field edges` |
| fan_in_checked | unit | [[graph.views.layer.fan_in_distinct_sources]] | `self_loop_plus_second_transition()` | `state renders (fan-in 2), not 3` |
| dangling_checked | unit | [[graph.views.layer.violations_and_dangling_annotated]] | `refactor_slice_without_graph()` | `render carries a red-dashed element naming graph.queryable ∧ no unguarded folded arrow` |
| empty_and_deterministic_checked | unit | [[graph.views.layer.states_view_shape]] | `transition_free_corpus_rendered_twice()` | `render_1 == render_2 == the labeled no_states element` |
| process_lifecycle_checked | unit | [[graph.views.layer.process_lifecycle]] | `lifecycle_model_present()` | `check(file) == passed` |
