## ADDED Requirements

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
