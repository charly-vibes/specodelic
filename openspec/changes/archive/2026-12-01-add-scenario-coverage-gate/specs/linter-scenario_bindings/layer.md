---
id: linter.scenario_bindings.layer
kind: intent
statement: "WHEN a spec file is linted, THE linter SHALL fire scenario_binding_targets_declared_scenario on every binding row whose id slugifies to no — or to more than one — `#### Scenario:` heading of the same file under the one pinned canonicalization, SHALL fire scenario_binding_refs_own_file on every binding-cell reference that resolves only outside the row's own file, SHALL warn scenario_binding_covers_constraint on every binding row whose verifies cell cites no Constraint row of its own file, SHALL warn scenario_binding_unbound_scenario once per declared scenario with no binding row in table-carrying files and scenario_binding_table_absent exactly once on a table-less file, SHALL warn scenario_binding_uninformative on a binding whose verifies cites more than 40% of the file's Constraint rows (distinct_cited * 5 > total * 2) or whose on cell cites every declared Transition, SHALL compose with total_refs and ref_kind_compatible without double-reporting, SHALL walk binding rows in no file that carries no such table, and SHALL keep every scenario-binding finding and hint on the warnings channel with exit 0 — never on the issues channel."
---

<!-- Error labels are file-id-namespaced (error-contract): an error
(effect) Constraint's expr reads `<owning-file-id>.<variant_head>(field, …)`
and the owning id is THIS file's own id — `linter.scenario_bindings.layer`
while the layer rides the change; the archive companion re-keys that
namespace to the deployed spec id when it attaches the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| slug_join_key | invariant | `every binding row's id is the slug of exactly one `#### Scenario:` heading in the binding row's own file, under the one pinned canonicalization — a slug matching zero headings is a labeled finding (a silent no-op binding is a lie), and a slug matching more than one is a labeled finding naming every candidate heading (a silent double-bind is a worse lie)` | [[linter.scenario_bindings.layer]] |
| own_file_scope | invariant | `every `[[link]]` in a binding row's given/on/asserts/verifies cell resolves in the binding row's own file — the scenario view projects one file's machine, a foreign frame has no lifeline, and cross-file bindings stay a named future (Revision 23 pins the restriction; lifting it is its own revision)` | [[linter.scenario_bindings.layer]] |
| lazy_resolution | invariant | `binding rows are walked only in files carrying a `### Scenario bindings` table — a table-less file parses zero binding rows and reports zero scenario-binding findings; adoption is per file` | [[linter.scenario_bindings.layer]] |
| coverage_own_file | invariant | `every binding row's verifies cell cites at least one Constraint row of the binding row's own file (bare id, file-qualified <intent-id>.<id>, or a member of either) — an empty verifies cell or a states-only binding leaves the compliance claim unchecked; FILE-SCOPED v1 is pinned: citing an unrelated own constraint passes by construction, and requirement-scoped matching is ticket specodelic-dsyk` | [[linter.scenario_bindings.layer]] |
| rollout_meter | invariant | `a file with no ### Scenario bindings table gets exactly ONE scenario_binding_table_absent hint; a table-carrying file gets exactly one scenario_binding_unbound_scenario hint per declared scenario slug with no binding row — never both channels of the meter for one file` | [[linter.scenario_bindings.layer]] |
| saturation_pinned | invariant | `a binding is uninformative when distinct own Constraint rows cited * 5 > total Constraint rows * 2 (strictly more than 40%, integer arithmetic, never floats — 1-2 constraint rows make any citation saturating, 3 rows make one citation clean), or its on cell cites EVERY declared Transition of a non-empty Model; both arms together fire ONE advisory naming the scenario` | [[linter.scenario_bindings.layer]] |
| advisory_channel | invariant | `all four coverage-gate rules render on the warnings channel with exit 0 and are never counted by Report::failures — the issues channel, the strict lint baseline gate (issues only), and every checker verdict stay untouched` | [[linter.scenario_bindings.layer]] |
| composition_not_duplication | invariant | `resolution and target-kind of binding-cell references stay total_refs / ref_kind_compatible's beat — neither the slug and own-file rules nor the coverage-gate family ever re-reports a dangling or wrong-kind target` | [[linter.scenario_bindings.layer]] |
| finding_reported | effect | `linter.scenario_bindings.layer.finding_reported(rule, subject) — every scenario-binding violation renders as one labeled Issue naming the rule id, the file, and the offending row or scenario, and every coverage-gate advisory renders as one labeled warning, each on its pinned channel with exit 0` | [[linter.scenario_bindings.layer]] |

## Model

### States

- `unwalked`
- `walked_clean`
- `violations_reported` (emits: `[[linter.scenario_bindings.layer.finding_reported]]`)

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| walk_table | unwalked | walked_clean | `the file carries a `### Scenario bindings` table ∧ every binding row's id slug-matches exactly one own `#### Scenario:` heading ([[linter.scenario_bindings.layer.slug_join_key]]) ∧ every binding-cell link resolves own-file ([[linter.scenario_bindings.layer.own_file_scope]]) ∧ every binding row's verifies cites an own-file Constraint ([[linter.scenario_bindings.layer.coverage_own_file]]) ∧ every declared scenario has a binding row and no binding saturates ([[linter.scenario_bindings.layer.saturation_pinned]])` |
| report_violations | unwalked | violations_reported | `the file carries a `### Scenario bindings` table ∧ ¬(every binding row's id slug-matches exactly one own `#### Scenario:` heading ∧ every binding-cell link resolves own-file ∧ every binding row's verifies cites an own-file Constraint ∧ every declared scenario has a binding row and no binding saturates)` |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| slug_without_heading_fires | unit | [[linter.scenario_bindings.layer.slug_join_key]] | `binding_row_with_typo_slug()` | `rule_fired(spec, "scenario_binding_targets_declared_scenario")` |
| ambiguous_slug_fires_once | unit | [[linter.scenario_bindings.layer.slug_join_key]] | `two_headings_sharing_one_slug()` | `exactly one finding naming the row and both headings` |
| slug_match_passes | unit | [[linter.scenario_bindings.layer.slug_join_key]] | `binding_row_matching_one_heading()` | `lint_clean(spec)` |
| foreign_ref_fires | unit | [[linter.scenario_bindings.layer.own_file_scope]] | `binding_cell_citing_foreign_row()` | `rule_fired(spec, "scenario_binding_refs_own_file")` |
| own_ref_passes | unit | [[linter.scenario_bindings.layer.own_file_scope]] | `binding_cell_citing_own_row()` | `lint_clean(spec)` |
| table_less_files_silent | unit | [[linter.scenario_bindings.layer.lazy_resolution]] | `corpus_of_table_less_files()` | `zero scenario-binding findings, exit 0` |
| table_carrying_file_fully_walked | unit | [[linter.scenario_bindings.layer.lazy_resolution]] | `one_table_with_two_violations_among_51_clean_files()` | `exactly two findings, both in the carrying file` |
| dangling_ref_not_doubled | unit | [[linter.scenario_bindings.layer.composition_not_duplication]] | `binding_cell_citing_absent_row()` | `exactly one total_refs finding; zero own-file findings` |
| wrong_kind_not_doubled | unit | [[linter.scenario_bindings.layer.composition_not_duplication]] | `binding_cell_citing_wrong_kind_row()` | `exactly one ref_kind_compatible finding; zero own-file findings` |
| violation_labeled | unit | [[linter.scenario_bindings.layer.finding_reported]] | `corpus_with_binding_violations()` | `every finding names rule id, file, and binding row id` |
| states_only_binding_warns | unit | [[linter.scenario_bindings.layer.coverage_own_file]] | `states_only_binding_with_own_constraints()` | `rule_fired(spec, "scenario_binding_covers_constraint") naming the scenario` |
| real_verifies_passes | unit | [[linter.scenario_bindings.layer.coverage_own_file]] | `binding_row_citing_own_constraint()` | `zero coverage warnings for that row` |
| unbound_scenario_hints_once | unit | [[linter.scenario_bindings.layer.rollout_meter]] | `one_binding_row_two_headings()` | `exactly one unbound_scenario hint, zero table_absent hints` |
| table_less_file_hints_once | unit | [[linter.scenario_bindings.layer.rollout_meter]] | `corpus_of_table_less_files()` | `exactly one table_absent hint per file, exit 0` |
| saturated_verifies_warns | unit | [[linter.scenario_bindings.layer.saturation_pinned]] | `single_constraint_file_with_cited_binding()` | `exactly one uninformative warning naming the scenario` |
| every_transition_cited_warns | unit | [[linter.scenario_bindings.layer.saturation_pinned]] | `on_cell_citing_all_transitions()` | `exactly one uninformative warning naming the scenario` |
| proportionate_binding_passes | unit | [[linter.scenario_bindings.layer.saturation_pinned]] | `three_constraints_one_cited_partial_on()` | `zero saturation warnings` |
| advisories_never_gate | unit | [[linter.scenario_bindings.layer.advisory_channel]] | `corpus_firing_every_coverage_rule()` | `issues empty, failures() == 0, all rules on warnings, exit 0` |
| refs_not_doubled | unit | [[linter.scenario_bindings.layer.composition_not_duplication]] | `binding_cell_citing_absent_or_wrong_kind_row()` | `exactly the generic rule fires, never a coverage-gate duplicate` |

## Requirements

### Requirement: Binding slugs name declared scenarios

The linter SHALL fire `scenario_binding_targets_declared_scenario` on
every binding row whose `id` is not the slug — under the one pinned
canonicalization — of exactly one `#### Scenario:` heading in the
binding row's own file.

#### Scenario: Slug without a heading fires

- **WHEN** `binding_row_with_typo_slug()`
- **THEN** `rule_fired(spec, "scenario_binding_targets_declared_scenario")`
- **VERIFIES** [[linter.scenario_bindings.layer.slug_without_heading_fires]]

#### Scenario: Exactly one match passes

- **WHEN** `binding_row_matching_one_heading()`
- **THEN** `lint_clean(spec)`
- **VERIFIES** [[linter.scenario_bindings.layer.slug_match_passes]]

### Requirement: Binding references stay in the owning file

The linter SHALL fire `scenario_binding_refs_own_file` on every
binding-cell reference that resolves only outside the row's own file.

#### Scenario: Foreign frame fires

- **WHEN** `binding_cell_citing_foreign_row()`
- **THEN** `rule_fired(spec, "scenario_binding_refs_own_file")`
- **VERIFIES** [[linter.scenario_bindings.layer.foreign_ref_fires]]

### Requirement: Binding rows are walked only where the table lives

The linter SHALL walk binding rows only in files that carry a
`### Scenario bindings` table.

#### Scenario: Table-less corpus stays silent

- **WHEN** `corpus_of_table_less_files()`
- **THEN** `zero scenario-binding findings, exit 0`
- **VERIFIES** [[linter.scenario_bindings.layer.table_less_files_silent]]

### Requirement: Every binding verifies a constraint of its own file

The linter SHALL warn `scenario_binding_covers_constraint` on every
binding row whose `verifies` cell cites no Constraint row of its own
file (FILE-SCOPED v1, pinned).

#### Scenario: States-only binding warns

- **WHEN** `states_only_binding_with_own_constraints()`
- **THEN** `rule_fired(spec, "scenario_binding_covers_constraint") naming the scenario`
- **VERIFIES** [[linter.scenario_bindings.layer.states_only_binding_warns]]

#### Scenario: A real verifies citation passes

- **WHEN** `binding_row_citing_own_constraint()`
- **THEN** `zero coverage warnings for that row`
- **VERIFIES** [[linter.scenario_bindings.layer.real_verifies_passes]]

### Requirement: Unbound scenarios are metered as advisory hints

The linter SHALL warn `scenario_binding_table_absent` exactly once on a
table-less file and `scenario_binding_unbound_scenario` once per
unbound scenario in table-carrying files.

#### Scenario: A table-less file hints once

- **WHEN** `corpus_of_table_less_files()`
- **THEN** `exactly one table_absent hint per file, exit 0`
- **VERIFIES** [[linter.scenario_bindings.layer.table_less_file_hints_once]]

#### Scenario: One bound row for two headings hints once

- **WHEN** `one_binding_row_two_headings()`
- **THEN** `exactly one unbound_scenario hint, zero table_absent hints`
- **VERIFIES** [[linter.scenario_bindings.layer.unbound_scenario_hints_once]]

### Requirement: A binding that claims everything is uninformative

The linter SHALL warn `scenario_binding_uninformative` under the pinned
saturation comparison or the every-Transition on arm.

#### Scenario: Saturated verifies warns

- **WHEN** `single_constraint_file_with_cited_binding()`
- **THEN** `exactly one uninformative warning naming the scenario`
- **VERIFIES** [[linter.scenario_bindings.layer.saturated_verifies_warns]]

#### Scenario: Every transition cited warns

- **WHEN** `on_cell_citing_all_transitions()`
- **THEN** `exactly one uninformative warning naming the scenario`
- **VERIFIES** [[linter.scenario_bindings.layer.every_transition_cited_warns]]

#### Scenario: A proportionate binding passes

- **WHEN** `three_constraints_one_cited_partial_on()`
- **THEN** `zero saturation warnings`
- **VERIFIES** [[linter.scenario_bindings.layer.proportionate_binding_passes]]

### Requirement: Coverage findings never gate

The linter SHALL keep all four findings on the warnings channel, exit
0, never on the issues channel.

#### Scenario: The advisories stay on the warnings channel

- **WHEN** `corpus_firing_every_coverage_rule()`
- **THEN** `issues empty, failures() == 0, all rules on warnings, exit 0`
- **VERIFIES** [[linter.scenario_bindings.layer.advisories_never_gate]]
