---
id: linter.scenario_bindings.layer
kind: intent
statement: "WHEN a spec file carries a `### Scenario bindings` table, THE linter SHALL fire scenario_binding_targets_declared_scenario on every binding row whose id slugifies to no — or to more than one — `#### Scenario:` heading of the same file under the one pinned canonicalization, SHALL fire scenario_binding_refs_own_file on every binding-cell reference that resolves only outside the row's own file, SHALL compose with total_refs and ref_kind_compatible without double-reporting, and SHALL walk binding rows in no file that carries no such table."
---

<!-- Error labels are file-id-namespaced (error-contract): an error
(effect) Constraint's expr reads `<owning-file-id>.<variant_head>(field, …)`
and the owning id is THIS file's own id — `linter.scenario_bindings.layer`
while the layer rides the change; the archive companion re-keys that
namespace to the deployed spec id when it attaches the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| slug_join_key | invariant | `every binding row's id is the slug of exactly one `#### Scenario:` heading in the binding row's own file, under the one pinned canonicalization (lowercase every alphanumeric; every run of non-alphanumeric characters → one hyphen; trim edge hyphens) — a slug matching zero headings is a labeled finding (a silent no-op binding is a lie), and a slug matching more than one is a labeled finding naming every candidate heading (a silent double-bind is a worse lie)` | [[linter.scenario_bindings.layer]] |
| own_file_scope | invariant | `every `[[link]]` in a binding row's given/on/asserts/verifies cell resolves in the binding row's own file — the scenario view projects one file's machine, a foreign frame has no lifeline, and cross-file bindings stay a named future (Revision 23 pins the restriction; lifting it is its own revision)` | [[linter.scenario_bindings.layer]] |
| composition_not_duplication | invariant | `resolution and target-kind of binding-cell references stay total_refs / ref_kind_compatible's beat (generic Schema-as-data consumers) — this checker never re-reports a dangling or wrong-kind target, and reports exactly one finding per distinct breach` | [[linter.scenario_bindings.layer]] |
| lazy_resolution | invariant | `binding rows are walked only in files carrying a `### Scenario bindings` table — a table-less file parses zero binding rows and reports zero scenario-binding findings; adoption is per file and the corpus's table-less files stay silent (Revision 23 lands with zero binding tables in the corpus)` | [[linter.scenario_bindings.layer]] |
| finding_reported | effect | `linter.scenario_bindings.layer.finding_reported(rule, row) — every scenario-binding violation renders as one labeled Issue naming the rule id, the file, and the binding row id, on the failure channel with a nonzero exit` | [[linter.scenario_bindings.layer]] |

## Model

### States

- `unwalked`
- `walked_clean`
- `violations_reported` (emits: `[[linter.scenario_bindings.layer.finding_reported]]`)

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| walk_table | unwalked | walked_clean | `the file carries a `### Scenario bindings` table ∧ every binding row's id slug-matches exactly one own `#### Scenario:` heading ([[linter.scenario_bindings.layer.slug_join_key]]) ∧ every binding-cell link resolves own-file ([[linter.scenario_bindings.layer.own_file_scope]])` |
| report_violations | unwalked | violations_reported | `the file carries a `### Scenario bindings` table ∧ ¬(every binding row's id slug-matches exactly one own `#### Scenario:` heading ∧ every binding-cell link resolves own-file)` |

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
