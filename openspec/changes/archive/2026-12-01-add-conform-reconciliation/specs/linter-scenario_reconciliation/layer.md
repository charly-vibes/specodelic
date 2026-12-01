---
id: linter.scenario_reconciliation.layer
kind: intent
statement: "WHEN a lint run carries conform records (--conform-records), THE linter SHALL fire scenario_reconciliation_orphan_record on every record whose id equals no declared `#### Scenario:` slug under exact string equality, SHALL fire scenario_reconciliation_missing_binding on every declared slug that records exercise while its owning file carries no binding row, SHALL fire scenario_reconciliation_divergence on every record whose exercised transitions are not a subset of its binding row's on set, SHALL run no reconciliation check over a run that carries no records, and SHALL report every reconciliation finding on the warnings channel with exit 0."
---

<!-- Error labels are file-id-namespaced (error-contract): an error
(effect) Constraint's expr reads `<owning-file-id>.<variant_head>(field, …)`
and the owning id is THIS file's own id — `linter.scenario_reconciliation.layer`
while the layer rides the change; the archive companion re-keys that
namespace to the deployed spec id when it attaches the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| exact_join | invariant | `a record reconciles only when its id equals — by exact string equality, never a prefix, suffix, or case-insensitive match — a `#### Scenario:` slug declared somewhere in the linted corpus (join-by-convention is pinned, spec-audit GAP-1); a record joining nothing is itself the orphan advisory naming the id, never a silent no-op` | [[linter.scenario_reconciliation.layer]] |
| ledger_comparison | invariant | `divergence is SET arithmetic over the two ledgers only — the record's distinct trimmed trace actions versus the binding row's on cell resolved to own-file Transition ids — and never a re-report of conform's own verdicts (a trace touching an undeclared transition is conform's indictment already); a slug with records but no binding row is its own advisory naming both ledgers (evidence exists, claim missing)` | [[linter.scenario_reconciliation.layer]] |
| skip_without_records | invariant | `a lint run carrying no conform records runs no reconciliation check and reports zero reconciliation findings — absence of records is absence of evidence, never evidence of cleanliness (the checker is skipped, never fabricated)` | [[linter.scenario_reconciliation.layer]] |
| advisory_channel | invariant | `every reconciliation finding rides the warnings channel with exit 0 and never lands on the issues channel — the lint baseline gate reads issues only, so a divergent ledger can never fail a stage` | [[linter.scenario_reconciliation.layer]] |
| finding_reported | effect | `linter.scenario_reconciliation.layer.finding_reported(rule, record) — every reconciliation violation renders as one labeled advisory naming the rule id, the owning file (or the records ledger for orphans), and the record id` | [[linter.scenario_reconciliation.layer]] |

## Model

### States

- `unreconciled`
- `reconciled`
- `divergences_reported` (emits: `[[linter.scenario_reconciliation.layer.finding_reported]]`)

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| reconcile | unreconciled | reconciled | `the lint run carries conform records ∧ every record's id exactly matches a declared scenario slug ([[linter.scenario_reconciliation.layer.exact_join]]) ∧ every exercised transition set is a subset of its binding row's on set ([[linter.scenario_reconciliation.layer.ledger_comparison]])` |
| report_divergences | unreconciled | divergences_reported | `the lint run carries conform records ∧ ¬(every record's id exactly matches a declared scenario slug ∧ every exercised transition set is a subset of its binding row's on set)` |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| orphan_record_fires | unit | [[linter.scenario_reconciliation.layer.exact_join]] | `record_with_unknown_slug()` | `rule_fired(spec, "scenario_reconciliation_orphan_record")` |
| near_miss_never_matches | unit | [[linter.scenario_reconciliation.layer.exact_join]] | `prefix_suffix_and_case_near_miss_slugs()` | `three orphan advisories; zero joins` |
| covered_trace_clean | unit | [[linter.scenario_reconciliation.layer.exact_join]] | `record_matching_one_declared_slug()` | `zero reconciliation findings` |
| divergence_fires | unit | [[linter.scenario_reconciliation.layer.ledger_comparison]] | `record_off_the_on_set()` | `one divergence advisory naming scenario, binding row, and record` |
| missing_binding_fires | unit | [[linter.scenario_reconciliation.layer.ledger_comparison]] | `record_exercising_an_unbound_slug()` | `one missing-binding advisory naming both ledgers` |
| undeclared_transition_not_doubled | unit | [[linter.scenario_reconciliation.layer.ledger_comparison]] | `record_touching_an_undeclared_transition()` | `conform reports the verdict; the reconciliation speaks only about the on-set gap` |
| no_records_no_findings | unit | [[linter.scenario_reconciliation.layer.skip_without_records]] | `lint_run_without_records()` | `zero reconciliation findings, checker skipped` |
| findings_warn_never_fail | unit | [[linter.scenario_reconciliation.layer.advisory_channel]] | `corpus_with_reconciliation_findings()` | `every finding on the warnings channel; exit 0; zero issues` |
| violation_labeled | unit | [[linter.scenario_reconciliation.layer.finding_reported]] | `corpus_with_reconciliation_findings()` | `every advisory names rule id, file, and record` |

## Requirements

### Requirement: Records join declared scenarios by exact identity

The linter SHALL fire `scenario_reconciliation_orphan_record` on every
record whose id equals no declared `#### Scenario:` slug under exact
string equality.

#### Scenario: Orphan record fires

- **WHEN** `record_with_unknown_slug()`
- **THEN** `rule_fired(spec, "scenario_reconciliation_orphan_record")`
- **VERIFIES** [[linter.scenario_reconciliation.layer.orphan_record_fires]]

#### Scenario: Near-miss is an orphan, never a match

- **WHEN** `prefix_suffix_and_case_near_miss_slugs()`
- **THEN** `three orphan advisories; zero joins`
- **VERIFIES** [[linter.scenario_reconciliation.layer.near_miss_never_matches]]

### Requirement: Evidence diverging from the on-set is reported

The linter SHALL fire `scenario_reconciliation_divergence` on every
record whose exercised transitions are not a subset of its binding
row's `on` cell, naming the scenario, the binding row, and the record.

#### Scenario: Trace off the on-set fires

- **WHEN** `record_off_the_on_set()`
- **THEN** `one divergence advisory naming scenario, binding row, and record`
- **VERIFIES** [[linter.scenario_reconciliation.layer.divergence_fires]]

#### Scenario: Exercised but unbound slug fires

- **WHEN** `record_exercising_an_unbound_slug()`
- **THEN** `one missing-binding advisory naming both ledgers`
- **VERIFIES** [[linter.scenario_reconciliation.layer.missing_binding_fires]]

### Requirement: The checker runs only when records are supplied

The linter SHALL skip the reconciliation pass entirely when the lint
run carries no conform records.

#### Scenario: Flag absent stays silent

- **WHEN** `lint_run_without_records()`
- **THEN** `zero reconciliation findings, checker skipped`
- **VERIFIES** [[linter.scenario_reconciliation.layer.no_records_no_findings]]

### Requirement: Reconciliation findings are advisory

The linter SHALL report every reconciliation finding on the warnings
channel with exit 0, never on the issues channel.

#### Scenario: Divergence never fails the gate

- **WHEN** `corpus_with_reconciliation_findings()`
- **THEN** `every finding on the warnings channel; exit 0; zero issues`
- **VERIFIES** [[linter.scenario_reconciliation.layer.findings_warn_never_fail]]
