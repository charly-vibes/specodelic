---
id: requirement.provenance.layer
kind: intent
statement: "WHEN a change states its intent in proposal.md, THE provenance check SHALL grade every row the change adds as stated, derived or assumed, verify stated quotes against the intent and derived references against the deployed corpus, and list the assumed rows for human review without failing on them."
---

# requirement-provenance — dual-format layer (sidecar)

## Purpose
Show, for every requirement a change adds, whether its authority is the
human's stated intent, the existing corpus, or an agent assumption, so the
human reviews only assumptions and agents can define the rest autonomously.

## Constraints

| id                        | kind      | expr                                                                                                                                                              | traces_to                        |
|---------------------------|-----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------|
| intent_section_parseable  | invariant | `the ## Intent section and its Provenance table parse with exactly the columns row, basis, ref, basis ∈ {stated, derived}, one link per row cell and no duplicate row, or the run refuses labeled with exit 2` | [[requirement.provenance.layer]] |
| refs_resolve              | invariant | `every row link names a row of a change layer file, and every derived ref resolves to a deployed corpus row or an existing openspec/decisions file`             | [[requirement.provenance.layer]] |
| stated_quotes_intent      | invariant | `every stated ref is a substring of the whitespace-normalized Intent paragraphs`                                                                                  | [[requirement.provenance.layer]] |
| derived_from_corpus       | invariant | `every derived ref is a deployed corpus row link or an openspec/decisions path`                                                                                   | [[requirement.provenance.layer]] |
| no_self_derivation        | invariant | `no derived ref names a row that a change layer file defines`                                                                                                     | [[requirement.provenance.layer]] |
| intent_rows_stated        | invariant | `every change layer file's intent row is listed with basis stated`                                                                                                 | [[requirement.provenance.layer]] |
| assumed_listed            | advisory  | `every change layer row with no Provenance row is assumed and listed in one advisory per layer, with per-layer stated, derived and assumed counts; the exit code is unchanged` | [[requirement.provenance.layer]] |
| cold_read_advisory        | advisory  | `a closed-list leftover reference (this, these, those, the above, as above, aforementioned, same as, option <n>) in the Intent paragraphs or a change layer intent statement warns and never changes the exit code` | [[requirement.provenance.layer]] |
| read_only_model_free      | invariant | `the check reads only the change directory, the deployed corpus and openspec/decisions, never calls a language model or network service, and never writes a file` | [[requirement.provenance.layer]] |
| finding_effect            | effect    | `provenance.finding(rule, location, detail) — a provenance.* rule failed; the run exits 1 through the standard envelope`                                           | [[requirement.provenance.layer]] |
| refusal_effect            | effect    | `provenance.refusal(detail) — the change, its proposal or its Provenance table could not be read; the run exits 2 with a labeled error and a remediation hint`      | [[requirement.provenance.layer]] |

## Model

### States
- `unread`
- `parsed`
- `clean`
- `flagged` (emits: `[[requirement.provenance.layer.finding_effect]]`)
- `refused` (emits: `[[requirement.provenance.layer.refusal_effect]]`)

### Transitions

| id     | from   | to      | guard                                                                                                                                                                                                                                                       |
|--------|--------|---------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| parse  | unread | parsed  | [[requirement.provenance.layer.intent_section_parseable]] ∧ [[requirement.provenance.layer.read_only_model_free]]                                                                                                                                         |
| refuse | unread | refused | `¬([[requirement.provenance.layer.intent_section_parseable]] ∧ [[requirement.provenance.layer.read_only_model_free]])`                                                                                                                                    |
| pass   | parsed | clean   | [[requirement.provenance.layer.refs_resolve]] ∧ [[requirement.provenance.layer.stated_quotes_intent]] ∧ [[requirement.provenance.layer.derived_from_corpus]] ∧ [[requirement.provenance.layer.no_self_derivation]] ∧ [[requirement.provenance.layer.intent_rows_stated]] |
| flag   | parsed | flagged | `¬([[requirement.provenance.layer.refs_resolve]] ∧ [[requirement.provenance.layer.stated_quotes_intent]] ∧ [[requirement.provenance.layer.derived_from_corpus]] ∧ [[requirement.provenance.layer.no_self_derivation]] ∧ [[requirement.provenance.layer.intent_rows_stated]])` |

## Properties

| id                   | kind | derives_from                                             | generator                        | predicate                                                                                      |
|----------------------|------|----------------------------------------------------------|----------------------------------|------------------------------------------------------------------------------------------------|
| p_parse_or_refuse    | unit | [[requirement.provenance.layer.intent_section_parseable]] | `arbitrary_provenance_table()`   | `(parses ∨ (exit 2 ∧ zero findings ∧ labeled error)) ∧ (extra column, bad basis or duplicate row ⇒ provenance.table_shape)` |
| p_refs_resolve       | unit | [[requirement.provenance.layer.refs_resolve]]            | `row_or_ref_unresolvable()`      | `unknown row ⇒ provenance.row_unknown; unresolvable derived ref ⇒ provenance.ref_unresolved`    |
| p_stated_quote       | unit | [[requirement.provenance.layer.stated_quotes_intent]]    | `stated_ref_with_whitespace()`   | `normalized substring ⇒ silent; any paraphrase ⇒ provenance.quote_not_verbatim`                 |
| p_derived_corpus     | unit | [[requirement.provenance.layer.derived_from_corpus]]     | `derived_ref_kinds()`            | `deployed row link or decisions path ⇒ silent; anything else ⇒ provenance.ref_unresolved`       |
| p_no_self_derivation | unit | [[requirement.provenance.layer.no_self_derivation]]      | `derived_ref_to_change_row()`    | `ref to a row the change defines ⇒ provenance.self_derived`                                    |
| p_intent_stated      | unit | [[requirement.provenance.layer.intent_rows_stated]]      | `layer_intent_missing_or_derived()` | `intent row absent or derived ⇒ provenance.intent_not_stated naming the layer`              |
| p_assumed_listed     | unit | [[requirement.provenance.layer.assumed_listed]]          | `layer_with_unlisted_rows()`     | `unlisted rows ⇒ one advisory listing exactly them ∧ exit code unchanged; none ⇒ no advisory`   |
| p_cold_read          | unit | [[requirement.provenance.layer.cold_read_advisory]]      | `intent_text_with_deixis()`      | `closed-list token ⇒ advisory naming tokens ∧ exit code unchanged`                              |
| p_read_only          | unit | [[requirement.provenance.layer.read_only_model_free]]    | `change_with_empty_home()`       | `results identical with an empty HOME ∧ no file created or modified`                           |
| p_finding_exit       | unit | [[requirement.provenance.layer.finding_effect]]          | `change_with_one_finding()`      | `exit 1 ∧ envelope lists the finding with its provenance.* rule id`                            |
| p_refusal_exit       | unit | [[requirement.provenance.layer.refusal_effect]]          | `malformed_provenance_row()`     | `exit 2 ∧ labeled error naming the line ∧ remediation hint ∧ zero findings`                     |

## Requirements
### Requirement: Layer sidecar contract

This sidecar is the dual-format layer for the `requirement-provenance`
capability and SHALL be deployed verbatim by the archive companion; the plain
deltas in `spec.md` beside it are its openspec face.

#### Scenario: Archive deploys the layer

- **WHEN** `just archive-change id=add-requirement-provenance` runs after the
  change is implemented
- **THEN** the capability deploys with this layer attached fail-closed
