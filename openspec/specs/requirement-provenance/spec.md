---
id: requirement.provenance
kind: intent
statement: "WHEN a change states its intent in proposal.md, THE provenance check SHALL grade every row the change adds as stated, derived or assumed, verify stated quotes against the intent and derived references against the deployed corpus, and list the assumed rows for human review without failing on them."
---

# requirement-provenance Specification

## Purpose
Show, for every requirement a change adds, whether its authority is the
human's stated intent, the existing corpus, or an agent assumption, so the
human reviews only assumptions and agents can define the rest autonomously.
A change states its intent once in its own `proposal.md` (`## Intent`), a
`### Provenance` table grades each added row `stated` (verbatim quote from
the Intent), `derived` (a deployed corpus row or an `openspec/decisions/`
record), or `assumed` (unlisted — the default, and the review list), and
`spk provenance <change-dir>` checks the grades mechanically: shape, row
and reference resolution, no self-derivation, verbatim quotes, stated
intent rows, the assumed advisory, and the cold-read deixis advisory —
read-only, model-free, exits 0/1/2.

## Constraints

| id                        | kind      | expr                                                                                                                                                              | traces_to                        |
|---------------------------|-----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------|
| intent_section_parseable  | invariant | `the ## Intent section and its Provenance table parse with exactly the columns row, basis, ref, basis ∈ {stated, derived}, one link per row cell and no duplicate row, or the run refuses labeled with exit 2` | [[requirement.provenance]] |
| refs_resolve              | invariant | `every row link names a row of a change layer file, and every derived ref resolves to a deployed corpus row or an existing openspec/decisions file`             | [[requirement.provenance]] |
| stated_quotes_intent      | invariant | `every stated ref is a substring of the whitespace-normalized Intent paragraphs`                                                                                  | [[requirement.provenance]] |
| derived_from_corpus       | invariant | `every derived ref is a deployed corpus row link or an openspec/decisions path`                                                                                   | [[requirement.provenance]] |
| no_self_derivation        | invariant | `no derived ref names a row that a change layer file defines`                                                                                                     | [[requirement.provenance]] |
| intent_rows_stated        | invariant | `every change layer file's intent row is listed with basis stated`                                                                                                 | [[requirement.provenance]] |
| assumed_listed            | advisory  | `every change layer row with no Provenance row is assumed and listed in one advisory per layer, with per-layer stated, derived and assumed counts; the exit code is unchanged` | [[requirement.provenance]] |
| cold_read_advisory        | advisory  | `a closed-list leftover reference (this, these, those, the above, as above, aforementioned, same as, option <n>) in the Intent paragraphs or a change layer intent statement warns and never changes the exit code` | [[requirement.provenance]] |
| read_only_model_free      | invariant | `the check reads only the change directory, the deployed corpus and openspec/decisions, never calls a language model or network service, and never writes a file` | [[requirement.provenance]] |
| finding_effect            | effect    | `provenance.finding(rule, location, detail) — a provenance.* rule failed; the run exits 1 through the standard envelope`                                           | [[requirement.provenance]] |
| refusal_effect            | effect    | `provenance.refusal(detail) — the change, its proposal or its Provenance table could not be read; the run exits 2 with a labeled error and a remediation hint`      | [[requirement.provenance]] |

## Model

### States
- `unread`
- `parsed`
- `clean`
- `flagged` (emits: `[[requirement.provenance.finding_effect]]`)
- `refused` (emits: `[[requirement.provenance.refusal_effect]]`)

### Transitions

| id     | from   | to      | guard                                                                                                                                                                                                                                                       |
|--------|--------|---------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| parse  | unread | parsed  | [[requirement.provenance.intent_section_parseable]] ∧ [[requirement.provenance.read_only_model_free]]                                                                                                                                         |
| refuse | unread | refused | `¬([[requirement.provenance.intent_section_parseable]] ∧ [[requirement.provenance.read_only_model_free]])`                                                                                                                                    |
| pass   | parsed | clean   | [[requirement.provenance.refs_resolve]] ∧ [[requirement.provenance.stated_quotes_intent]] ∧ [[requirement.provenance.derived_from_corpus]] ∧ [[requirement.provenance.no_self_derivation]] ∧ [[requirement.provenance.intent_rows_stated]] |
| flag   | parsed | flagged | `¬([[requirement.provenance.refs_resolve]] ∧ [[requirement.provenance.stated_quotes_intent]] ∧ [[requirement.provenance.derived_from_corpus]] ∧ [[requirement.provenance.no_self_derivation]] ∧ [[requirement.provenance.intent_rows_stated]])` |

## Properties

| id                   | kind | derives_from                                             | generator                        | predicate                                                                                      |
|----------------------|------|----------------------------------------------------------|----------------------------------|------------------------------------------------------------------------------------------------|
| p_parse_or_refuse    | unit | [[requirement.provenance.intent_section_parseable]] | `arbitrary_provenance_table()`   | `(parses ∨ (exit 2 ∧ zero findings ∧ labeled error)) ∧ (extra column, bad basis or duplicate row ⇒ provenance.table_shape)` |
| p_refs_resolve       | unit | [[requirement.provenance.refs_resolve]]            | `row_or_ref_unresolvable()`      | `unknown row ⇒ provenance.row_unknown; unresolvable derived ref ⇒ provenance.ref_unresolved`    |
| p_stated_quote       | unit | [[requirement.provenance.stated_quotes_intent]]    | `stated_ref_with_whitespace()`   | `normalized substring ⇒ silent; any paraphrase ⇒ provenance.quote_not_verbatim`                 |
| p_derived_corpus     | unit | [[requirement.provenance.derived_from_corpus]]     | `derived_ref_kinds()`            | `deployed row link or decisions path ⇒ silent; anything else ⇒ provenance.ref_unresolved`       |
| p_no_self_derivation | unit | [[requirement.provenance.no_self_derivation]]      | `derived_ref_to_change_row()`    | `ref to a row the change defines ⇒ provenance.self_derived`                                    |
| p_intent_stated      | unit | [[requirement.provenance.intent_rows_stated]]      | `layer_intent_missing_or_derived()` | `intent row absent or derived ⇒ provenance.intent_not_stated naming the layer`              |
| p_assumed_listed     | unit | [[requirement.provenance.assumed_listed]]          | `layer_with_unlisted_rows()`     | `unlisted rows ⇒ one advisory listing exactly them ∧ exit code unchanged; none ⇒ no advisory`   |
| p_cold_read          | unit | [[requirement.provenance.cold_read_advisory]]      | `intent_text_with_deixis()`      | `closed-list token ⇒ advisory naming tokens ∧ exit code unchanged`                              |
| p_read_only          | unit | [[requirement.provenance.read_only_model_free]]    | `change_with_empty_home()`       | `results identical with an empty HOME ∧ no file created or modified`                           |
| p_finding_exit       | unit | [[requirement.provenance.finding_effect]]          | `change_with_one_finding()`      | `exit 1 ∧ envelope lists the finding with its provenance.* rule id`                            |
| p_refusal_exit       | unit | [[requirement.provenance.refusal_effect]]          | `malformed_provenance_row()`     | `exit 2 ∧ labeled error naming the line ∧ remediation hint ∧ zero findings`                     |

## Requirements

### Requirement: Intent section

A change's `proposal.md` MAY carry a `## Intent` section: one or more
paragraphs stating the human's intent, optionally followed by a
`### Provenance` table with exactly the columns `row`, `basis` and `ref`.
`basis` SHALL be `stated` or `derived`; each `row` cell SHALL be one `[[id]]`
link and SHALL appear at most once. Specodelic reads only this section of the
proposal.

#### Scenario: Change without an Intent section is out of scope

- **WHEN** `spk provenance <change-dir>` runs on a change whose `proposal.md`
  has no `## Intent` section
- **THEN** the command reports that no intent was found and exits 0 with zero
  findings

#### Scenario: Malformed provenance table is a finding

- **WHEN** the Provenance table has an extra or missing column, a `basis`
  outside {`stated`, `derived`}, a `row` cell that is not one link, or the
  same row twice
- **THEN** a `provenance.table_shape` finding names the row and the cell

### Requirement: Listed rows belong to the change

Every `row` link SHALL name a row defined in a layer file under the change's
own `specs/` directory.

#### Scenario: Row outside the change is a finding

- **WHEN** a `row` link names an id that no change layer file defines
- **THEN** a `provenance.row_unknown` finding names the link

### Requirement: Stated rows quote the intent

A `stated` row's `ref` SHALL appear verbatim in the Intent paragraphs after
both are whitespace-normalized (every whitespace run collapsed to one space,
then trimmed).

#### Scenario: Paraphrase is caught

- **WHEN** a `stated` row's `ref` does not appear in the normalized Intent
  paragraphs
- **THEN** a `provenance.quote_not_verbatim` finding names the row

#### Scenario: Quote across a line break passes

- **WHEN** the quoted words are split over two lines of the Intent paragraph
- **THEN** no finding is emitted for that row

### Requirement: Derived rows cite the corpus

A `derived` row's `ref` SHALL be a `[[link]]` that resolves to a row in the
deployed corpus (`openspec/specs/`), or a repository-relative path to an
existing file under `openspec/decisions/`.

#### Scenario: Unresolvable reference is a finding

- **WHEN** a `derived` ref names no deployed row and no existing decision
  record
- **THEN** a `provenance.ref_unresolved` finding names the row and the ref

### Requirement: No self-derivation

A `derived` ref SHALL NOT name a row defined in the change's own layer files,
including a deployed row the change redefines.

#### Scenario: Citing the change's own row is a finding

- **WHEN** a `derived` ref names a row that a layer file under the change's
  `specs/` defines
- **THEN** a `provenance.self_derived` finding names the row and the ref

### Requirement: Intent rows are stated

When a change carries an `## Intent` section, each layer file under its
`specs/` directory SHALL have its intent row (the frontmatter `id`) listed
with basis `stated`.

#### Scenario: Assumed or derived intent row is a finding

- **WHEN** a change layer's intent row is missing from the Provenance table
  or listed as `derived`
- **THEN** a `provenance.intent_not_stated` finding names the layer file and
  its intent id

### Requirement: Assumed rows are listed

Every constraint, property, state and transition row in the change's layer
files that has no Provenance row SHALL be assumed. The command SHALL emit, on
the advisory channel only, one advisory per layer file listing its assumed
row ids, and SHALL report the per-layer counts of stated, derived and assumed
rows.

#### Scenario: Unlisted rows are reported as assumptions

- **WHEN** a change layer has rows with no Provenance row
- **THEN** one `provenance.assumed` advisory names the layer and every such
  row id, and the exit code is unaffected

#### Scenario: Fully grounded layer has no assumption advisory

- **WHEN** every row of a change layer has a Provenance row
- **THEN** no `provenance.assumed` advisory is emitted for that layer

### Requirement: Cold-read advisory

The command SHALL warn, on the advisory channel only, when the Intent
paragraphs or a change layer's intent `statement` contain a reference that
leans on missing context, from the closed list `this`, `these`, `those`,
`the above`, `as above`, `aforementioned`, `same as`, `option <n>`, matched
as whole words and case-insensitively.

#### Scenario: Leftover reference warns without failing

- **WHEN** the Intent paragraph reads "do option 2 as above"
- **THEN** a `provenance.unresolved_reference` advisory names the location
  and the matched tokens, and the exit code is unaffected

### Requirement: Read-only and model-free

`spk provenance` SHALL read only the change directory, the deployed corpus
and `openspec/decisions/`. It SHALL never call a language model or network
service and never write a file.

#### Scenario: Check writes nothing

- **WHEN** `spk provenance` runs on a change
- **THEN** no file is created or modified, and the results are identical with
  `HOME` pointing at an empty directory

### Requirement: Provenance exit contract

`spk provenance` SHALL emit through the standard envelope and SHALL exit:

- 0 when there are no findings (advisories allowed);
- 1 when any `provenance.*` finding exists;
- 2 when the change directory or its `proposal.md` is missing, or the
  Provenance table cannot be parsed, with a labeled error, a remediation
  hint and no partial findings.

#### Scenario: Findings exit 1

- **WHEN** a change has a `provenance.self_derived` finding
- **THEN** the command exits 1 and the envelope lists the finding with its
  rule id

#### Scenario: Unparseable table exits 2

- **WHEN** the Provenance table is malformed beyond column checks (for
  example a row with fewer cells than the header)
- **THEN** the command exits 2 with a labeled error naming the line, and
  emits no findings
