---
id: specodelic
kind: intent
statement: "THE specodelic SHALL represent a feature's intent, constraints, state model, and properties as one parseable markdown file conforming to a fixed schema."
---

# Specodelic

A feature's specification is a markdown file with YAML frontmatter, a fixed
set of tables, and wiki-link references between them. This file describes
that format's own constraints, lifecycle, and properties — it is a spec
written in the format, about the tool that checks it (see USAGE.md §0 for
the project/format/tool/subject terminology).

## Purpose

A feature's specification is a markdown file with YAML frontmatter, a fixed
set of tables, and wiki-link references between them. This file describes
that format's own constraints, lifecycle, and properties — it is a spec
written in the format, about the tool that checks it (see USAGE.md §0 for
the project/format/tool/subject terminology).

## Constraints

| id                      | kind      | expr                                                                    | traces_to        |
|--------------------------|-----------|----------------------------------------------------------------------------|-------------------|
| frontmatter_valid        | invariant | `frontmatter has id, kind, statement; kind ∈ {intent, profile}` — `profile` marks a domain pack (see [[packs]], Revision 14) | [[specodelic]]  |
| unique_id                | invariant | `∀ row ∈ file: unique(row.id)`                                             | [[specodelic]]  |
| total_refs               | invariant | `**kernel:** resolves(traces_to) ∧ resolves(derives_from) ∧ resolves(guard) ∧ resolves(supersedes) ∧ resolves(emits) ∧ resolves(satisfies) ∧ resolves(observes) ∧ resolves(uses) ∧ resolves(from) ∧ resolves(to)` — no dangling `[[...]]` | [[specodelic]]  |
| acyclic_traces           | invariant | `the traces_to/derives_from graph is a DAG`                                | [[specodelic]]  |
| guard_required           | invariant | `∀ transition: guard != null`                                              | [[specodelic]]  |
| ears_statement           | invariant | `intent.statement matches one of the 5 EARS patterns`                      | [[specodelic]]  |
| one_capability_per_row   | invariant | `no row.id joins two intents via "and"/"or"`                               | [[specodelic]]  |
| coverage                 | invariant | `**kernel:** ∀ c ∈ Constraint: ∃ p ∈ Property: p.derives_from == c`        | [[specodelic]]  |
| law_requires_cases       | invariant | `∀ property where kind == "law": the property's predicate enumerates its required cases in machine-findable **name:** case-label form, and the label set includes identity and associativity` — a floor, not a ceiling: a given law may require further named cases (e.g. unit, counit, naturality, triangle identity) in addition, as extra case labels in the same form; a prose mention of a case name is not an enumeration; Revision 21 adds the per-case body form beside the labels — a case may carry its own executable body under its case key (`**name::**`) followed by the fragment marker in fragment position, and the labels stay the enumeration of record: a body never adds a case, never renames one, and never replaces the label (specodelic.md Revision 21) | [[specodelic]]  |
| no_boolean_columns       | invariant | `schema defines no bool column type; states are named variants only`       | [[specodelic]]  |
| append_only_variants     | invariant | `∀ id-set S governed by 𝒦 — a variant-table's ids (chiefly States), a Constraint/Property row's own `kind` value-set, or the Reference Typing table's field set — across revisions r < r': S(r) ⊆ S(r'), grown only under a new Revision heading, never silently; an existing member's typing may narrow only in the same Revision that introduces the kind-split it depends on, and only if the narrowing invalidates nothing valid at r` | [[specodelic]]  |
| prose_untouched          | invariant | `parser never inspects rationale/description content`                      | [[specodelic]]  |
| model_present            | invariant | `[[model.state]] and [[model.transition]] sections both exist`             | [[specodelic]]  |
| no_counterexample        | invariant | `the selected model-check backend (see [[model_check]]) finds no violated invariant`                    | [[specodelic]]  |
| properties_pass          | invariant | `all compiled proptest! blocks pass`                                       | [[specodelic]]  |
| id_matches_file          | invariant | `frontmatter.id == expected_id_from_path(path)` — a file named `spec.md` derives its id from its PARENT DIRECTORY name; a file named `layer.md` derives the parent-directory id plus a `.layer` suffix (Revision 19); any other file from its own stem; `-` maps only to the namespace dot, `_` is preserved literally within a segment; a bare `spec.md` with no parent directory falls back to the stem. E.g. `linter-graph_shape.md` declares `id: linter.graph_shape`; `openspec/specs/ge-cli/spec.md` declares `id: ge.cli` (Revision 18); `openspec/changes/<id>/specs/cap-a/layer.md` declares `id: cap.a.layer` (Revision 19) | [[specodelic]]  |
| ref_kind_compatible      | invariant | `∀ ref: target.kind ∈ allowed_targets(field)` — see Reference Typing below | [[specodelic]]  |
| single_root_reachable    | invariant | `∀ constraint/property/state/transition row in file: the row reaches the file's own intent row through own-file primary linkage (traces_to/derives_from chains resolved within the file)` — cross-file typed edges (`guard` citations of foreign constraints, `satisfies`, `observes`) are outbound leaves, never reachability paths | [[specodelic]]  |
| every_state_used         | invariant | `∀ state: state appears as from or to in ≥ 1 transition`                   | [[specodelic]]  |
| every_transition_valid   | invariant | `**kernel:** ∀ t ∈ Transition: ¬(t.from == ⊥) ∧ ¬(t.to == ⊥)`              | [[specodelic]]  |
| constraint_kind_closed   | invariant | `∀ Constraint row: row.kind ∈ {invariant, advisory, effect, extension_point}` — see [[kinds.constraint_row_shape]] | [[specodelic]]  |
| property_kind_closed     | invariant | `∀ Property row: row.kind ∈ {unit, law}` — see [[kinds.property_row_shape]] | [[specodelic]]  |
| supersedes_acyclic       | invariant | `**kernel:** acyclic(supersedes)` — the supersedes graph alone (Constraint→Constraint, Property→Property) contains no cycle | [[specodelic]]  |

The four rows carrying the `**kernel:**` marker are this file's
executable slice — the min-expr kernel's closed atomic grammar
(`add-min-expr-kernel`), each backed by its own coverage property row.
The remaining data-dependent cells stay informal by recorded decision,
not by omission, and no new advisory class was invented to force them
in: `unique_id` (an id is not a schema morphism — uniqueness has no
acset-backed atomic), `guard_required` (¬(t.guard == ⊥) would conflate
prose-guard presence with absence), `every_state_used` (needs ∨,
outside the closed grammar), `acyclic_traces` (the union-graph DAG is
not expressible in the closed grammar — per-morphism acyclicity is a
strict weakening), and the kind-set/typing cells (outside the closed
grammar). A cell migrates only when a Revision widens the closed
grammar to carry it — a migration that would need a new advisory class
is a migration bug, not a corpus fact.

### Reference Typing

Which `kind` a reference field may point at — every reference field here
is a [typed foreign key](../../theory.md#typed-foreign-keys-generating-morphisms).
`ref_kind_compatible` is this table read as a constraint.

| Field         | Appears on  | Must resolve to |
|---------------|-------------|-------------------|
| `traces_to`   | Constraint  | Intent            |
| `derives_from`| Property    | Constraint, or the same Property when the deriving row is itself a `law` — a law derives from the top-level constraint **or law** it restates (e.g. the checker-file `*_naturality` laws deriving from `specodelic.rename_naturality`); the graph acyclicity invariant (`acyclic_traces`, which already includes `derives_from`) is what keeps this same-kind self-reference edge well-formed |
| `guard`       | Transition  | an invariant Constraint — or a State, the "has reached state X" pattern (Revision 12) — an `advisory` Constraint can never gate a transition, by typing, not by convention. A guard may be prose; when its gating condition corresponds to a declared constraint, the guard must cite it — a prose-only guard is machine-uninterpreted (the model-check backend reports `invariants_checked: []` — exploration-only, honestly, never counted as verified); when the guard's cited invariant Constraint carries a `**rust:**` fragment (Revision 15 — the marker lives on the Constraint's `expr` cell, never on the guard itself, which `fragment_guard_rejected` refuses), model_check's executable backend runs it natively and `no_counterexample` can be honestly earned |
| `from` / `to` | Transition  | State             |
| `supersedes`  | Constraint, Property | same kind as the row it appears on (Constraint→Constraint, Property→Property) |
| `emits`       | State       | Constraint, kind == `effect` only — a state's declared Moore-machine output; optional and absent on a state with no output of its own |
| `satisfies`   | Constraint, any file | Constraint, kind == `extension_point` only — one-directional, outbound from a *consumer's* file to a contract published elsewhere, possibly in a file the consumer's author never edits or fully reads. The row carrying `satisfies` still has its own ordinary `traces_to` pointing at its own file's Intent, so `single_root_reachable` needs no carve-out: `satisfies` is an extra outbound pointer, exactly like `guard` or `emits`, not a second reachability edge |
| `observes`    | Constraint, any file | Constraint, kind == `effect` only — a declared observable: an outbound pointer from the row that consumes/monitors the output to the effect row that publishes it, possibly cross-file. The row carrying `observes` still has its own ordinary `traces_to` pointing at its own file's Intent, so `single_root_reachable` needs no carve-out: `observes` is an extra outbound pointer, exactly like `guard`, `emits`, or `satisfies` — not a second reachability edge, and it joins no acyclic edge set (an observation claim is not a dependency; mutual cross-file observation is well-formed). Checking "every effect is observed" is `linter-observability.md`'s contract — advisory, never gating in this Revision |
| `uses`        | Constraint, any file | Intent of a `kind: profile` file (the pack's frontmatter id) — set-valued (multiple `[[...]]` targets in one cell, like `traces_to`); declares a file's explicit pack enablement, upgradeable from vocabulary-triggered activation ([[packs]]). An outbound leaf joining no reachability path and no acyclic edge set — nothing targets it, `single_root_reachable` needs no carve-out, and mutual pack use (two files each `uses`-ing the other's pack) is well-formed (Revision 14) |
| `given`       | scenario_binding | State — the state the scenario starts from ("in state X"); optional, absent when the scenario has no declared start state (Revision 23) |
| `on`          | scenario_binding | Transition — the transition(s) the scenario exercises; optional and set-valued (multiple `[[...]]` targets in one cell) (Revision 23) |
| `asserts`     | scenario_binding | State — the resulting state(s) the scenario claims; optional (Revision 23) |
| `verifies`    | scenario_binding | Constraint — the constraint(s) the scenario claims to check; optional and set-valued (Revision 23) |

**Outbound-leaf carve-out (Revision 22).** A typed
reference whose target resolves to another file is an *outbound leaf*: it
is never an own-file reachability path. `single_root_reachable` builds a
file's primary linkage from its own `traces_to`/`derives_from` chains plus
the file's own `from`/`to`/`guard`/`emits` links; a cross-file target is
dropped from that graph (Revision 23 adds the scenario bindings' four
own-file typing columns to the same treatment). The fields this applies to are cross-file `guard`
citations and the leaf fields `satisfies`, `observes`, `uses`, and pack
reference fields that resolve to a declared row of the declaring file
(opaque carriers such as `kernel.binding` are not references). The acyclic
edge set is separate: constraint `traces_to` ∪ property `derives_from` ∪
`guard`-as-edge; a `guard` edge stays in that set even when its target is
another file, while `satisfies`, `observes`, `uses`, and pack reference
fields never join it. `total_refs` still requires every target to
resolve; a dangling outbound leaf is a labeled finding. The Revision 23
binding fields (`given`, `on`, `asserts`, `verifies`) are the strictest
leaves of all: they are scoped to the binding row's OWN file (a foreign
frame has no lifeline — `scenario_binding_refs_own_file` fires on a
cross-file target), join no reachability path and no acyclic edge set,
and the binding row itself is a claim ABOUT the file's machine, not a
node of it — `single_root_reachable`'s scope stays the four classic row
kinds. This paragraph is the single normative statement
of the rule: other spec files point here instead of restating it.

## Model

### States
- `draft`
- `parsed`
- `linted`
- `compiled`
- `model_checked`
- `verified`

### Transitions

| id          | from          | to            | guard                                                                                              |
|-------------|---------------|---------------|-------------------------------------------------------------------------------------------------------|
| parse       | draft         | parsed        | [[specodelic.frontmatter_valid]] ∧ [[specodelic.id_matches_file]]                                     |
| lint        | parsed        | linted        | `∀ checker ∈ checker_ownership: checker.state == passed` — see Checker Ownership below                  |
| compile     | linted        | compiled      | [[specodelic.coverage]] ∧ [[specodelic.law_requires_cases]]                                          |
| model_check | compiled      | model_checked | [[specodelic.model_present]]                                                                          |
| verify      | model_checked | verified      | [[specodelic.no_counterexample]] ∧ [[specodelic.properties_pass]]                                    |

### Checker Ownership

`linted` is not one flat conjunction — it is the join point of nine
independently-specified checker files (Revision 23 added
`linter-scenario_bindings.md`), each its own instance of this same
format (a spec-of-a-linter-check, verifying a spec). This table replaces
the constraint-by-constraint guard with a reference to where each
constraint is actually enforced, and the partial order those checkers run
in.

| Checker file                    | Owns constraints                                                                 | Depends on                        |
|-----------------------------------|--------------------------------------------------------------------------------------|--------------------------------------|
| `linter-frontmatter.md`           | `frontmatter_valid`, `id_matches_file`                                               | — (first gate)                       |
| `linter-referential_integrity.md` | `unique_id`, `total_refs`, `ref_kind_compatible`                                      | `linter-frontmatter.md`              |
| `linter-graph_shape.md`           | `acyclic_traces`, `single_root_reachable`, `supersedes_acyclic` | `linter-referential_integrity.md`    |
| `linter-model_shape.md`           | `guard_required`, `model_present`, `every_state_used`, `every_transition_valid`, `no_boolean_columns` | `linter-graph_shape.md`              |
| `linter-failure_shape.md`         | `terminal_states_emit`, `error_labels_unique`, `guard_negation_total` | `linter-model_shape.md` (the failure-shape walk reads the Model's states, transitions and emits edges — the model must be proven well-formed first) |
| `linter-ears_syntax.md`           | `ears_statement`, `one_capability_per_row`                                            | `linter-frontmatter.md` (parallel to the above branch) |
| `linter-schema_shape.md`          | `append_only_variants`, `prose_untouched`, `constraint_kind_closed`, `property_kind_closed`, `kinds.constraint_row_shape`, `kinds.state_row_shape`, `kinds.transition_row_shape`, `kinds.property_row_shape` | `linter-frontmatter.md` (parallel to the referential/graph/model branch) |
| `linter-coverage.md`              | `coverage`, `law_requires_cases`                                             | `linter-graph_shape.md`, `linter-model_shape.md` |
| `linter-scenario_bindings.md`     | `scenario_binding_targets_declared_scenario`, `scenario_binding_refs_own_file`, `scenario_binding_status_closed`, `kinds.scenario_binding_row_shape` | `linter-frontmatter.md`, `linter-referential_integrity.md` (resolution composition — engine-side the rules ride the referential stage) |

Three further checker files exist but sit outside this table on purpose
(they are instances of the same format, just never gating):
`linter-observability.md` — advisory findings on the warnings channel,
exit 0 by its own `advisory_severity` invariant —
`linter-content_advisories.md` — whole-cell placeholder and tautology
warnings, exit 0 by the same advisory contract — and
`linter-external_completeness.md` — runs only when a repo declares an
external checklist, and its outcome never gates per `orchestrate.md`'s
`external_completeness_never_gating`. Their absence from the table is a
membership statement: `linted` is the join over the nine rows above
only.

`linted` is an [all-must-pass dependency gate](../../theory.md#limit-over-a-dependency-diagram-independent-checks-joined)
over this diagram: `lint` fires only when every terminal node reports
`passed`, not when constraints are checked in some fixed sequence; the two
branches after `linter-frontmatter.md` (referential→graph→model, and
ears-syntax / schema-shape) run independently of each other.

## Properties

| id                    | kind | derives_from                            | generator                                       | predicate                                                                                                                                          |
|------------------------|------|--------------------------------------------|----------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------|
| referential_integrity  | unit | [[specodelic.total_refs]]                | `specodelic_spec_file()` | `**rust:** { let base = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let broken_text = specodelic::fixtures::specs::materialize("spec_file_with_dangling_reference").expect("the dangling fixture materializes"); let broken = specodelic::spec::parse_str(&broken_text).expect("the dangling fixture parses"); !specodelic::fixtures::specs::rule_fired(&base, "linter.total_refs") && specodelic::fixtures::specs::rule_fired(&broken, "linter.total_refs") }` — `∀ ref ∈ file: lookup(ref) ≠ None` |
| acyclicity             | unit | [[specodelic.acyclic_traces]]             | `specodelic_spec_repo()` | `**rust:** { let repo = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let cyclic_text = specodelic::fixtures::specs::materialize("spec_repo_with_traces_cycle").expect("the cycle fixture materializes"); let cyclic = specodelic::spec::parse_str(&cyclic_text).expect("the cycle fixture parses"); !specodelic::fixtures::specs::rule_fired(&repo, "linter.acyclic") && specodelic::fixtures::specs::rule_fired(&cyclic, "linter.acyclic") }` — `is_dag(traces_to_graph(repo))` |
| rename_naturality      | law  | [[specodelic.unique_id]]                  | `specodelic_spec_repo(), specodelic_rename_id()` | **identity:** `rename(I, a, a) == I`  **associativity:** `rename(rename(I,a,b), b,c) == rename(I,a,c)`  **naturality:** `compile(rename(I)) == rename(compile(I))`  **identity::** `**rust:** { let files = vec![(std::path::PathBuf::from("fx.md"), v0.as_str().to_string())]; let outcome = specodelic::rename::run(&files, &v1, &v1).expect("the identity rename succeeds"); outcome.writes.is_empty() }` **associativity::** `**rust:** { let files = vec![(std::path::PathBuf::from("fx.md"), v0.as_str().to_string())]; let first = specodelic::rename::run(&files, &v1, "fx.p_mid").expect("the first rename succeeds"); let mid_files = vec![(std::path::PathBuf::from("fx.md"), first.writes[0].1.clone())]; let second = specodelic::rename::run(&mid_files, "fx.p_mid", "fx.p_final").expect("the second rename succeeds"); let direct = specodelic::rename::run(&files, &v1, "fx.p_final").expect("the direct rename succeeds"); second.writes[0].1 == direct.writes[0].1 }` **naturality::** `**rust:** { let files = vec![(std::path::PathBuf::from("fx.md"), v0.as_str().to_string())]; let original = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let renamed = specodelic::rename::run(&files, &v1, "fx.p_renamed").expect("the rename succeeds"); let renamed_spec = specodelic::spec::parse_str(&renamed.writes[0].1).expect("the renamed fixture parses"); let before = specodelic::compile::compile_spec(&original).expect("the original compiles"); let after = specodelic::compile::compile_spec(&renamed_spec).expect("the renamed spec compiles"); after.toml == before.toml.replace("p_rename_me", "p_renamed") && after.props == before.props.replace("p_rename_me", "p_renamed") && after.tla == before.tla.replace("p_rename_me", "p_renamed") }` |
| filename_convention    | unit | [[specodelic.id_matches_file]]            | `(id, mismatched_filename)` pairs | `**rust:** { let text = specodelic::fixtures::specs::materialize("specodelic_spec_file").expect("the fixture materializes"); let mut spec = specodelic::spec::parse_str(&text).expect("the fixture parses"); spec.path = Some(std::path::PathBuf::from("other-name.md")); specodelic::fixtures::specs::rule_fired(&spec, "linter.id_matches_file") }` — `check(id, filename) == failed` |
| typing_enforced        | unit | [[specodelic.ref_kind_compatible]]        | `specodelic_property_row_guard()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` |
| own_intent_reachable   | unit | [[specodelic.single_root_reachable]]      | `spec_repo_with_disconnected_constraint_cluster()` | `**rust:** { let clean = specodelic::spec::parse_str(&specodelic::fixtures::specs::materialize("specodelic_spec_repo").expect("the fixture materializes")).expect("the fixture parses"); let repo = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); !specodelic::fixtures::specs::rule_fired(&clean, "linter.single_root_reachable") && specodelic::fixtures::specs::rule_fired(&repo, "linter.single_root_reachable") }` — `check(repo) == failed` |
| model_well_formed      | unit | [[specodelic.every_transition_valid]]     | `spec_file_with_transition_target_not_in_states()` | `**rust:** { let clean = specodelic::spec::parse_str(&specodelic::fixtures::specs::materialize("specodelic_spec_file").expect("the fixture materializes")).expect("the fixture parses"); let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); !specodelic::fixtures::specs::rule_fired(&clean, "linter.every_transition_valid") && specodelic::fixtures::specs::rule_fired(&spec, "linter.every_transition_valid") }` — `check(file) == failed` |
| advisory_cannot_gate   | unit | [[specodelic.ref_kind_compatible]]        | `guard_field_pointing_at_an_advisory_constraint()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` |
| state_guard_citation_accepted | unit | [[specodelic.ref_kind_compatible]] | `transition_guard_citing_a_declared_state()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(file) == passed` — the "has reached state X" guard pattern (Revision 12); a State target gates nothing, it records progress — but it is a legal typed citation |
| supersedes_cross_kind_rejected | unit | [[specodelic.ref_kind_compatible]] | `constraint_row_with_supersedes_property_row()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` |
| constraint_derives_from_rejected | unit | [[specodelic.ref_kind_compatible]] | `constraint_row_with_derives_from_column()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` — the Appears-on column is normative, not descriptive: `derives_from` appears on Property rows only (decided of record 2026-10-01, `specodelic-huf`; a constraint is derived FROM by properties, it does not derive), and `ref_kind_compatible` reads the column source-side the same way it already reads `supersedes`' same-kind rule |
| supersedes_cycle_rejected | unit | [[specodelic.supersedes_acyclic]]     | `spec_repo_with_supersedes_cycle()` | `**rust:** { let repo = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let instance = specodelic::acset::instance::Instance::from_specs(std::slice::from_ref(&repo)); let cyclic = specodelic::acset::query::cyclic_nodes(&instance, &["supersedes"]).expect("the supersedes query runs"); !cyclic.is_empty() }` — `check(repo) == failed` |
| no_stored_superseded_flag | unit | [[specodelic.no_boolean_columns]]     | `schema_with_is_superseded_column()` | `**rust:** { let schema = specodelic::acset::schema::canonical(); let stored = schema.morphisms.iter().any(|m| m.column == "is_superseded"); let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let instance = specodelic::acset::instance::Instance::from_specs(std::slice::from_ref(&spec)); let superseded = specodelic::acset::query::forward_closure(&instance, &["fx.c2"], &["supersedes"]).expect("the supersedes query runs"); !stored && superseded.contains("fx.c1") }` — `check(schema) == rejected` — supersession status is derived (`superseded(x) ⟺ ∃ y. y.supersedes ∋ x`), never stored |
| emits_cannot_target_non_effect | unit | [[specodelic.ref_kind_compatible]] | `emits_field_pointing_at_an_invariant_constraint()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` — same shape as `advisory_cannot_gate`, mirrored onto the other direction of the kind-split |
| satisfies_wrong_kind_rejected | unit | [[specodelic.ref_kind_compatible]] | `satisfies_field_pointing_at_an_invariant_constraint()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(file) == failed` — same shape as `advisory_cannot_gate` and `emits_cannot_target_non_effect`, mirrored onto the third kind-typed reference field |
| extension_point_needs_no_reachability_carveout | unit | [[specodelic.single_root_reachable]] | `constraint_row_satisfying_a_foreign_extension_point()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let host_text = specodelic::fixtures::specs::materialize("foreign_file_declaring_an_extension_point").expect("the fixture materializes"); let host = specodelic::spec::parse_str(&host_text).expect("the fixture parses"); let corpus = vec![spec, host]; !specodelic::fixtures::specs::rule_fired_in(&corpus, "linter.single_root_reachable") }` — `check(row) == passed` — `satisfies` adds no reachability obligation; the row is reachable the ordinary way, through its own `traces_to` |
| frontmatter_missing_field_rejected | unit | [[specodelic.frontmatter_valid]] | `frontmatter_missing_statement()` | `**rust:** { let mut missing = false; if let Err(err) = specodelic::spec::parse_str(&v0) { missing = format!("{err:?}").contains("statement"); } missing }` — `check(file) == failed` |
| guardless_transition_rejected | unit | [[specodelic.guard_required]] | `transition_row_with_empty_guard()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.guard_required") }` — `check(file) == failed` |
| non_ears_statement_rejected | unit | [[specodelic.ears_statement]] | `statement_outside_the_five_ears_patterns()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ears_syntax") }` — `check(file) == failed` |
| multi_intent_join_rejected | unit | [[specodelic.one_capability_per_row]] | `row_id_joined_to_two_intents_via_and()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.no_conjoined_id") }` — `check(file) == failed` |
| coverage_gap_flagged | unit | [[specodelic.coverage]] | `spec_file_with_coverage_gap()` | `**rust:** { let clean = specodelic::spec::parse_str(&specodelic::fixtures::specs::materialize("specodelic_spec_file").expect("the fixture materializes")).expect("the fixture parses"); let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); !specodelic::fixtures::specs::rule_fired(&clean, "linter.coverage") && specodelic::fixtures::specs::rule_fired(&spec, "linter.coverage") }` — `lint(file) reports rule == failed` |
| law_missing_case_rejected | unit | [[specodelic.law_requires_cases]] | `law_property_missing_associativity()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.law_cases") }` — `check(file) == failed` |
| orphan_state_rejected | unit | [[specodelic.every_state_used]] | `state_appearing_in_no_transition()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.every_state_used") }` — `check(file) == failed` |
| missing_model_section_rejected | unit | [[specodelic.model_present]] | `spec_file_without_states_or_transitions()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.model_present") }` — `check(file) == failed` |
| invariant_violation_blocks_verify | unit | [[specodelic.no_counterexample]] | `model_with_a_violated_invariant()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let ir = specodelic::compile::extract_model_ir(&spec); let tla = specodelic::compile::model_to_tla(&spec); let bound = specodelic::model_check::Bound { max_depth: 10, max_states: Some(100), timeout_secs: Some(120) }; let report = specodelic::model_check::run_executable(&ir, tla.as_bytes(), &bound).expect("the executable-invariant run reports"); report.outcome == specodelic::model_check::Outcome::CounterexampleFound && report.violated_invariant_id.as_deref() == Some("c1") }` — `check(model_check) == failed` |
| failing_proptest_blocks_verify | unit | [[specodelic.properties_pass]] | `compiled_proptest_block_that_fails()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let cell = spec.properties.first().expect("the fixture carries a Property row").cells.get("predicate").cloned().unwrap_or_default(); let fragment = specodelic::compile::fragment_of_strict(&cell).expect("the predicate parses").expect("the predicate carries a fragment"); let verdict = specodelic::fixtures::specs::failing_properties_verdict().expect("the properties gate runs over the fixture"); verdict.0 == "properties_failed" && verdict.1 && fragment.text.contains("false") }` — `check(verify) == failed` |
| prose_does_not_affect_lint | unit | [[specodelic.prose_untouched]] | `two_specs_identical_except_rationale_prose()` | `**rust:** { let with = v0.as_str(); let without = specodelic::fixtures::specs::strip_rationale(with); let a = specodelic::spec::parse_str(with).expect("the rationale fixture parses"); let b = specodelic::spec::parse_str(&without).expect("the stripped fixture parses"); specodelic::fixtures::specs::lint_issues(&a) == specodelic::fixtures::specs::lint_issues(&b) }` — `lint(a) == lint(b)` — differing prose never changes a lint result |
| silently_shrunk_id_set_rejected | unit | [[specodelic.append_only_variants]] | `(r, r')` where a 𝒦-governed id-set member was removed with no Revision heading | `**rust:** { let before = specodelic::fixtures::specs::materialize("revision_before_governed_id_set_change").expect("the prior revision materializes"); let after = specodelic::fixtures::specs::materialize("revision_after_id_set_member_removed").expect("the current revision materializes"); let findings = specodelic::lint::revision::check_pair(&before, &after).expect("the revision pair parses"); findings.iter().any(|f| f.change == specodelic::lint::revision::ChangeKind::Removed && f.member == "s2") }` — `check(revisions) == failed` |
| constraint_kind_out_of_set_rejected | unit | [[specodelic.constraint_kind_closed]] | `constraint_row_with_kind_made_up()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.constraint_kind_closed") }` — `check(file) == failed` |
| property_kind_out_of_set_rejected | unit | [[specodelic.property_kind_closed]] | `property_row_with_kind_audit()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.property_kind_closed") }` — `check(file) == failed` |

## Notes

This file is itself a [document instance](../../theory.md#document-instance-functor-and-copresheaf)
of its own schema (`Intent`, `Constraint`, `State`, `Transition`,
`Property`). Running this file through its own `lint` transition should
produce zero findings — if it doesn't, the format and its own description
of itself disagree, the same way a self-hosting compiler that fails to
compile its own source has a bootstrapping bug rather than an ordinary
bug.

One thing the format cannot check about itself: whether `no_boolean_columns`
is *itself* satisfiable without a boolean-shaped escape hatch somewhere in
the tooling (e.g. a linter's own pass/fail result). That's outside `𝒦` —
a property of the compiler, not of any instance it compiles — flagged as
Needs Human Review rather than silently assumed.

## Revision 2

Decomposing the linter into `linter-frontmatter.md`,
`linter-referential_integrity.md`, `linter-graph_shape.md`, and
`linter-model_shape.md` surfaced four gaps in Revision 1's constraint list,
now resolved and folded in above:

- **`id_matches_file`** — resolved as a structural rule, not left open:
  a file's declared `id` must equal its filename with hyphens read as
  namespace dots (`linter-frontmatter.md` ⇒ `linter.frontmatter`). Applies
  uniformly to every spec file, since every file's frontmatter `kind` is
  `intent` regardless of whether it sits at the top of the feature tree or
  describes one narrow checker.
- **`ref_kind_compatible`** — resolved by writing out `𝒦`'s morphism
  typing explicitly (see Reference Typing table) instead of leaving it as
  an unstated assumption a checker would have had to invent.
- **`single_root_reachable`** — resolved as reachability from the file's
  *own* declared intent specifically, not any intent in the repo, since the
  looser version would silently accept a cross-feature reference filed
  under the wrong id.
- **`every_state_used` / `every_transition_valid`** — folded in as
  prerequisites for `model_present` to mean anything downstream, since a
  dangling `to` field would otherwise reach the TLA+ generator
  undetected.

The `lint` transition's guard was also restructured: the flat seven-clause
conjunction from Revision 1 was itself an instance of the God-transition
pathology `modularity-diagnostician` flags in code, just written in a
guard field instead of a function body. It's replaced with a reference to
the Checker Ownership table, so `linted` is now legible as a limit over an
explicit dependency diagram rather than an opaque AND of everything at
once — the fix is the same move as extracting a God Object into cohesive
collaborators, applied to a guard expression instead of a class.

Since this revision, `linter-ears_syntax.md`, `linter-schema_shape.md`, and
`linter-coverage.md` were all written; none surfaced further gaps in the
constraint list above (see each file's own Notes section).

## Revision 3

A Rule-of-5 review (`rule-of-5-universal`) of the full corpus found one
CRITICAL correctness bug in Revision 2's `id_matches_file` constraint, plus
documentation drift left over from before the last three checker files
existed. Both fixed here:

- **`id_matches_file` was not invertible.** The original rule ("hyphens
  read as namespace dots") assumed a filename's hyphens could be
  unambiguously mapped back to dots, but hyphens were also standing in for
  underscores within a segment (`linter-graph-shape.md` for id
  `linter.graph_shape`). `dots_to_dashes⁻¹` doesn't exist as a function
  when the forward map isn't injective. Fixed by reserving `-`
  exclusively for the namespace dot and preserving `_` literally in
  filenames; five files were renamed to match:
  `linter-referential_integrity.md`, `linter-graph_shape.md`,
  `linter-model_shape.md`, `linter-ears_syntax.md`,
  `linter-schema_shape.md`. Without this fix, the linter as specified
  would have rejected five of its own seven checker files — a
  bootstrapping failure the format's own Notes explicitly claims should
  never happen.

## Revision 4

Writing `kinds.md` — the standalone definition of `𝒦`'s five objects,
`STATUS.md` §4's P0 item — surfaced one gap: nothing in Revision 3's list
required a Constraint row's or Property row's own `kind` column to come
from a closed set. `frontmatter_valid` only ever checked the file-level
`kind == "intent"`; a Property row with `kind: "made_up"` had no
constraint anywhere rejecting it. Added `constraint_kind_closed`
(`kind ∈ {invariant}`) and `property_kind_closed` (`kind ∈ {unit, law}`),
each tracing to the corresponding row-shape constraint now specified in
`kinds.md`. Enforcement landed the same session: `linter-schema_shape.md`
now owns both (see its updated Checker Ownership row above).
- **Stale "not yet written" notes removed** from the Checker Ownership
  table and this section, left over from before `linter-schema_shape.md`
  and `linter-coverage.md` existed.

## Revision 5

Checking this format against ten features a real polyglot tool ecosystem
needed (non-gating quality signals, confidence-scored checks, scenario
supersession, cross-language adapter contracts, self-reported-vs-verified
claims, versioned shared dependencies, an ad hoc "needs human review"
escape hatch, feedback/regression loops, priority-ordered fallback
installs, and multi-target compilation) found that seven of the ten were
already representable with the mechanisms above and needed no schema
change — writing them down for the record, so the next reviewer doesn't
re-open them:

- **Non-gating quality signals** and **"needs human review" as structure,
  not prose** turned out to be the same gap, and it closes by finally
  exercising `kind_field_extensible` on `Constraint.kind` the way it was
  already exercised on `Property.kind`: adding `advisory` above. An
  advisory Constraint carries no obligation on any transition, for free,
  once `guard`'s Reference Typing row is narrowed to `kind == invariant`
  (see below) — non-gating by typing, not by the checker remembering to
  ignore it.
- **Confidence-scored / statistical properties** need no new mechanism:
  a Property's `predicate` is already an unparsed boolean-valued
  expression (`prose_untouched` only forbids the parser reading rationale
  prose, not expr/predicate fields). A threshold like
  `precision(check(corpus)) ≥ 0.95` is an ordinary unit Property with a
  fixed-corpus generator; the scoring algorithm behind the threshold is
  the feature's own concern, not the format's.
- **Feedback/regression loops** and **priority-ordered fallback steps**
  need no new mechanism either: States/Transitions is an open table, not
  a closed enum, so `revise: verified → draft` or a guard expressing
  "try A, else B, else C" via mutually-exclusive guard clauses both fit
  the existing Model section without touching `𝒦`.
- **Cross-language adapter/plugin contracts** don't need a sixth object
  in `𝒦` — they need their own file, the same way `compile.md`,
  `model_check.md`, and `verify.md` already got their own files instead
  of growing `specodelic.md`'s Model section.
- **Self-reported-vs-verified claims** and **versioned shared
  dependencies** both turned out to be downstream of the one real
  structural gap below, once supersession makes a row's provenance and
  lineage traceable instead of overwritten.

One gap needed an actual addition, generalized rather than special-cased:

- **`supersedes`.** `append_only_variants` already guarantees a
  superseded row is never deleted — but nothing let a *newer* row declare
  what it replaces, so retirement had to be said in prose or not at all.
  Rather than add a bespoke "supersession" concept, `supersedes` is
  specified as one more row in the Reference Typing table — structurally
  identical to `traces_to`/`derives_from`, just self-typed (Constraint→
  Constraint, Property→Property). Its cycle-freedom is checked as its own
  `supersedes_acyclic` invariant rather than folded into `acyclic_traces`,
  for the same reason Revision 2 broke the `lint` guard into independent
  checkers instead of one larger conjunction: lineage and intent-tracing
  are different graphs answering different questions, and merging them
  would recreate the God-invariant shape Revision 2 removed. Whether a
  row is "current" is never stored — it's computed
  (`superseded(x) ⟺ ∃ y. y.supersedes ∋ x`) — so no boolean column is
  needed and `no_boolean_columns` covers it with no changes of its own.
- **`reference_field_extensible`.** Adding `supersedes` exposed that the
  Reference Typing table itself had no stated growth path, unlike the
  `kind` columns (`kind_field_extensible`, in `kinds.md`). The same
  append-only-by-Revision discipline now applies to the table as a whole,
  not just to the value sets inside it — the general rule this codifies
  is that a Revision's job is to widen `𝒦`'s typing, in either dimension,
  never to leave a second unwritten one beside the first.

Enforcement cost was uneven, and it's worth recording why: `linter-
referential_integrity.md`'s `ref_kind_compatible` needed **zero code
changes** for either `supersedes` or the narrowed `guard` row, because it
was already written to read `allowed_targets(field)` from this table
rather than hardcoding it per field — the Reference Typing table is its
only input. `linter-schema_shape.md` and `linter-graph_shape.md` were not
so lucky: `reference_field_extensible` and `supersedes_acyclic` needed
genuinely new local checks (an append-only-table diff, and a second small
DAG check kept independent of `acyclic` rather than unioned into it — see
each file's own Notes), which are now implemented in both files rather
than left pending.

**Self-correction:** `reference_field_extensible`'s first draft in this
Revision forbade retyping an existing reference field at all — which its
own paragraph above immediately violates, by narrowing `guard` from any
Constraint to `kind == invariant` only. The rule above is the corrected
version: a narrowing is permitted in the same Revision that introduces
the kind-split it depends on, and only when it invalidates nothing that
was previously valid (true here, since no `advisory` Constraint — and
therefore no guard pointing at one — could have existed before this
Revision introduced the kind itself).

## Revision 6

Checked this format against a second, unrelated domain — a pure-Python,
lazy, pipe-composed data library whose operations are grounded in category
theory (an adjoint triple, a closed expression grammar, Moore-machine
reducers). Unlike Revision 5, most of what looked missing here turned out
to already be one Revision-5 pattern applied a second time, or an existing
mechanism nobody had pointed at yet. Following this file's and
`AGENTS.md`'s own instruction to fold gaps back the same session rather
than let them accumulate, both are done here, and the general workflow
is now written up on its own in **`USAGE.md`** — read that file before
writing a *domain* spec (one describing a piece of software, not this
repo's own linter), since everything below assumes its vocabulary
(sealed enumeration, staged lifecycle, conformance-by-limit).

**Simplified, not extended — three rules become one.** `kind_field_extensible`
(`kinds.md`), `reference_field_extensible` (Revision 5, above), and the old
narrow wording of `append_only_variants` were the same rule discovered
three times: *an id-set governed by `𝒦` only grows, and only under a new
Revision heading.* `append_only_variants` above now states that once, for
all three cases (variant-table ids, a `kind` column's value-set, and the
Reference Typing table's field set); `reference_field_extensible` is
retired as a separate row, and `kinds.md`'s `kind_field_extensible` is
reworded to cite this constraint rather than restate its logic (see that
file's own Revision). This is the same move Revision 2 made collapsing a
flat `lint` guard into the Checker Ownership table: one stated rule with
several instances, not several hand-maintained copies that can drift out
of sync with each other — which they had (Revision 5's version of this
rule already didn't match `kind_field_extensible`'s wording word-for-word,
despite saying the same thing).

**One real addition: `emits`, giving `State` an output.** A Moore machine
is states, transitions, *and* an output function of state — the third part
had nowhere to live, since `kinds.md`'s `state_row_shape` fixed State to
exactly `{id}`. Rather than add a sixth `𝒦` object, this reuses exactly
the move Revision 5 validated on `guard`: kind-split `Constraint` again
(`{invariant, advisory, effect}` — one more `kind_field_extensible`-governed
widening, now expressed via `append_only_variants`), then add one row to
Reference Typing: `emits | State | Constraint, kind == effect only`. The
new kind lives on `Constraint`, not on `State` or `Transition`, because a
State's output is a claim *about a value*, the same shape every other
Constraint already makes — it needs no new row shape, only a new place a
State may point at one. `emits` is optional: a state with no declared
output is an ordinary automaton state, not a Moore state, and both are
valid. `linter-referential_integrity.md`'s `ref_kind_compatible` needed
**zero code changes** for this either, for the same reason Revision 5
noted for `supersedes` — except its *wording* needed a fix genuinely found
this session: it named `traces_to`/`derives_from`/`guard` explicitly,
which was already stale (it didn't mention `supersedes`, added last
Revision) and would have gone stale again with `emits`. Reworded there to
read the Reference Typing table generically, matching what the check
already does in practice.

**Confirmed representable with no schema change, written up in `USAGE.md`
as patterns rather than repeated here:** a spec author's own closed,
exhaustively-matched enumeration (a "sealed AST") is a Constraints-table
id-set under the same generalized `append_only_variants` rule — it belongs
there, not in Model/States, because it's a closed *value* shape, not a
*lifecycle*; a build-then-execute staging (laziness) is two ordinary
guarded states, the same shape `compile.md`'s `extracting → emitting`
already uses; conformance across multiple interchangeable implementations
is the Checker Ownership pattern read backwards — N files each owning a
slice of one shared Intent, joined as a limit — already fully built and
running on this repo, just not yet named as a reusable pattern anywhere;
and `law_requires_cases`'s two required cases were already a stated floor,
now said explicitly in its own row above, so an adjunction or functor law
needing unit/counit/naturality/triangle-identity cases adds them to its
own property rather than waiting on a schema change.

**Deliberately left alone:** `expr`/`generator`/`predicate` remain
unparsed strings. Revision 5 already noted this in passing for confidence
thresholds; it's restated here as a considered boundary, not an oversight
— turning categorical laws into something a checker executes rather than
a human reads is a different tool (a theorem prover), not a wider lint
schema, and is out of scope for the same reason `no_prose_field_parsed`'s
audit-vs-generator mismatch is flagged `Needs Human Review` rather than
forced into a shape it doesn't fit.

## Revision 7

Checked this format against a third kind of gap: Julia-style multiple
dispatch and, more sharply, Clojure-style protocols/multimethods, where a
*consumer* extends a generic function or interface for their own type
from a file the original author never edits and may never read — the
expression-problem pattern, and the concrete mechanism behind the Open/
Closed Principle (closed for modification, open for extension). Every
existing pattern in `USAGE.md` §2 assumes one file eventually enumerates
its whole id-set (`append_only_variants` grows a set *inside the file that
owns it*); an open-world conformer breaks that assumption structurally,
not by omission — the same honest boundedness `model_check.md` already
admits for unbounded recursive structures, here across *files* instead of
*depth*.

**Scope deliberately narrowed before specifying anything:** an earlier
draft of this Revision added a two-way `implements` edge and a
`single_root_reachable` carve-out so the origin file could enumerate its
own conformers. Discarded — verifying *unknown, not-yet-written* code was
never a goal this format's own boundedness rules could honestly support,
and every previous Revision that tried to overreach past what's checkable
(`no_prose_field_parsed`'s parser-audit case, the categorical-law
theorem-proving boundary) ended up walked back to a narrower, honest
claim. The kept scope: this format publishes a **contract an extension
must satisfy**, typed and lint-checkable as a well-formed statement; it
never claims to verify who or what actually implements it. That's a
communication artifact, not an enforcement one — the same distinction
`no_boolean_columns`'s Notes already draws between what `𝒦` can check
about itself and what it can't.

**One new Constraint kind, one new one-directional reference field, both
minimal:**

- **`extension_point`** — `constraint_kind_closed` widens from
  `{invariant, advisory, effect}` to `{invariant, advisory, effect,
  extension_point}`, one more `kind_field_extensible`-governed widening
  (`kinds.md` gets the matching Revision). An `extension_point` row's
  `expr` states the method signature(s) and behavioral expectation a
  conformer must provide — e.g. `∀ T conforming: symmetry(T)::SymmetryTag,
  canonical_order(T)::Vector{Int}` — the same field every other Constraint
  kind already has, just aimed outward at code the origin file's author
  doesn't write.
- **`satisfies`** — one new row in the Reference Typing table: a
  Constraint on *any* file may point `satisfies` at an `extension_point`
  Constraint on any other file, declaring "this row is my conformance to
  that published contract." Structurally identical to `traces_to` (a
  typed, outbound, one-directional pointer), deliberately *not*
  bidirectional like `supersedes` — the origin file gets no inbound edge
  and no obligation to know its conformers exist, by construction rather
  than by convention.

**Two things this addition needs *nothing* new for, checked explicitly so
the next reviewer doesn't re-open them (`AGENTS.md` #3a):**

- **`guard` already excludes `extension_point` from gating.** `guard`'s
  Reference Typing row already reads `Constraint, kind == invariant only`
  — `advisory`, `effect`, and now `extension_point` are all excluded by
  the same existing typing fact, not by a new "cannot gate" invariant.
  Exactly the `advisory_cannot_gate` precedent `AGENTS.md` #3a calls out:
  check the type system before adding a restatement.
- **`single_root_reachable` needs no carve-out.** A Constraint row
  carrying `satisfies` is still an ordinary row of its *own* file's
  Constraints table, with its own ordinary `traces_to` pointing at that
  file's own Intent — `satisfies` is an extra outbound pointer sitting
  beside `traces_to` on the same row, exactly the way `guard` and `emits`
  already coexist with it without affecting reachability. No forest, no
  second root, no change to the existing invariant at all — this is the
  concrete payoff of narrowing scope before specifying: the two-way
  `implements` draft *would* have needed a carve-out; the one-way
  `satisfies` doesn't.
- **`linter-referential_integrity.md` needs zero code changes**, the same
  claim Revision 5 made for `supersedes` and Revision 6 made for `emits`,
  for the same reason: `ref_kind_compatible` already reads
  `allowed_targets(field)` generically from the Reference Typing table
  rather than naming fields by hand (Revision 6 fixed the one place its
  *wording* still hadn't caught up to that). A fourth typed field is not a
  fourth special case there.

**What this deliberately still doesn't do:** there is no way to ask
"do all current and future conformers satisfy this contract" as a single
checkable fact, and there won't be one — that question is unbounded across
files and time the same way an arbitrarily-nested expression tree is
unbounded across depth (`USAGE.md` §4), and forcing a false sense of
completeness onto it would be a worse outcome than leaving it explicitly
unclaimed. What *is* checkable, per conformer, is entirely ordinary:
`ref_kind_compatible` confirms a consumer's `satisfies` row resolves to a
real `extension_point` row of the right kind; whether that consumer's own
`expr` is actually faithful to the contract it names is the same kind of
human/test-suite judgment call every other `invariant` row already relies
on — `satisfies` adds *traceability* of intent to conform, not proof of
conformance.

**Note on an existing, narrower use of "Open/Closed" in this repo:**
`STATUS.md` §2 already lists "Switch/case rigidity (OCP violation)" as
solved by append-only variant tables — that's OCP *within* one file's own
governed id-set (a new case is an insert, not an edit to an existing
`match`). This Revision's `extension_point`/`satisfies` is OCP in the
*other*, harder sense — extension by a party who never touches the origin
file at all. Both are real and both now have a home; they shouldn't be
read as the same mechanism solving the same problem twice, which is
exactly the kind of same-token-different-guarantee confusion `AGENTS.md`
#6 already tracks (`CLAR-001` through `CLAR-003`) — flagged here rather
than silently left for a future reviewer to notice on their own.

## Revision 8

The model-checking story became backend-pluggable, and Alloy left the
corpus language. `no_counterexample`'s expr named "TLC/Alloy" — a tool
coupling that `model_check.md` had already outgrown: its contract
(bounded exploration, minimal counterexample, invariant named by id) is
engine-neutral, so naming engines in the core invariant list pinned an
implementation detail into the format itself.

- `no_counterexample` now says "the selected model-check backend", and
  `model_check.md`'s Notes specify the backends: **stateright** (default,
  an embedded Rust model-checking crate — BFS exploration gives
  `counterexample_is_minimal` by construction;
  `target_max_depth`/`timeout` give the stated bound and `timed_out`) and
  **TLC** (opt-in, JVM subprocess, the reference engine for the `.tla`
  module).
- Alloy was dropped everywhere (`compile.md`, `STATUS.md`, `USAGE.md`,
  `linter-model_shape.md`): with a native default and a reference TLA+
  engine it had no remaining role, and a SAT-based engine returns *an*
  instance, not a minimal trace — which would fight
  `counterexample_is_minimal` rather than satisfy it.
- `model_check.backend_identified` is new: a run report names the engine
  and version that produced it, so reports from different backends are
  attributable and comparable.

No variant table changed — this Revision rewords one constraint's expr
and adds one constraint to a non-core file, so `append_only_variants` is
satisfied trivially. The `.tla` module remains an unconditional compile
artifact regardless of backend (see `compile.md`'s Notes).

## Revision 9

Declared outputs became observable claims. Revision 7 added
`extension_point`/`satisfies` (a published contract and its outbound
consumers) and Revision 6 added `emits` (a state's Moore-machine
output) — but nothing distinguished an effect that something must
observe from one nobody watches: a spec could declare outputs that
nothing observes and lint clean.

- The Reference Typing table gains `observes`: Constraint, any file →
  Constraint, kind == `effect` only — mirroring the `satisfies`
  precedent end to end (one optional column, one typed row,
  `ref_kind_compatible` needs zero special cases). A row carrying
  `observes` keeps its own ordinary `traces_to`, so
  `single_root_reachable` needs no carve-out.
- `observes` joins no acyclic edge set: `linter-graph_shape.md`'s
  `acyclic` union is closed and unchanged — an observation claim is not
  a dependency, so mutual cross-file observation is well-formed.
- Checking "every effect is observed" is `linter-observability.md`'s
  contract: advisory severity (warnings channel, exit 0), never gating a
  lifecycle transition in this Revision; gating is decided after
  dogfooding produces real friction evidence.
- `kinds.md` Revision 5 states the general rule this row relies on:
  optional typed reference columns may appear beside `traces_to`
  (`satisfies`, `observes`), superseding the "exactly four fields"
  reading of `constraint_row_shape` (HITL ticket `specodelic-mp1` row
  9, resolved by that Revision).

No variant table changed — one new Reference Typing row, grown under
this heading per `append_only_variants`.

## Revision 10

Two long-standing "Needs Human Review" questions were decided of record
(HITL ticket `specodelic-mp1` rows 7 and 8, user-approved 2026-09-30,
advised by typed Jev evaluations, jev-1.13.0):

- **Guard typing — hybrid** (row 7). A transition guard may be prose,
  but when its gating condition corresponds to a declared constraint,
  the guard must cite it. The Reference Typing table's `guard` row
  carries the rule; the target typing is unchanged (`Constraint`,
  kind == `invariant` only). This is the only policy consistent with
  both halves of the format's own philosophy: `guard` is a typed
  foreign key (machine-readable edges exist where constraints exist),
  yet `prose_untouched` and the model-check reality (prose guards are
  uninterpreted — `invariants_checked: []`) mean banning prose outright
  buys nothing. The bridge pattern is precedented in the corpus: the
  hooks capability spec's guards were bridged by appending typed
  citations to their prose. Banning prose would churn ~48 corpus rows
  into invented one-off constraint rows; leaving prose uncited strands
  half the corpus outside the typed graph.
- **Reachability — tiered own-file intent** (row 8).
  `single_root_reachable` is reworded: a row reaches the file's OWN
  intent through own-file primary linkage (`traces_to`/`derives_from`
  chains resolved within the file); cross-file typed edges (`guard`
  citations of foreign constraints, `satisfies`, `observes`) are
  outbound leaves, never reachability paths — exactly the wording the
  table already gives `satisfies`/`observes` ("not a second reachability
  edge"). Enforcement is tiered: rows whose only connection is
  cross-file are advisory-flagged first; hard enforcement flips after
  corpus reconciliation (specodelic-cxq) anchors them. The strict
  own-file reading the old expr implied would fail ~150 of 375 corpus
  rows, much of it legitimate cross-file structure; the looser
  some-intent reading the shipped checker implemented silently accepts
  a cross-feature reference filed under the wrong id. Tiering keeps the
  wrong-file catch without a churn cliff.

No variant table changed — two existing rows reworded under this
heading per `append_only_variants`; the `guard` field's target set is
narrowed not at all and the kind sets are untouched.

## Revision 11

`derives_from` gains the same-kind law edge (Reference Typing row
reworded; `specodelic-cxq` corpus reconciliation, 2026-09-30). A
Property row whose own kind is `law` may point `derives_from` at a
Constraint **or at the same-kind Property** — the top-level law it
restates — because the checker files' `*_naturality` laws instantiate
exactly this file's `rename_naturality` law, and banning that edge
forced the corpus into either illegal targets or prose-only linkage.
Well-formedness of the same-kind edge is not a new invariant:
`acyclic_traces` already includes `derives_from` in its edge set, so a
derivational cycle among laws is a lint finding, and `coverage`'s
`no_orphan_property` still requires every `derives_from` target to
resolve. A `unit` Property deriving from a Property remains a violation.

No variant table changed — one existing Reference Typing row reworded
under this heading per `append_only_variants`; the target set WIDENS
only for law sources, so nothing valid at Revision 10 is invalidated.

## Revision 12

`guard`'s target set widens to admit a State (Reference Typing row
reworded; `specodelic-tik` reconciliation of the shipped checker,
2026-09-30). Revision 10's prose said "the target typing is unchanged
(`Constraint`, kind == `invariant` only)", but the reconciliation commit
that shipped the hybrid guard policy (`specodelic-cxq`) also encoded
the "has reached state X" pattern in `graph.rs`'s `typing_violation`
and in the independent reference oracle: a transition guard may cite a
State — the pattern graph.md's own `extract` transition
(`[[specodelic.parsed]]`), `refactor.md`'s `analyze`, and
`orchestrate.md`'s `start_lint` all use. The table text never followed
the checker; this Revision makes the table the authority again. A
State citation records progress, it gates nothing — but it is a legal
typed citation, and `advisory` Constraints still can never gate a
transition, by typing, not by convention. The stale side-effects are
reconciled in the same stroke: `graph.md`'s
`wrongly_typed_edge_rejected` fixture/note (which contradicted
graph.md's own Model extract), `USAGE.md`'s §2.6 typing remark, and
the embedded guide's `REFERENCE_TYPING` row.

One existing Reference Typing row reworded and one deriving Property
added under this heading per `append_only_variants`; the target set
WIDENS only, so nothing valid at Revision 11 is invalidated — a
`unit` Property (`state_guard_citation_accepted`) now pins the
acceptance beside the existing rejection rows.

## Revision 13

Law-row named cases become machine-checkable (`specodelic-9qw`,
2026-10-01). The `law_requires_cases` row is reworded: the cases a law
requires are enumerated as `**name:**` case labels in the property's
own predicate — the form `compile`'s `required_law_cases` has parsed
since the compile functor shipped — instead of free prose whose mention
of a case name the linter could not tell apart from a declaration. The
identity and associativity floor stands, unchanged, as a minimum; extra
named cases (commutativity, idempotence, naturality, unit/counit,
triangle identity, ...) remain first-class — each becomes its own
checkable declaration and its own proptest block. The floor is now
lint-enforced (`linter.law_cases`, executing `linter-coverage.md`'s
`every_law_has_cases`) ahead of compile's precondition gate, so
`required_law_cases`' unlabeled fallback survives only as
defense-in-depth for input that skipped the gate.

One Constraint row reworded under this heading per
`append_only_variants`; the case set WIDENS only (labels beyond the
floor stay legal), so nothing valid at Revision 12 is invalidated — a
law predicate whose cases lived only in prose now fails `lint` instead
of silently passing.

## Revision 14

The extension mechanism becomes first-class: **domain packs**
(`specodelic-dcx`, `add-domain-pack-mechanism`, 2026-10-02). Independent
vendors converged on the same extension moves — optional sections,
per-kind case-label floors, new outbound reference fields — but nothing
in the format *named* an extension, so pack vocabulary collided in the
global closed kind sets. A pack is now a declared, discoverable, versioned
artifact in the corpus itself; its full contract is [[packs]].

- **`frontmatter_valid` reworded** — the frontmatter-kind closed set
  grows once, narrowly: `kind ∈ {intent, profile}`. `profile` marks a
  pack file; every other rule for profile files is pack-fiber-relative
  (pack-shape checking, not base-set growth). Nothing valid at Revision
  13 is invalidated — a pure widening.
- **Reference Typing grows by `uses`** — Constraint, any file → Intent of
  a `kind: profile` file, set-valued, outbound leaf. This is the one new
  generating morphism the mechanism requires; `satisfies` is NOT
  overloaded (conforming to a published extension_point contract and
  enabling a vocabulary fiber are different relations).
- **Base closed sets freeze by policy** — `constraint_kind_closed`,
  `property_kind_closed`, and the Reference Typing field set stop
  growing except by true format Revisions like this one; pack vocabulary
  is per-pack (namespaced, fiber-relative — the Grothendieck
  construction one level up), never global.
- **Checker Ownership stays closed**: the pack manifest's structural
  rule (`pack_shape`, owned by [[packs]]) sits outside the eight-row
  gating table on the `linter-observability` precedent — it is
  conditional on pack discovery and advisory-first by its own
  contract, and a workspace with no `kind: profile` files lints
  byte-identically to Revision 13.

One Constraint row reworded and one Reference Typing row added under this
heading per `append_only_variants`; every widening, no narrowing — the
`profile` kind is opt-in per file and `uses` is optional per row.

## Revision 15

**Executable predicate fragments** (`specodelic-rjb`, 2026-10-03 — the
`specodelic-mp1` row 7 option-C decision of record). The verified gate was
unreachable by construction: every compiled predicate was a
`todo_predicate!` placeholder that panics at execution, and the native
model-check backend executed zero invariant predicates, so `verify` could
never honestly report `verified` for any file. The way out is opt-in
verbatim Rust:

- **The `**rust:** marker.** A Property's `predicate` cell or an
  invariant-kind Constraint's `expr` cell may carry exactly one `**rust:`
  marker; the cell text after it is the fragment — a Rust boolean
  expression emitted verbatim (compile.md's `predicate_fragment_opt_in`,
  `invariant_fragment_opt_in`). Property fragments bind the block's
  generated values `v0…` (one per named generator, each a `String`);
  invariant fragments bind the current state's id. A cell without the
  marker compiles and checks exactly as before — pure widening.
- **Verbatim, not interpreted.** The fragment is user Rust, compiled by
  the Rust compiler, never re-parsed into a mini-language. Property
  fragments land in the proptest! artifact (verify's existing scratch
  crate executes them); invariant fragments execute through a
  dependency-free scratch-crate BFS run whose engine attribution is
  `native-bfs` (model_check.md's `executable_invariants_execute`) —
  exploration_only remains the honest outcome wherever no fragment is
  executable, and TLC, which cannot execute Rust, never claims clean.
- **Rejections are labeled, never silent.** A fragment on a law-kind
  Property (each case needs its own body), a non-invariant Constraint, or
  a Transition guard (the program-counter model has no data binding a
  guard could constrain — deferred of record) fails extraction with a
  label naming the rule (compile.md's `fragment_law_rejected`,
  `fragment_guard_rejected`).
- **Hygiene is defense-in-depth, not a sandbox** (compile.md's
  `fragment_hygiene`): fragments run on the invoking user's machine with
  the invoking user's privileges, exactly like every other compiled
  artifact; the banned-token list (`unsafe`, `extern`, `include!`,
  `std::fs`, `std::process`, `std::net`, `std::env`, `asm!`, `Command`)
  rejects the escape hatches a table cell should never legitimately need.
  A panicking fragment is a violation, never a pass (model_check.md's
  `invariant_totality`).

No row of this file's own tables changes in this Revision — the growth
lives entirely in `compile.md`, `model_check.md`, and `verify.md`
(`fragments_reach_verified` pins the now-reachable verdict). The only
reworded rows sit in those files; nothing valid at Revision 14 is
invalidated, and the proptest scaffolding's element type simplifies from
the `GenVal` wrapper to plain `String` in the same stroke.

## Revision 16 — 2026-10-04

**Closed language-tag fragments** (`specodelic-lf3`, 2026-10-04 — design
of record in `openspec/changes/add-language-neutral-property-binding`).
Revision 15's opt-in made predicate cells executable but Rust-bound: the
`**rust:**` marker names the one supported language, and a cell wanting
executable Python or TypeScript fragments has no honest form. This
Revision widens the marker to a *closed tag set* — the format grammar
grows once, per-language emission machinery stays out (it lives with
espectacular's contract binding and per-language emitters, none built
here):

- **The tag set is closed** — `{rust, py, ts}`, the same closed-set
  discipline as `property_kind_closed` (the grammar owns the enumeration,
  a cell cannot carry a tag it doesn't declare). The fragment-position
  rule and the non-empty-fragment requirement carry over verbatim per
  tag (`compile.md`'s `fragment_language_closed`, widening
  `predicate_fragment_opt_in`/`invariant_fragment_opt_in`'s grammar);
  `**rust:**` remains the fully specified case, byte-identical semantics.
- **Unknown tags fail labeled, never silent** — `**go:**` in fragment
  position is a labeled extraction failure naming the unknown tag and the
  closed set (sd1's discipline: no silently ignored markers anywhere in
  the grammar; `compile.md`'s `unknown_tag_rejected`).
- **Rust widening is pure** — every cell that extracted under Revision
  15's grammar extracts byte-identical after it (`compile.md`'s
  `rust_back_compat`); a cell without any marker compiles exactly as
  before. Nothing valid at Revision 15 is invalidated.
- **No emitter, no artifact** — a `**py:**` or `**ts:**` fragment fails
  compile labeled, with a remediation hint naming the per-language
  emitter follow-up (`compile.md`'s `no_emitter_labeled_failure`).
  Executable emission for those languages is deferred of record to the
  per-language follow-ups (`add-py-fragment-emission`,
  `add-ts-fragment-emission`) — an accepted-tag-without-emitter would
  silently fall through to Rust, which is the vacuous outcome this
  Revision exists to prevent.
- **Mention is not extraction** — a `**rust:**`/`**py:**`/`**ts:**`
  occurrence anywhere other than fragment position (mid-span, in the
  defining rows of `compile.md`'s own table, or in prose between spans)
  is a mention of the mechanism and never extracts
  (`compile.md`'s `mention_not_extraction`, carrying sd1's rule into the
  widened grammar).

No row of this file's own tables changes in this Revision — the growth
lives entirely in `compile.md`, mirroring Revision 15's shape. Nothing
valid at Revision 15 is invalidated, and the proptest/verify machinery
is untouched.

## Revision 17 — 2026-10-08

**The min-expr kernel** (`add-min-expr-kernel`, 2026-10-08). The
data-dependent cells — the equational and bounded-quantified ones — had
no defined semantics: the linter and model-check verify structure, but
"resolves is unique" or "every reachable row satisfies a bound" was
prose only. This Revision defines a decidable bounded fragment of the
internal language of `Set^𝒦` — the kernel — and makes it first-class
format vocabulary:

- **One opt-in marker, closed grammar.** An expr cell opts in per cell
  with the **kernel:** marker in fragment position, under the same
  fragment-position rule as the executable-fragment markers; the
  expression is parsed against the closed atomic set — equality,
  comparisons, bounded ∀/∃ over the finite instances `I(k)`, ∧/¬, and
  the reference-typed atomics `resolves`/`unique`/`acyclic`/`reachable`
  — and a non-member atomic fails labeled naming the atomic and the
  closed set (`compile.md`'s `kernel_expr_opt_in`). A cell without the
  marker compiles exactly as before — pure widening, nothing valid at
  Revision 16 is invalidated.
- **Three-valued, never coerced.** Evaluation over the finite instances
  reports exactly one of verified, counterexample, unknown; `unknown` is
  honest (the claim could not be discharged), propagates under Kleene
  rules, and never coerces to pass or to counterexample.
- **Semantics never outrun proven machinery.** Each v0 atomic names its
  grounding — `acyclic`/`reachable` on graph traversal,
  `unique`/`resolves` on acset traversal, equality, comparisons, and
  bounded quantifiers on model_check bounded evaluation — and an atomic
  without a grounding entry cannot ship. The widening law: a new atomic
  (pack predicates included) registers only if it is decidable over
  finite instances; a predicate failing the gate stays pack-side,
  checked by contract-TOML runners rather than by the kernel.
- **Guard citations evaluate.** A guard citation (`[[a]] ∧ [[b]]`, ¬)
  is upgraded from inert annotation to a kernel-evaluated claim with the
  same three-valued honesty — an undischargable citation reports
  unknown, never pass. Executable guard fragments remain rejected of
  record: `fragment_guard_rejected`'s deferral condition (a
  data-carrying state space) is not met, and this Revision does not
  claim it.
- **`kernel.binding`, the opaque bridge.** An invariant-kind Constraint
  may carry a `kernel.binding` cell, extracted and surfaced verbatim and
  never interpreted by the toolchain; external checkers claim
  constraints through contract-TOML `flags` binding, and no registry is
  built (`compile.md`'s `kernel_binding_opaque`).

The grammar growth lives in `compile.md` (`kernel_expr_opt_in`,
`kernel_binding_opaque`), mirroring Revision 16's shape. This file's own
Constraints table carries the migrated kernel rows — `total_refs`,
`coverage`, `every_transition_valid`, and `supersedes_acyclic` opt in
with the **kernel:** marker; their per-file migration (USAGE.md examples,
then this file's invariants) was gated lint-clean and command-verified
before this Revision's heading, and this Revision declares the grammar
those cells use. Nothing valid at Revision 16 is invalidated.

## Revision 18 — 2026-10-08

**Single-tree spec authoring: the id law derives `spec.md` from its
parent directory** (`update-id-derivation-spec-md`, specodelic-mcy,
2026-10-08). The old law — `frontmatter.id == replace(stem(path), "-",
".")` — forced every file named `spec.md` (the openspec-mandated
filename, delta or deployed capability spec) to declare `id: spec`, and
`id: spec` files resolved as self-contained (refs within the file only,
`total_refs`/`total_refs`'s scoped index, and the command scope law's
`isolated_scope_required` arm). That structurally locked a two-tree
architecture: a real-id corpus for the typed graph plus a deployed
dual-format tree produced by per-repo hand-rolled deploy transforms.
This Revision retires the distinction with one rule:

- **The id law** — `expected_id_from_path(path)`: a file named
  `spec.md` derives its expected id from its PARENT DIRECTORY name
  (`openspec/specs/ge-cli/spec.md` → `id: ge.cli`); any other file
  derives from its own stem; `-` maps to the namespace dot, `_` is
  literal; a bare `spec.md` with no parent directory falls back to the
  stem. A real-id corpus file dropped as `openspec/specs/<cap>/spec.md`
  yields exactly one finding — a mismatched `id_matches_file`.
- **`id: spec` retires.** `dual_format_valid` no longer polices the id
  (the naming law is the only id gate a dual-format file answers to),
  `total_refs` resolves every file corpus-wide (the self-containment
  scoping and its bare-local arm are gone — real-id files are
  distinguished by their own ids, so the false-resolution CORR-001
  guarded against needed the `id: spec` collision to exist), and the
  command scope law reduces to `duplicate_corpus_identity`
  (`model_check.md`'s isolated-scope rule retired with its subject).
  Real-id dual-format files compose like any corpus; a same-id pair
  (transitionally: an active change's delta and its deployed spec) is
  refused by the identity law on command paths.
- **Scaffolds teach the single tree.** `spk new` targets
  `openspec/specs/<id>/spec.md` by default; `spk migrate` generates the
  real derived id in the frontmatter it scaffolds. New users cannot
  produce the two-tree distinction.

Pure widening plus one narrowing of dead machinery: nothing valid at
Revision 17 is invalidated — a file that satisfied the old law still
satisfies the new one (stem files were already stem-derived; `spec.md`
files under capability directories now satisfy the law with their real
ids, which the old law rejected — but no corpus content at Revision 17
depended on that rejection being the only legal reading). The
`rename` tool's filename law (`rename.md`'s
`new_id_matches_filename`) inherits `expected_id_from_path` verbatim.

## Revision 19 — 2026-10-24

**Change deltas go plain; the layer rides beside**
(`add-delta-layer-sidecar`, specodelic-s8fg Stage 2). Stage 1
(2026-10-19) made deployed capability specs 1.x-strict-valid by
stripping delta sections at deploy; the remaining 1.x rejections were the
dual-format change deltas themselves — the byte-identical `## Requirements`
mirror and the layer tables in the same file. This Revision retires the
dual-format delta class with one rule:

- **Plain deltas + sidecar.** A change delta under
  `openspec/changes/<id>/specs/<cap>/` is a plain openspec file —
  `## ADDED/MODIFIED/REMOVED Requirements` (plus `## Purpose`), no
  frontmatter, no layer tables, no mirror; openspec validate is its gate.
  The specodelic layer (frontmatter + Constraints/Model/Properties) is
  carried by a sibling `layer.md` sidecar — a real, corpus-linted
  specodelic file whose `traces_to` citations resolve corpus-wide.
- **The id law gains the sidecar arm.** `expected_id_from_path`: a file
  named `layer.md` derives its expected id from its PARENT DIRECTORY name
  plus a `.layer` suffix (`specs/cap-a/layer.md` → `id: cap.a.layer`) —
  the sibling of the `spec.md` rule, keeping sidecars per-capability
  unique and co-archived with their delta. `id: spec`'s retirement logic
  (Revision 18) is untouched.
- **The mirror retires by construction.** `requirement_drift` and
  `dual_format_valid`'s delta-pairing arm police the pairing of a delta
  section with a same-file `## Requirements` mirror — a shape plain
  deltas can no longer produce without failing openspec validation. Both
  retire; the dual-format *capability spec* class (deployed
  `openspec/specs/<cap>/spec.md`) keeps every other rule unchanged.
  `migrate`'s mirror generation retires with it — the wrap path now
  scaffolds the sidecar.

The retirement narrows exactly the shape the corpus already stopped
authoring: spec-integration's intent of record (Revision 18 era) already
declared "change deltas stay plain openspec files", and no deployed
capability spec is invalidated — the capability-spec class keeps every
rule it had. `archive-companion`'s deploy re-assembly (openspec applies,
the companion re-attaches the layer from the archived sidecar) is
tool semantics, recorded in `archive-companion.md` — not a format law.

## Revision 20 — 2026-11-12

**Guard row names the executable regime** (`specodelic-814`). The
Reference Typing `guard` cell stated only the prose-only regime — "a
prose-only guard is machine-uninterpreted (the model-check backend
reports `invariants_checked: []`)" — with no mention of the `**rust:**`
escape hatch; that was never wrong for prose guards but went incomplete
when Revision 15 landed the executable-fragment mechanism. The cell now states both regimes:
prose-only stays exploration-only, honestly uncounted; a cited invariant
Constraint carrying a `**rust:**` fragment executes natively
(model_check.md's `executable_invariants_execute`), where
`no_counterexample` can be honestly earned. No typing rule, closed set,
or table shape changes — wording sync only.

## Revision 21 — 2026-11-13

**Law-kind rows carry one executable body per named case**
(`specodelic-1nhe`). A law Property row named its cases as `**name:**`
labels (Revision 13) but could not say what each case *means*: the
compiler emitted one `todo_predicate!` placeholder block per case, and a
fragment on a law row was rejected outright — one fragment cannot
honestly serve several named cases. The law was therefore executable
only case by case, never at all.

- **The labels stay the enumeration of record.** `**name:**` remains the
  only thing that declares a case; the identity/associativity floor is
  unchanged, and a body never adds, renames or replaces a case. A
  `**rust:**` occurrence is a fragment marker, never a case label (the
  shared parser in `law.rs` is what makes the linter's `law_cases` rule
  and the compiler's block expansion agree on that).
- **The per-case body.** A case carries its own executable body under a
  case key — `**name::**` — followed by the fragment marker in fragment
  position: ``**identity::** `**rust:** v0.len() >= 1` ``. The body is
  emitted verbatim as that case's block body; a case with no body keeps
  the honest `todo_predicate!` placeholder. The closed tag set, the
  fragment-position rule, the hygiene list and the mention-vs-extraction
  rule are unchanged — a body is a fragment like any other.
- **The labeled failures.** A fragment no case key introduces, a second
  body for one case, a body naming a case the row does not enumerate, an
  empty body, a case key that introduces no body, and a case key on a
  non-law row are each a labeled extraction failure naming the rule and
  the offending case — never a silently ignored marker.

One Constraint row reworded under this heading per `append_only_variants`
(`law_requires_cases`); the row's case set is unchanged — the labels
still enumerate, and the body form only ADDS an executable arm beside
them, so nothing valid at Revision 20 is invalidated. The compile.md
rows that stated the law-row rejection and the one-marker-per-cell rule
are reworded to the same effect (compile.md's `fragment_law_rejected`,
`fragment_language_closed`, `predicate_fragment_opt_in`,
`properties_to_proptest`).

## Revision 22 — 2026-11-14

**The outbound-leaf carve-out has one normative home** (`specodelic-mlc`).
The rule that cross-file typed edges (`guard` citations of foreign
constraints, `satisfies`, `observes`, `uses`, and every pack-added
reference field) are outbound leaves — never reachability paths, never
acyclic-edge-set members — was restated in prose across the pack,
observability, and graph-shape specs. It now lives once under Reference
Typing; every other file carries at most one pointer naming that section.
Prose-only consolidation: no id-set, typing, or checker semantics change.
`FORMAT_REVISION` moves 21 → 22 so a consumer can detect the corpus
wording change.

## Revision 23

**Scenario bindings** — the scenario→model binding as data
(`add-scenario-bindings`, ticket specodelic-lksd). 687 scenarios are
EARS-shaped prose; the Model and Constraints are structured; nothing
linked them. Revision 23 adds the missing table, not a new vocabulary:

- **New row kind `scenario_binding`** — the closed object set grows five
  → six under this heading (`append_only_variants`). A binding row lives
  in an optional per-file `### Scenario bindings` table (placed at the
  end of `## Requirements`, one table per file — the
  checklist-manifest precedent: one manifest keyed by item id, the
  binding layer visually separate from prose). Its base field is
  exactly `{id}`, where **the id cell IS the scenario slug**; the
  remaining fields are the four typed reference columns `given` / `on` /
  `asserts` / `verifies` (see Reference Typing above), each optional and
  bindable in any subset.
- **The slug canonicalization is pinned in ONE place, here:** lowercase
  every alphanumeric character; map every run of non-alphanumeric
  characters to a single `-`; trim leading and trailing hyphens. This is
  the algorithm espectacular's `slugify` applies to `#### Scenario:`
  headings — `#### Scenario:` headings are structural (headings, never
  prose), and the slug is the stable join key between spec bindings and
  espectacular contract names. The checker side is
  `linter-scenario_bindings.md` (`scenario_binding_targets_declared_scenario`:
  a binding id must slugify-match exactly one own-file heading).
- **Own-file v1 restriction.** All four binding cells cite own-file rows
  only (`scenario_binding_refs_own_file`). The scenario view projects
  one file's machine; a foreign frame has no lifeline. Cross-file
  bindings stay a named future.
- **Lazy adoption.** The whole table is optional per file; a file
  without it parses zero binding rows and reports zero binding findings
  — adoption is per file, and Revision 23 lands with zero binding
  tables in the corpus (the 687 scenarios gain bindings one file at a
  time, draft status first — the adoption engine is
  `wlkt.1`/`wlkt.2`'s beat, not this revision's).
- **Leaves, not nodes.** The binding fields join no reachability path
  and no acyclic edge set (see the outbound-leaf carve-out above, which
  this revision extends). A binding row is a claim ABOUT the file's
  machine; `single_root_reachable`'s scope stays the four classic row
  kinds, and no binding row needs a `traces_to` of its own.
- **Deliberately out (named, not specced here):** file-scope coverage
  and the unbound-scenario hint (specodelic-pxjn); the scenario card
  view (specodelic-a950); SCXML/Turtle projections (specodelic-3x5l);
  an event/trigger column (multiple transitions sharing one trigger is
  a semantics change nothing in v1 needs); model-checker trace
  comparison (a binding is nearly a trace oracle — future).

## Revision 24

**Bindings provenance + placement** (`add-binding-status-and-h2`,
tickets specodelic-ebdg + specodelic-kbrg). Two amendments to the
Revision 23 scenario layer, both driven by its first rollout
(specodelic-wlkt.1/.2):

- **The `status` cell.** A binding row gains one optional base field,
  `status`, recording the binding's confirmation provenance in the
  closed vocabulary {`draft`, `confirmed`} — the absent cell is
  `draft`, and an empty cell is the absent cell. The column order is
  pinned: `id`, `status`, then the four typed reference columns.
  Status cites no target, so the Reference Typing table is unchanged.
  The scenario card's confidence tiers (add-scenario-card) already
  consume the cell — `confirmed` lifts a row above `unconfirmed`, and
  conform evidence lifts `confirmed` to `attested` — so a typo'd
  value would silently downgrade a claim: the checker side pins
  `scenario_binding_status_closed` (an Issue, like the other closed
  vocabularies) in `linter-scenario_bindings.md`.
- **The h2 placement.** The bindings table may sit as `###
  Scenario bindings` at the end of `## Requirements` (Revision 23's
  spelling) OR as a trailing `## Scenario bindings` h2 — the
  openspec-parseable placement (an h3 under `## Requirements` parses
  as a requirement with no scenarios), which is the spelling the
  corpus adopted first (graph-views, wlkt.1). The parser has
  recognized the table by its own heading since the wlkt.2
  accommodation; this revision pins the acceptance in the format,
  not just the code.

`FORMAT_REVISION` moves 23 → 24 so a consumer can detect the
row-shape and placement change.

## Requirements

### Requirement: Property coverage mirror

Every property row SHALL be verified by exactly one dedicated scenario;
`ah sync` SHALL derive one contract per VERIFIES link.

#### Scenario: referential_integrity

- **WHEN** `specodelic_spec_file()`
- **THEN** `∀ ref ∈ file: lookup(ref) ≠ None`
- **VERIFIES** [[specodelic.referential_integrity]]

#### Scenario: acyclicity

- **WHEN** `specodelic_spec_repo()`
- **THEN** `is_dag(traces_to_graph(repo))`
- **VERIFIES** [[specodelic.acyclicity]]

#### Scenario: rename_naturality

- **WHEN** `specodelic_spec_repo(), specodelic_rename_id()`
- **THEN** **identity:** `rename(I, a, a) == I`  **associativity:** `rename(rename(I,a,b), b,c) == rename(I,a,c)`  **naturality:** `compile(rename(I)) == rename(compile(I))`
- **VERIFIES** [[specodelic.rename_naturality]]

#### Scenario: filename_convention

- **WHEN** `(id, mismatched_filename)` pairs
- **THEN** `check(id, filename) == failed`
- **VERIFIES** [[specodelic.filename_convention]]

#### Scenario: typing_enforced

- **WHEN** `specodelic_property_row_guard()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.typing_enforced]]

#### Scenario: own_intent_reachable

- **WHEN** `spec_repo_with_disconnected_constraint_cluster()`
- **THEN** `check(repo) == failed`
- **VERIFIES** [[specodelic.own_intent_reachable]]

#### Scenario: model_well_formed

- **WHEN** `spec_file_with_transition_target_not_in_states()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.model_well_formed]]

#### Scenario: advisory_cannot_gate

- **WHEN** `guard_field_pointing_at_an_advisory_constraint()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.advisory_cannot_gate]]

#### Scenario: state_guard_citation_accepted

- **WHEN** `transition_guard_citing_a_declared_state()`
- **THEN** `check(file) == passed` — the "has reached state X" guard pattern (Revision 12); a State target gates nothing, it records progress — but it is a legal typed citation
- **VERIFIES** [[specodelic.state_guard_citation_accepted]]

#### Scenario: supersedes_cross_kind_rejected

- **WHEN** `constraint_row_with_supersedes_property_row()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.supersedes_cross_kind_rejected]]

#### Scenario: constraint_derives_from_rejected

- **WHEN** `constraint_row_with_derives_from_column()`
- **THEN** `check(file) == failed` — the Appears-on column is normative, not descriptive: `derives_from` appears on Property rows only (decided of record 2026-10-01, `specodelic-huf`; a constraint is derived FROM by properties, it does not derive), and `ref_kind_compatible` reads the column source-side the same way it already reads `supersedes`' same-kind rule
- **VERIFIES** [[specodelic.constraint_derives_from_rejected]]

#### Scenario: supersedes_cycle_rejected

- **WHEN** `spec_repo_with_supersedes_cycle()`
- **THEN** `check(repo) == failed`
- **VERIFIES** [[specodelic.supersedes_cycle_rejected]]

#### Scenario: no_stored_superseded_flag

- **WHEN** `schema_with_is_superseded_column()`
- **THEN** `check(schema) == rejected` — supersession status is derived (`superseded(x) ⟺ ∃ y. y.supersedes ∋ x`), never stored
- **VERIFIES** [[specodelic.no_stored_superseded_flag]]

#### Scenario: emits_cannot_target_non_effect

- **WHEN** `emits_field_pointing_at_an_invariant_constraint()`
- **THEN** `check(file) == failed` — same shape as `advisory_cannot_gate`, mirrored onto the other direction of the kind-split
- **VERIFIES** [[specodelic.emits_cannot_target_non_effect]]

#### Scenario: satisfies_wrong_kind_rejected

- **WHEN** `satisfies_field_pointing_at_an_invariant_constraint()`
- **THEN** `check(file) == failed` — same shape as `advisory_cannot_gate` and `emits_cannot_target_non_effect`, mirrored onto the third kind-typed reference field
- **VERIFIES** [[specodelic.satisfies_wrong_kind_rejected]]

#### Scenario: extension_point_needs_no_reachability_carveout

- **WHEN** `constraint_row_satisfying_a_foreign_extension_point()`
- **THEN** `check(row) == passed` — `satisfies` adds no reachability obligation; the row is reachable the ordinary way, through its own `traces_to`
- **VERIFIES** [[specodelic.extension_point_needs_no_reachability_carveout]]

#### Scenario: frontmatter_missing_field_rejected

- **WHEN** `frontmatter_missing_statement()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.frontmatter_missing_field_rejected]]

#### Scenario: guardless_transition_rejected

- **WHEN** `transition_row_with_empty_guard()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.guardless_transition_rejected]]

#### Scenario: non_ears_statement_rejected

- **WHEN** `statement_outside_the_five_ears_patterns()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.non_ears_statement_rejected]]

#### Scenario: multi_intent_join_rejected

- **WHEN** `row_id_joined_to_two_intents_via_and()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.multi_intent_join_rejected]]

#### Scenario: coverage_gap_flagged

- **WHEN** `spec_file_with_coverage_gap()`
- **THEN** `lint(file) reports rule == failed`
- **VERIFIES** [[specodelic.coverage_gap_flagged]]

#### Scenario: law_missing_case_rejected

- **WHEN** `law_property_missing_associativity()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.law_missing_case_rejected]]

#### Scenario: orphan_state_rejected

- **WHEN** `state_appearing_in_no_transition()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.orphan_state_rejected]]

#### Scenario: missing_model_section_rejected

- **WHEN** `spec_file_without_states_or_transitions()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.missing_model_section_rejected]]

#### Scenario: invariant_violation_blocks_verify

- **WHEN** `model_with_a_violated_invariant()`
- **THEN** `check(model_check) == failed`
- **VERIFIES** [[specodelic.invariant_violation_blocks_verify]]

#### Scenario: failing_proptest_blocks_verify

- **WHEN** `compiled_proptest_block_that_fails()`
- **THEN** `check(verify) == failed`
- **VERIFIES** [[specodelic.failing_proptest_blocks_verify]]

#### Scenario: prose_does_not_affect_lint

- **WHEN** `two_specs_identical_except_rationale_prose()`
- **THEN** `lint(a) == lint(b)` — differing prose never changes a lint result
- **VERIFIES** [[specodelic.prose_does_not_affect_lint]]

#### Scenario: silently_shrunk_id_set_rejected

- **WHEN** `(r, r')` where a 𝒦-governed id-set member was removed with no Revision heading
- **THEN** `check(revisions) == failed`
- **VERIFIES** [[specodelic.silently_shrunk_id_set_rejected]]

#### Scenario: constraint_kind_out_of_set_rejected

- **WHEN** `constraint_row_with_kind_made_up()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.constraint_kind_out_of_set_rejected]]

#### Scenario: property_kind_out_of_set_rejected

- **WHEN** `property_row_with_kind_audit()`
- **THEN** `check(file) == failed`
- **VERIFIES** [[specodelic.property_kind_out_of_set_rejected]]

