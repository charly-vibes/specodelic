---
id: intent.record.layer
kind: intent
statement: "WHEN a change carries a decisions.md record, THE intent check SHALL verify each decision's shape, phrase hash, transcript pointers, verbatim quotes and authority grades, labeling unreadable transcripts unverifiable and never claiming that an interpretation is correct."
---

# intent-record — dual-format layer (sidecar)

## Purpose
Keep each human decision together with the context it was made in (the
answered agent message and its full option set), and check mechanically that
the agent's interpretation neither rewrites the human's words nor claims more
authority than its quotes support.

## Constraints

| id                   | kind      | expr                                                                                                                                                                                                 | traces_to             |
|----------------------|-----------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------|
| record_parseable     | invariant | `every Decision section parses into its declared event, options and interpretation tables, or the run refuses labeled with exit 2 and emits no partial findings`                                        | [[intent.record.layer]] |
| shape_closed         | invariant | `event fields, options columns and interpretation columns are exactly the declared sets, every other table is one an intent capability declares, and assent, tier, kind, grade and chosen cells stay in their closed vocabularies`                              | [[intent.record.layer]] |
| hash_integrity       | invariant | `sha256(normalize(said)) == said_sha256, where normalize collapses every whitespace run to one space and trims; the check needs no transcript`                                                          | [[intent.record.layer]] |
| pointer_honesty      | invariant | `a resolvable pointer is verified (normalized source and frame hashes match, frame precedes source in one session, every option text is verbatim in the frame); an unreadable store labels the check unverifiable, never verified` | [[intent.record.layer]] |
| quotes_verbatim      | invariant | `every interpretation row with source ≠ none carries a quote that is a verbatim substring of its source text: said, the named option text, or the resolved decision path`                              | [[intent.record.layer]] |
| grade_not_inflated   | invariant | `claimed grade ≤ derived grade: stated needs a said quote; ratified needs a quote from the chosen option plus engagement (edits verbatim in said, or assent = ratified); standing needs a resolving decision path; all else derives assumed` | [[intent.record.layer]] |
| selection_framed     | invariant | `assent ∈ {selected, understood, ratified} ⇒ the options table is non-empty with exactly one chosen row`                                                                                               | [[intent.record.layer]] |
| slots_present        | invariant | `every decision has ≥ 1 interpretation row, and the file has ≥ 1 purpose row and ≥ 1 end_state row across its decisions`                                                                               | [[intent.record.layer]] |
| reference_advisory   | advisory  | `an interpretation text containing a closed-list unresolved reference (this, these, those, the above, as above, aforementioned, same as, option <n>) warns on the advisory channel and never changes the exit code` | [[intent.record.layer]] |
| capture_faithful     | invariant | `capture emits normalized said, both hashes and both pointers that pass hash_integrity and pointer_honesty unchanged, refuses non-user or frameless sources labeled, and writes only to an explicit --append target` | [[intent.record.layer]] |
| read_only_model_free | invariant | `the intent verbs never modify a session store, never call a language model or network service, and never write outside the explicit --append target`                                                  | [[intent.record.layer]] |
| finding_effect       | effect    | `intent.finding(rule, decision, detail) — an intent.* rule failed for the named decision; the run exits 1 through the standard envelope`                                                                | [[intent.record.layer]] |
| refusal_effect       | effect    | `intent.refusal(detail) — the record could not be read or parsed; the run exits 2 with a labeled error and a remediation hint`                                                                          | [[intent.record.layer]] |

## Model

### States
- `unread`
- `parsed`
- `resolved`
- `clean`
- `flagged` (emits: `[[intent.record.layer.finding_effect]]`)
- `refused` (emits: `[[intent.record.layer.refusal_effect]]`)

### Transitions

| id      | from     | to       | guard                                                                                                                                                                                                 |
|---------|----------|----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| parse   | unread   | parsed   | [[intent.record.layer.record_parseable]]                                                                                                                                                              |
| refuse  | unread   | refused  | `¬([[intent.record.layer.record_parseable]])`                                                                                                                                                         |
| resolve | parsed   | resolved | [[intent.record.layer.pointer_honesty]] ∧ [[intent.record.layer.read_only_model_free]]                                                                                                                |
| pass    | resolved | clean    | [[intent.record.layer.shape_closed]] ∧ [[intent.record.layer.hash_integrity]] ∧ [[intent.record.layer.quotes_verbatim]] ∧ [[intent.record.layer.grade_not_inflated]] ∧ [[intent.record.layer.selection_framed]] ∧ [[intent.record.layer.slots_present]] |
| flag    | resolved | flagged  | `¬([[intent.record.layer.shape_closed]] ∧ [[intent.record.layer.hash_integrity]] ∧ [[intent.record.layer.quotes_verbatim]] ∧ [[intent.record.layer.grade_not_inflated]] ∧ [[intent.record.layer.selection_framed]] ∧ [[intent.record.layer.slots_present]])` |

## Properties

| id                   | kind | derives_from                                   | generator                          | predicate                                                                                          |
|----------------------|------|------------------------------------------------|------------------------------------|----------------------------------------------------------------------------------------------------|
| p_parse_or_refuse    | unit | [[intent.record.layer.record_parseable]]       | `arbitrary_decisions_text()`       | `parses ∨ (exit 2 ∧ zero findings ∧ labeled error)`                                                 |
| p_shape_closed       | unit | [[intent.record.layer.shape_closed]]           | `record_with_extra_field_or_value()` | `extra field, column or out-of-vocabulary value ⇒ intent.record_shape finding naming it`          |
| p_hash_offline       | unit | [[intent.record.layer.hash_integrity]]         | `arbitrary_said_with_whitespace()` | `capture-normalized said verifies offline; any single-character edit ⇒ intent.said_hash finding`  |
| p_unverifiable       | unit | [[intent.record.layer.pointer_honesty]]        | `record_with_absent_store()`       | `absent store ⇒ unverifiable label ∧ never transcript_verified ∧ exit unaffected`                  |
| p_option_rewrite     | unit | [[intent.record.layer.pointer_honesty]]        | `record_with_mutated_option()`     | `option text not verbatim in resolved frame ⇒ intent.option_not_in_frame finding`                  |
| p_quote_verbatim     | unit | [[intent.record.layer.quotes_verbatim]]        | `row_with_paraphrased_quote()`     | `quote ∉ source text ⇒ intent.quote_not_verbatim finding naming row and source`                     |
| p_grade_derivation   | unit | [[intent.record.layer.grade_not_inflated]]     | `arbitrary_row_option_assent()`    | `finding ⟺ claimed grade > derived grade; uncontested chosen option with empty edits derives assumed` |
| p_selection_framed   | unit | [[intent.record.layer.selection_framed]]       | `selected_decision_without_options()` | `non-stated assent ∧ chosen-row count ≠ 1 ⇒ intent.selection_unframed finding`                   |
| p_slots              | unit | [[intent.record.layer.slots_present]]          | `file_without_end_state()`         | `missing file-level purpose or end_state, or an empty decision ⇒ intent.slot_missing finding`      |
| p_reference_advisory | unit | [[intent.record.layer.reference_advisory]]     | `row_text_with_deixis()`           | `closed-list token ⇒ advisory naming tokens ∧ exit code unchanged`                                  |
| p_capture_roundtrip  | unit | [[intent.record.layer.capture_faithful]]       | `fixture_session_store()`          | `capture(user message) skeleton passes hash and pointer checks; capture(assistant message) refused labeled` |
| p_read_only          | unit | [[intent.record.layer.read_only_model_free]]   | `fixture_session_store()`          | `store bytes and mtimes identical before and after check and capture`                              |
| p_finding_exit       | unit | [[intent.record.layer.finding_effect]]         | `record_with_one_finding()`        | `exit 1 ∧ envelope lists the finding with its intent.* rule id`                                    |
| p_refusal_exit       | unit | [[intent.record.layer.refusal_effect]]         | `malformed_decisions_table()`      | `exit 2 ∧ labeled error naming the line ∧ remediation hint ∧ zero findings`                         |

## Requirements
### Requirement: Layer sidecar contract

This sidecar is the dual-format layer for the `intent-record` capability and
SHALL be deployed verbatim by the archive companion; the plain deltas in
`spec.md` beside it are its openspec face.

#### Scenario: Archive deploys the layer

- **WHEN** `just archive-change id=add-intent-decision-record` runs after the
  change is implemented
- **THEN** the capability deploys with this layer attached fail-closed
