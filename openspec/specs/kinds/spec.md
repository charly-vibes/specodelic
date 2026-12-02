---
id: kinds
kind: intent
statement: "THE kinds spec SHALL define the field set, sub-kind values, and shape-validity rule for each of the six schema objects (Intent, Constraint, State, Transition, Property, scenario_binding) that every specodelic file instantiates."
---

# Kinds

The five objects of `𝒦` — `Intent`, `Constraint`, `State`, `Transition`,
`Property` — are referenced constantly throughout this repo but have never
been specified *as subjects* in their own right (`STATUS.md` §4, P0). This
file is that specification: for each kind, its exact field set and which
values its own internal `kind` column (where it has one) may take. Every
later checker — `linter.frontmatter` through `linter.coverage` — assumes a
row has already been correctly bucketed into one of these five before it
runs its own check; this file is what makes that bucketing itself a
checkable fact instead of an unstated assumption.

## Purpose

The five objects of `𝒦` — `Intent`, `Constraint`, `State`, `Transition`,
`Property` — are referenced constantly throughout this repo but have never
been specified *as subjects* in their own right (`STATUS.md` §4, P0). This
file is that specification: for each kind, its exact field set and which
values its own internal `kind` column (where it has one) may take. Every
later checker — `linter.frontmatter` through `linter.coverage` — assumes a
row has already been correctly bucketed into one of these five before it
runs its own check; this file is what makes that bucketing itself a
checkable fact instead of an unstated assumption.

## Constraints

| id                    | kind      | expr                                                                                                                                            | traces_to | satisfies |
|------------------------|-----------|------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------|
| kind_enum_closed        | invariant | `the five kinds are exactly {Intent, Constraint, State, Transition, Property}, one per top-level section of a spec file (frontmatter, Constraints table, Model/States, Model/Transitions, Properties table)` | [[kinds]] |          |
| intent_row_shape        | invariant | `an Intent row is the file's frontmatter block; its fields are exactly {id, kind, statement}, with kind == "intent", plus optionally-declared frontmatter keys (currently `checked_against_core`, per `AGENTS.md`'s convention — see Revision 7)`                                    | [[kinds]] |          |
| constraint_row_shape    | invariant | `a Constraint row is one row of the Constraints table; its base fields are exactly {id, kind, expr, traces_to}, optionally followed by typed reference columns — each such column must be declared in `specodelic.md`'s Reference Typing table (currently `satisfies`, `observes`) and carries no meaning beyond that typing; kind ∈ {invariant, advisory, effect, extension_point}, extended per-file by the active packs' declared kinds (openspec/specs/packs/spec.md fiber kinds — never narrower, see linter-schema_shape Notes)`   | [[kinds]] |          |
| state_row_shape         | invariant | `a State row is one bullet under Model/States; its fields are exactly {id, emits?} and it has no kind column of its own — states are named variants, never a typed column; `emits` is optional and, when present, must resolve to a Constraint with kind == "effect" (see `specodelic.md`'s Reference Typing table) — a state with no `emits` is a bare automaton state, not a Moore state, and both are well-formed` | [[kinds]] |          |
| transition_row_shape    | invariant | `a Transition row is one row of the Model/Transitions table; its fields are exactly {id, from, to, guard}, with no kind column of its own`              | [[kinds]] |          |
| property_row_shape      | invariant | `a Property row is one row of the Properties table; its fields are exactly {id, kind, derives_from, generator, predicate}, with kind ∈ {unit, law}, extended per-file by the active packs' declared kinds (openspec/specs/packs/spec.md fiber kinds — never narrower, see linter-schema_shape Notes)`     | [[kinds]] |          |
| scenario_binding_row_shape | invariant | `a scenario_binding row is one row of the file's `Scenario bindings` table — `### Scenario bindings` at the end of `## Requirements` (Revision 23) or a trailing `## Scenario bindings` h2 (Revision 24, the openspec-parseable placement the corpus uses); its base fields are {id} plus the optional status cell, where the id cell IS the scenario slug — the slug of exactly one `#### Scenario:` heading of the same file under the one pinned canonicalization (specodelic.md Revision 23) — and the optional status cell records the binding's confirmation provenance in the closed vocabulary {draft, confirmed}, absent ≡ draft (Revision 24); the four typed reference columns the Reference Typing table declares (given, on, asserts, verifies) follow, each citing own-file rows only; a binding row carries no kind column of its own` | [[kinds]] |          |
| kind_field_extensible   | invariant | `a Constraint or Property row's own kind value-set is one instance of [[specodelic.append_only_variants]] — it grows only under a new Revision heading in this file, never silently` | [[kinds]] |          |
| kind_assignment_failure | effect | `kinds.kind_assignment_failure(detail)` | [[kinds]] | [[errors.envelope_error_kind]] ∧ [[errors.exit_code_mapping]] ∧ [[errors.remediation_hint_present]] |
| shape_check_failure | effect | `kinds.shape_check_failure(detail)` | [[kinds]] | [[errors.envelope_error_kind]] ∧ [[errors.exit_code_mapping]] ∧ [[errors.remediation_hint_present]] |

## Model

### States
- `unclassified`
- `kind_assigned`
- `shape_checked`
- `passed`
- `kind_failed` (emits: `[[kinds.kind_assignment_failure]]`)
- `shape_failed` (emits: `[[kinds.shape_check_failure]]`)

### Transitions

| id           | from           | to             | guard                                                                                                                                                                                                                                                                       |
|--------------|----------------|----------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| begin        | unclassified   | kind_assigned  | `row belongs to exactly one of the five sections (frontmatter / Constraints table / Model States / Model Transitions / Properties table)`                                                                                                                                    |
| assign_ok    | kind_assigned  | shape_checked  | [[kinds.kind_enum_closed]]                                                                                                                                                                                                                                                    |
| assign_fail | kind_assigned | kind_failed | `¬([[kinds.kind_enum_closed]])` |
| accept       | shape_checked  | passed         | `(row.kind==Intent ∧ [[kinds.intent_row_shape]]) ∨ (row.kind==Constraint ∧ [[kinds.constraint_row_shape]]) ∨ (row.kind==State ∧ [[kinds.state_row_shape]]) ∨ (row.kind==Transition ∧ [[kinds.transition_row_shape]]) ∨ (row.kind==Property ∧ [[kinds.property_row_shape]]) ∨ (row.is_scenario_binding ∧ [[kinds.scenario_binding_row_shape]])` |
| reject | shape_checked | shape_failed | `¬((row.kind==Intent ∧ [[kinds.intent_row_shape]]) ∨ (row.kind==Constraint ∧ [[kinds.constraint_row_shape]]) ∨ (row.kind==State ∧ [[kinds.state_row_shape]]) ∨ (row.kind==Transition ∧ [[kinds.transition_row_shape]]) ∨ (row.kind==Property ∧ [[kinds.property_row_shape]]) ∨ (row.is_scenario_binding ∧ [[kinds.scenario_binding_row_shape]]))` |


## Properties

| id                                    | kind | derives_from                       | generator                                                      | predicate                                                                                                                                                                                             |
|-----------------------------------------|------|-----------------------------------------|---------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| unknown_kind_rejected                    | unit | [[kinds.kind_enum_closed]]             | `row_belonging_to_a_sixth_section()` | `**rust:** { let text = v0.as_str(); let schema = specodelic::acset::schema::canonical(); let mut widened = schema.clone(); widened.objects.insert(specodelic::acset::schema::ObjectId::new("Actions")); let rejected = specodelic::acset::schema::check(&widened).is_err(); let closed = specodelic::acset::schema::check(&schema).is_ok(); rejected && closed && text.contains("## Actions") }` — `check(row) == failed` |
| intent_missing_statement_rejected        | unit | [[kinds.intent_row_shape]]             | `intent_row_without_statement()` | `**rust:** { let mut missing = false; if let Err(err) = specodelic::spec::parse_str(&v0) { missing = format!("{err:?}").contains("statement"); } missing }` — `check(row) == failed` |
| constraint_row_extra_field_rejected      | unit | [[kinds.constraint_row_shape]]         | `constraint_row_with_extra_field(extra_field: "guard")`                          | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.row_shape_closed") }` — `check(row) == failed`                                                                                                                                                                                |
| state_row_with_extra_field_rejected      | unit | [[kinds.state_row_shape]]              | `state_row_with_extra_field(extra_field: "kind")`                                | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.row_shape_closed") }` — `check(row) == failed`                                                                                                                                                                                |
| transition_missing_guard_rejected        | unit | [[kinds.transition_row_shape]]         | `transition_row_without_guard()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.guard_required") }` — `check(row) == failed` |
| property_row_bad_subkind_rejected        | unit | [[kinds.property_row_shape]]           | `property_row_with_kind_audit()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.property_kind_closed") }` — `check(row) == failed` |
| subkind_addition_without_revision_rejected | unit | [[kinds.kind_field_extensible]]      | `diff_adding_subkind_value_with_no_new_Revision_heading()`           | `**rust:** { let before = specodelic::fixtures::specs::materialize("revision_before_governed_id_set_change").expect("the prior revision materializes"); let after = v0.as_str(); let findings = specodelic::lint::revision::check_pair(&before, after).expect("the revision pair parses"); findings.iter().any(|f| f.change == specodelic::lint::revision::ChangeKind::GrownSilently && f.member == "advisory") }` — `check(diff) == failed`                                                                                                                                                                               |
| constraint_row_advisory_accepted         | unit | [[kinds.constraint_row_shape]]         | `constraint_row_with_kind_advisory()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` |
| constraint_row_effect_accepted           | unit | [[kinds.constraint_row_shape]]         | `constraint_row_with_kind_effect()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` |
| state_row_emits_accepted                 | unit | [[kinds.state_row_shape]]              | `state_row_with_effect_emits()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` |
| state_row_without_emits_still_passes     | unit | [[kinds.state_row_shape]]              | `state_row_without_emits()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` — `emits` is optional, not a second required field |
| state_row_emits_wrong_kind_rejected      | unit | [[kinds.state_row_shape]]              | `state_row_with_invariant_emits()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.ref_kind_compatible") }` — `check(row) == failed` |
| constraint_row_extension_point_accepted  | unit | [[kinds.constraint_row_shape]]         | `constraint_row_with_kind_extension_point()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` |
| scenario_binding_extra_field_rejected    | unit | [[kinds.scenario_binding_row_shape]]   | `scenario_binding_row_with_extra_field(extra_field: "kind")` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::rule_fired(&spec, "linter.row_shape_closed") }` — `check(row) == failed` |
| scenario_binding_typed_cells_accepted    | unit | [[kinds.scenario_binding_row_shape]]   | `scenario_binding_row_with_given_and_verifies()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` — the four reference cells are optional in any subset |
| well_formed_row_passes                   | unit | [[kinds.kind_enum_closed]]             | `arbitrary_well_formed_row_of_one_kind()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); specodelic::fixtures::specs::lint_clean(&spec) }` — `check(row) == passed` |
| kind_shape_naturality                    | law  | [[kinds.kind_enum_closed]]             | `arbitrary_row_of_one_kind(), kinds_rename_id()` | **identity:** `assigned_kind(rename(row,a,a)) == assigned_kind(row)`  **associativity:** `assigned_kind(rename(rename(row,a,b),b,c)) == assigned_kind(rename(row,a,c))` — renaming a row's id never changes which of the five kinds it belongs to  **identity::** `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let files = vec![(std::path::PathBuf::from("fx.md"), v0.as_str().to_string())]; let outcome = specodelic::rename::run(&files, &v1, &v1).expect("the identity rename succeeds"); let kind = spec.properties.first().expect("the fixture carries a Property row").kind.clone().unwrap_or_default(); outcome.writes.is_empty() && kind == "unit" }` **associativity::** `**rust:** { let files = vec![(std::path::PathBuf::from("fx.md"), v0.as_str().to_string())]; let first = specodelic::rename::run(&files, &v1, "fx.p_mid").expect("the first rename succeeds"); let mid_files = vec![(std::path::PathBuf::from("fx.md"), first.writes[0].1.clone())]; let second = specodelic::rename::run(&mid_files, "fx.p_mid", "fx.p_final").expect("the second rename succeeds"); let chained = specodelic::spec::parse_str(&second.writes[0].1).expect("the renamed fixture parses"); let direct = specodelic::rename::run(&files, &v1, "fx.p_final").expect("the direct rename succeeds"); let direct_spec = specodelic::spec::parse_str(&direct.writes[0].1).expect("the renamed fixture parses"); let kind_of = |s: &specodelic::spec::Spec| s.properties.iter().find(|r| r.id == "p_final").and_then(|r| r.kind.clone()).unwrap_or_default(); kind_of(&chained) == kind_of(&direct_spec) && kind_of(&chained) == "unit" }` |
| kind_assignment_failure_label_asserted | unit | [[kinds.kind_assignment_failure]] | `kind_assignment_failure_raised()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let fired = specodelic::fixtures::specs::rule_fired(&spec, "linter.property_kind_closed"); let sites = specodelic::fixtures::specs::label_sites("kinds", "kinds.kind_assignment_failure").expect("the corpus text is readable"); fired && sites.constraint_row && sites.property_row && sites.note }` — `error_label == "kinds.kind_assignment_failure"` — renaming the label touches the error Constraint, this property, and its note together (EDGE-002) |
| shape_check_failure_label_asserted | unit | [[kinds.shape_check_failure]] | `shape_check_failure_raised()` | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the materialized fixture parses"); let fired = specodelic::fixtures::specs::rule_fired(&spec, "linter.every_transition_valid"); let sites = specodelic::fixtures::specs::label_sites("kinds", "kinds.shape_check_failure").expect("the corpus text is readable"); fired && sites.constraint_row && sites.property_row && sites.note }` — `error_label == "kinds.shape_check_failure"` — renaming the label touches the error Constraint, this property, and its note together (EDGE-002) |
## Notes

**Fiber-kind extension of the base subkind sets (2026-10-03, beads
`specodelic-ung`):** a domain pack's `## Kinds` rows declare
pack-qualified fiber kinds (e.g. `empirical.statistic`), and a base
Constraint/Property row's `kind` column accepts them when the pack is
active for the file — the closed-set walkers' effective set is
base ∪ active-pack-fiber, never narrower (the base sets above do not
grow; `kind_field_extensible`'s append-only discipline is untouched —
the extension is per-fiber, governed by `openspec/specs/packs/spec.md`, and dissolves
when the pack is not active, firing the labeled finding instead of
passing silently). The empirical-registry pack is the first consumer:
its kind targets the base Properties table's `kind` column directly
(the sibling packs' kinds live in pack-added sections, which is why
they never needed this).

**Two different things are called "kind" in this repo, and they must not be
conflated.** `𝒦`'s five objects (`Intent`, `Constraint`, `State`,
`Transition`, `Property`) are what this file calls *kinds* — which section
of a spec file a row lives in. Separately, two of those kinds carry their
*own* `kind` column as one of their fields: a Constraint row's `kind`
(currently only `invariant`) and a Property row's `kind` (`unit` or
`law`). These are sub-classifications *within* an already-assigned 𝒦-kind,
not alternate values of it — a Property row with `kind: "law"` is still a
`Property` in `𝒦`'s sense, never a sixth object. Flagging this as
**CLAR-002** (same shape as `STATUS.md`'s open `CLAR-001`, the
`coverage`/`linter.coverage` collision): worth an explicit rename in a
future revision (e.g. `subkind` for the column, reserving `kind` for the
𝒦-level classification alone) rather than leaving two meanings on one
word. Not resolved here, since renaming a live column is exactly the kind
of change that should go through `rename_naturality`, not be done by hand.

`property_row_shape`'s `kind ∈ {unit, law}` is the authoritative home for
the enum `linter-schema_shape.md`'s `EXCL-001` wants a third member added
to (`kind = "audit"`, for claims like `no_prose_field_parsed` that are
about the parser's implementation rather than about spec-file content).
When `EXCL-001` is actioned, this file's `property_row_shape` constraint
is what gets a new Revision, and `property_row_bad_subkind_rejected`'s
generator would need to change from a rejection case to an acceptance
case for `kind: "audit"` specifically.

**A gap surfaced writing this file, folded into `specodelic.md` as
Revision 4 (same session, per `AGENTS.md`):** nothing before this file
required a Constraint row's `kind` or a Property row's `kind` to come from
a closed set at all — `frontmatter_valid` only ever checked the file-level
`kind == "intent"`. A Property row with `kind: "made_up"` had no
constraint anywhere rejecting it. `constraint_row_shape` and
`property_row_shape` above close that, and `specodelic.md` now carries
matching top-level invariants (`constraint_kind_closed`,
`property_kind_closed`) tracing back to this file. **Follow-up closed the
same session:** `linter-schema_shape.md` now owns and enforces both — see
its `kind_ok` transition and the two `..._kind_invalid_rejected`
properties.

**The four `*_row_shape` constraints above are now decided, not just
stated (2026-11-13, ticket `specodelic-3632`):** they were constraints
without an enforcing checker — a Constraint row carrying an extra column
(`guard`) or a State bullet carrying an extra field (`kind`) parsed
without a finding, so the corpus could not decide the rows that claim
those shapes are rejected. `linter.row_shape_closed` (family
`linter-schema_shape`) now decides them: a row's field set must be
exactly its kind's base fields plus the typed reference columns the
Reference Typing table declares — an undeclared column is a finding. The
reference-column half is read live from the Schema-as-data (never a
hardcoded list that could drift); the base-field half mirrors the four
constraints above. Checked against `specodelic.md`'s constraint list
first (AGENTS.md check #3): the claim was already stated here, so no new
corpus constraint was invented — the rule enforces the existing rows, it
does not add a claim of its own.

## Revision 2

`constraint_row_shape`'s `kind` set widens from `{invariant}` to
`{invariant, advisory}` — `kind_field_extensible` exercised exactly as it
was designed to be, one Revision heading per widening, nothing silent.
An `advisory` Constraint is still fully a row of the Constraints table
(same four fields, same table); the only place its meaning differs is
outside this file entirely, in `specodelic.md`'s Reference Typing table,
which now types `guard`'s target as `Constraint, kind == invariant` —
this file owns *row shape*, not *what other rows may reference a row*, so
that cross-row rule correctly lives there and not here. `property_kind_closed`
is untouched: `EXCL-001`'s pending `audit` value is a separate, still-open
question and this Revision takes no position on it.

## Revision 3

Two changes, both from `specodelic.md` Revision 6, folded in here the
same session per `AGENTS.md`:

- **`constraint_row_shape`'s `kind` set widens again**, from
  `{invariant, advisory}` to `{invariant, advisory, effect}`. Same pattern
  as Revision 2 — one more `kind_field_extensible`-governed widening, row
  shape itself untouched (still `{id, kind, expr, traces_to}`). What an
  `effect`-kind Constraint means to other rows is again a cross-row fact
  that lives in `specodelic.md`'s Reference Typing table, not here: only
  `emits` may target one, the same way only `guard` may target an
  `invariant` one.
- **`state_row_shape` gains an optional field, `emits`.** This *is* a
  row-shape change, unlike the two `kind` widenings above — State's field
  set moves from `{id}` to `{id, emits?}`, which is why it's stated as its
  own bullet rather than folded into the `kind_field_extensible` framing.
  `emits` gives a State the output half of a Moore machine (states,
  transitions, and a function from state to output — only the first two
  had anywhere to live before this). Making it optional rather than
  required means a plain automaton state and a Moore state are both
  well-formed `State` rows; nothing about existing specs (none of which
  use `emits`) becomes invalid by this widening, so `variant_set_grows_only`-
  style backward compatibility holds automatically. See `USAGE.md` for the
  worked pattern (a reducer's three phases, each with its own `emits`).

- **`kind_field_extensible`'s wording was also corrected**, independent of
  either change above: it used to restate, in its own words, the same
  "grows only via Revision" rule `specodelic.md`'s `append_only_variants`
  already stated for variant tables — the two had drifted slightly out of
  sync (compare Revision 5's wording of `append_only_variants` against
  this file's `kind_field_extensible` at the time). `specodelic.md`
  Revision 6 generalized `append_only_variants` to cover kind value-sets
  and the Reference Typing table too; this file's row now just cites that
  one rule instead of keeping a second copy of the logic.

## Revision 4

`constraint_row_shape`'s `kind` set widens a third time, from
`{invariant, advisory, effect}` to `{invariant, advisory, effect,
extension_point}`, folded in from `specodelic.md` Revision 7 the same
session per `AGENTS.md`. Same pattern as Revisions 2 and 3 — row shape
itself is untouched (still exactly `{id, kind, expr, traces_to}`); only
the closed value-set `kind_field_extensible` governs grows by one member.
An `extension_point` row states a contract a *consumer's* code must
satisfy (a method signature, a behavioral expectation) rather than an
invariant this file's own author enforces — what makes a Constraint
reference *that* row meaningful lives, as with `effect`/`emits`, entirely
outside this file, in `specodelic.md`'s Reference Typing table, which now
types a new field, `satisfies`, at `Constraint, kind == extension_point
only`. `constraint_row_extension_point_accepted` above is the matching
acceptance case, added the same way `constraint_row_advisory_accepted`
and `constraint_row_effect_accepted` were.

## Revision 5

`constraint_row_shape` stated its fields as *exactly*
`{id, kind, expr, traces_to}` — but the format already carries optional
typed reference columns beside `traces_to`: Revision 7 of
`specodelic.md` added `satisfies` (USAGE §2.6's five-column example), and
Revision 9 adds `observes`. The "exactly four fields" reading and the
Reference Typing table contradicted each other — HITL ticket
`specodelic-mp1` row 9 asked which governs; this Revision answers: the
table governs.

- `constraint_row_shape` now states the general rule: base fields are
  exactly `{id, kind, expr, traces_to}`, plus optional typed reference
  columns — each such column must be declared in `specodelic.md`'s
  Reference Typing table, and carries no meaning beyond that typing (the
  table row is the whole contract). No `observes` special case — the
  next field costs one typing row, zero shape edits.
- No existing file changes meaning: every optional column in use
  (`satisfies`) was already valid under the table-driven reading; the
  narrowing "exactly four" was the only reading it violated, and no
  checker enforced it.

Row shape is otherwise untouched — the same
general-rule-instead-of-special-case move as `kind_field_extensible`.

## Revision 6

`EXCL-001` is resolved by dissolution — `property_row_shape`'s kind set
stays `{unit, law}` and no `audit` member is added (HITL ticket
`specodelic-mp1` row 5, user-approved 2026-09-30, advised by a typed Jev
evaluation, jev-1.13.0, confidence 1.00).

The only instance that ever motivated an `audit` kind was
`linter-schema_shape.md`'s `no_prose_field_parsed` — a claim about the
parser's implementation, framed as "verified by code audit, not by a
runnable PBT case". That framing was wrong: the claim is mechanically
testable by a planted-prose differential parse (generate a spec with
prose in `rationale`/`description`, parse, assert no parsed row contains
it). An enum member whose definition is "not machine-verified" would
crack the format's promise that Properties are runnable, and
`kind_field_extensible` should be spent when the shape genuinely needs
it — not on a singleton. The rewrite of that property to a runnable
`unit` row lands with the corpus-reconciliation work (`specodelic-cxq`);
a genuinely unrunnable implementation claim remains a possible future
widening, on demand and under a Revision heading, as always.

## Revision 7

Two spec-text fixes from the Rule-of-5 corpus review (2026-10-01,
`specodelic-x4w`, CORR-002 + CORR-003, both MEDIUM) — rewordings that
narrow nothing, folded under one Revision heading:

- **`reject`'s guard was a tautology.** It read
  `¬(intent_row_shape ∧ constraint_row_shape ∧ state_row_shape ∧
  transition_row_shape ∧ property_row_shape)` — but no single row can
  satisfy all five mutually-exclusive shape conditions (a frontmatter
  block is never also a table row), so the conjunction is always false
  and `reject` fired unconditionally from `shape_checked`:
  well-formed rows had both `accept` and `reject` enabled — a
  non-deterministic model. Fixed to negate the applicable disjunct:
  `¬((row.kind==Intent ∧ intent_row_shape) ∨ (row.kind==Constraint ∧
  constraint_row_shape) ∨ …)` — exactly one disjunct applies per row,
  and its negation is the rejection condition. Contrast (kept as-is):
  `linter-graph_shape.md`'s same-shaped `reject` is correct — its four
  conjuncts co-apply to one artifact (the whole graph), not to five
  alternative shapes of one row.
- **`intent_row_shape` acknowledges optionally-declared frontmatter
  keys.** It read "fields are exactly {id, kind, statement}", but ten
  corpus files carry a fourth key, `checked_against_core` (the
  `AGENTS.md` convention recording a core-check pass) — documented in
  `openspec/specs/AGENTS.md`, undeclared in the format. `constraint_row_shape`
  received the optional-declared-columns carve-out in
  `specodelic.md` Revision 9's move (this file's Revision 5); the
  Intent layer never did. Now: base fields stay exactly
  `{id, kind, statement}`, plus optionally-declared frontmatter keys
  (currently `checked_against_core`, per `AGENTS.md`'s convention).
  No linter change accompanies this — `frontmatter_valid` is a subset
  check (it never rejects unknown keys) and stays one; the spec text is
  the only guard, and the pinning fixture
  (`extra_frontmatter_key_lints_clean`, tests/cli.rs) asserts the
  tool-level reading: a spec carrying the key lints clean, and the
  parser captures it as an extra field rather than dropping it.

## Revision 8

**The sixth object: `scenario_binding`** (`add-scenario-bindings`,
ticket specodelic-lksd, specodelic.md Revision 23). The statement's
object set grows five → six (Intent, Constraint, State, Transition,
Property, scenario_binding — the append-only growth
`append_only_variants` governs). New in this revision:

- **`scenario_binding_row_shape`** — base field exactly `{id}` (the id
  cell IS the scenario slug, pinned to the one slugify algorithm in
  specodelic.md Revision 23), plus the four Reference Typing columns
  `given`/`on`/`asserts`/`verifies` (own-file, State/Transition/State/
  Constraint). No kind column of its own — like State and Transition,
  the row is a structural fact, not a classified claim.
- **The shape guards grow a disjunct** (`accept`/`reject`): a binding
  row is shape-checked by its own constraint, exactly like the other
  five — one disjunct applies per row, keeping the model
  deterministic (Revision 7's tautology lesson).
- **Deriving properties** — `scenario_binding_extra_field_rejected`
  (the undeclared-column case `row_shape_closed` fires on) and
  `scenario_binding_typed_cells_accepted` (the reference cells are
  optional in any subset). The prose of `kind_shape_naturality` still
  says "five kinds" — its identity/associativity claims are unchanged
  by a sixth member, and renaming discipline treats a binding id like
  any other id.

## Requirements

### Requirement: Property coverage mirror

Every property row SHALL be verified by exactly one dedicated scenario;
`ah sync` SHALL derive one contract per VERIFIES link.

#### Scenario: unknown_kind_rejected

- **WHEN** `row_belonging_to_a_sixth_section()`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.unknown_kind_rejected]]

#### Scenario: intent_missing_statement_rejected

- **WHEN** `intent_row_without_statement()`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.intent_missing_statement_rejected]]

#### Scenario: constraint_row_extra_field_rejected

- **WHEN** `constraint_row_with_extra_field(extra_field: "guard")`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.constraint_row_extra_field_rejected]]

#### Scenario: state_row_with_extra_field_rejected

- **WHEN** `state_row_with_extra_field(extra_field: "kind")`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.state_row_with_extra_field_rejected]]

#### Scenario: transition_missing_guard_rejected

- **WHEN** `transition_row_without_guard()`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.transition_missing_guard_rejected]]

#### Scenario: property_row_bad_subkind_rejected

- **WHEN** `property_row_with_kind_audit()`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.property_row_bad_subkind_rejected]]

#### Scenario: subkind_addition_without_revision_rejected

- **WHEN** `diff_adding_subkind_value_with_no_new_Revision_heading()`
- **THEN** `check(diff) == failed`
- **VERIFIES** [[kinds.subkind_addition_without_revision_rejected]]

#### Scenario: constraint_row_advisory_accepted

- **WHEN** `constraint_row_with_kind_advisory()`
- **THEN** `check(row) == passed`
- **VERIFIES** [[kinds.constraint_row_advisory_accepted]]

#### Scenario: constraint_row_effect_accepted

- **WHEN** `constraint_row_with_kind_effect()`
- **THEN** `check(row) == passed`
- **VERIFIES** [[kinds.constraint_row_effect_accepted]]

#### Scenario: state_row_emits_accepted

- **WHEN** `state_row_with_effect_emits()`
- **THEN** `check(row) == passed`
- **VERIFIES** [[kinds.state_row_emits_accepted]]

#### Scenario: state_row_without_emits_still_passes

- **WHEN** `state_row_without_emits()` — no `emits`
- **THEN** `check(row) == passed` — `emits` is optional, not a second required field
- **VERIFIES** [[kinds.state_row_without_emits_still_passes]]

#### Scenario: state_row_emits_wrong_kind_rejected

- **WHEN** `state_row_with_invariant_emits()`
- **THEN** `check(row) == failed`
- **VERIFIES** [[kinds.state_row_emits_wrong_kind_rejected]]

#### Scenario: constraint_row_extension_point_accepted

- **WHEN** `constraint_row_with_kind_extension_point()`
- **THEN** `check(row) == passed`
- **VERIFIES** [[kinds.constraint_row_extension_point_accepted]]

#### Scenario: well_formed_row_passes

- **WHEN** `arbitrary_well_formed_row_of_one_kind()`
- **THEN** `check(row) == passed`
- **VERIFIES** [[kinds.well_formed_row_passes]]

#### Scenario: kind_shape_naturality

- **WHEN** `arbitrary_row_of_one_kind(), kinds_rename_id()`
- **THEN** **identity:** `assigned_kind(rename(row,a,a)) == assigned_kind(row)`  **associativity:** `assigned_kind(rename(rename(row,a,b),b,c)) == assigned_kind(rename(row,a,c))` — renaming a row's id never changes which of the five kinds it belongs to
- **VERIFIES** [[kinds.kind_shape_naturality]]

#### Scenario: kind_assignment_failure_label_asserted

- **WHEN** `kind_assignment_failure_raised()`
- **THEN** `error_label == "kinds.kind_assignment_failure"` — renaming the label touches the error Constraint, this property, and its note together (EDGE-002)
- **VERIFIES** [[kinds.kind_assignment_failure_label_asserted]]

#### Scenario: shape_check_failure_label_asserted

- **WHEN** `shape_check_failure_raised()`
- **THEN** `error_label == "kinds.shape_check_failure"` — renaming the label touches the error Constraint, this property, and its note together (EDGE-002)
- **VERIFIES** [[kinds.shape_check_failure_label_asserted]]

