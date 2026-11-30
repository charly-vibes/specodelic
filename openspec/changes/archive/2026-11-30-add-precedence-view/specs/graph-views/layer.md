---
id: graph.views.layer
kind: intent
statement: "WHEN the graph artifact is derived, THE graph-views capability SHALL emit a deterministic edge-list projection with canonical ids and annotated typing violations from any specodelic-compliant corpus, SHALL derive per-file state-machine, file-level traceability, and revision-labeled schema views from that artifact plus the lint-gated acset Schema value and the format revision marker alone, SHALL render folded per-file state-machine views (spk graph --view states) with fan-in counted over distinct source transitions, SHALL render cross-machine precedence views (spk graph --view precedence) in which State-target guards are arrows and Constraint-target guards are precondition frames, and SHALL annotate dangling references in every view — never from prose, never a view cleaner than its artifact."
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
| canonical_ids            | invariant | `every edge-list endpoint is a canonical node ID (intent ID or qualified row ID) value; display labels (e.g. `refactor (intent)`-style label-qualified nodes) never appear in the projection — normalization happens at or before projection`                                                                 | [[graph.views.layer]]  |
| deterministic_projection | invariant | `re-running the projection over an unchanged corpus produces a byte-identical edge list — rows sorted, no timestamps, no iteration-order leakage`                                                                                                                        | [[graph.views.layer]]  |
| violations_annotated     | invariant | `every violation in the graph artifact appears as an annotation row in the edge list; a view rendered from a corpus with violations is never silently clean — dashed/annotated rendering is mandatory, omission forbidden`                                                | [[graph.views.layer]]  |
| derived_views_only       | invariant | `corpus views consume only graph artifacts; the schema view consumes only a versioned export of the lint-gated acset Schema value and format revision; no view parses prose, re-walks markdown, or embeds hand-authored structure`                                                                                            | [[graph.views.layer]]  |
| build_time_generation    | invariant | `rendered views are generated into the docs build at build time and never committed; no hand-edit path exists, so graph_is_derived_not_authored holds by construction and no staleness check is needed`                                                                    | [[graph.views.layer]]  |
| empty_corpus_valid       | invariant | `spk graph --format edges over any parseable corpus — including a directory with zero spec files, or a single intent with no cross-file edges — exits 0 and emits a well-formed (possibly empty) row set: graph extraction requires parsed, not linted (openspec/specs/graph/spec.md's scope note); rendered views are transform-level and additionally gated by corpus_scope_operational — an intentless corpus is refused there with a remediation hint, never silently rendered`                                                        | [[graph.views.layer]]  |
| corpus_scope_operational | invariant | `a corpus is in scope iff spk lint over it reports no invariant-rule findings and ≥1 intent file parses; corpora failing this (e.g. openspec-layout repositories) are out of scope until a parse-boundary adapter change lands — no view special-cases them`                                | [[graph.views.layer]]  |
| transitions_fold_to_edges | invariant | every transition row's `transitions.from`, `transitions.to`, and `transitions.guard` edge rows render as ONE solid labeled edge (`transition id (guard citations)`) in the transition's owning file's subgraph, with canonical node ids throughout and no raw field edges exposed | [[graph.views.layer]] |
| fan_in_distinct_sources | invariant | a state's `(fan-in N)` suffix counts DISTINCT source transitions — a transition whose from- and to-edges land on the same state counts once (specodelic-3xc) | [[graph.views.layer]] |
| violations_and_dangling_annotated | invariant | typing violations render as red-dashed annotated elements; dangling references render as red-dashed elements naming the unresolved target; a half-folded transition (undeclared from/to cell) draws no solid edge and no phantom state node — a slice render never reads as if a guard were absent | [[graph.views.layer]] |
| states_view_shape | invariant | a corpus with no transition edges renders the labeled `no_states` element and exits 0; re-running over an unchanged corpus is byte-identical; exit codes otherwise inherit the projection `exit_code_mapping` | [[graph.views.layer]] |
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
|-------------|-------------|-------------|-------------------------------------------------------------------------------------------|
| approve     | proposed    | approved    | [[graph.views.layer.process_lifecycle]] ∧ `proposal reviewed and approved by the maintainer`  |
| implement   | approved    | implemented | [[graph.views.layer.process_lifecycle]] ∧ `all tasks.md items complete; spk lint, transform tests, and openspec validate --strict pass`  |
| archive     | implemented | archived    | [[graph.views.layer.process_lifecycle]] ∧ `just archive-change id=add-precedence-view ran with the dual-format recipe`  |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| ids_never_labels | unit | [[graph.views.layer.canonical_ids]] | `corpus_parsed_then_projected()` | `no TSV field matches a label-qualified node pattern` |
| process_lifecycle_checked | unit | [[graph.views.layer.process_lifecycle]] | `lifecycle_model_present()` | `check(file) == passed` |
| rerun_byte_identical          | unit | [[graph.views.layer.deterministic_projection]] | `same_corpus_projected_twice()`                       | `both runs byte-identical; also holds across invocation order of files`   |
| violations_survive_projection | unit | [[graph.views.layer.violations_annotated]]    | `corpus_with_known_typing_violations()`               | `edge list contains one annotation row per violation, none missing`       |
| clean_corpus_no_annotations   | unit | [[graph.views.layer.violations_annotated]]    | `lint_clean_corpus()`                                 | `edge list contains zero annotation rows`                                 |
| views_from_artifact_only      | unit | [[graph.views.layer.derived_views_only]]      | `view_rendered_with_prose_perturbation()`             | `rendered view byte-identical after perturbing prose blocks`              |
| schema_view_revision_labeled  | unit | [[graph.views.layer.derived_views_only]]      | `schema_value_rendered()`                         | `schema view names the format revision it was derived from`               |
| build_output_not_committed    | unit | [[graph.views.layer.build_time_generation]]   | `docs_build_completed()`                              | `git status clean — no rendered artifact tracked or staged`               |
| empty_corpus_projection       | unit | [[graph.views.layer.empty_corpus_valid]]      | `directory_with_zero_spec_files()`                    | `projection exits 0 with empty output — the view half is governed by corpus_scope_operational (an intentless corpus is refused: out_of_scope_refused)` |
| single_intent_sane            | unit | [[graph.views.layer.empty_corpus_valid]]      | `corpus_with_one_intent_no_cross_file_edges()`        | `file-level view renders one node; no crash`                              |
| out_of_scope_refused          | unit | [[graph.views.layer.corpus_scope_operational]] | `corpus_with_invariant_findings_or_no_intents()`      | `transform exits non-zero with a remediation hint naming the failed gate` |
| transitions_folded_checked | unit | [[graph.views.layer.transitions_fold_to_edges]] | `corpus_with_guarded_transition()` | `render contains one solid edge `f1.s1 -->|"f1.t1 (f1.c1)"| f1.s2` ∧ zero `transitions.from` field edges` |
| fan_in_checked | unit | [[graph.views.layer.fan_in_distinct_sources]] | `self_loop_plus_second_transition()` | `state renders (fan-in 2), not 3` |
| dangling_checked | unit | [[graph.views.layer.violations_and_dangling_annotated]] | `refactor_slice_without_graph()` | `render carries a red-dashed element naming graph.queryable ∧ no unguarded folded arrow` |
| empty_and_deterministic_checked | unit | [[graph.views.layer.states_view_shape]] | `transition_free_corpus_rendered_twice()` | `render_1 == render_2 == the labeled no_states element` |
| state_guard_arrows_checked | unit | [[graph.views.layer.state_guards_are_arrows]] | `corpus_with_parsed_and_queryable_guards()` | `arrows(view) == {specodelic→orchestrate, specodelic→graph, graph→refactor} ∧ every arrow label names its guarded transition id` |
| constraint_guard_frames_checked | unit | [[graph.views.layer.constraint_guards_are_frames]] | `live_corpus_rendered()` | `rename's lifeline carries 2 precondition frames ∧ zero arrows between rename and either linter file` |
| dangling_guard_checked | unit | [[graph.views.layer.dangling_guard_annotated]] | `refactor_slice_without_graph()` | `render contains one red-dashed element naming graph.queryable ∧ no refactor precedence arrow` |
| precedence_shape_checked | unit | [[graph.views.layer.precedence_view_shape]] | `guard_free_corpus_rendered_twice()` | `render_1 == render_2 == the labeled no_precedence element` |
