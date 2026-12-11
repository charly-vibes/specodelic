## ADDED Requirements

### Requirement: Decision record format

A change MAY carry a `decisions.md` file in its root with one or more
`## Decision: <id>` sections. Each section SHALL hold only fixed-schema
tables: an event table (`field | value`), an optional `### Options` table
(`option`, `text`, `chosen`, `edits`) and an `### Interpretation` table
(`id`, `kind`, `text`, `quote`, `source`, `grade`, `grounds`). Prose is never
inspected.

#### Scenario: Well-formed record passes the shape check

- **WHEN** `spk intent check <change-dir>` reads a `decisions.md` whose
  event tables carry exactly the fields `captured_at`, `source`, `said`,
  `said_sha256`, `frame`, `frame_sha256`, `assent`, `originator`,
  `interpreter` and `verifier`, whose other tables carry exactly the declared
  columns, and whose closed-vocabulary cells are all in their sets
- **THEN** no `intent.record_shape` finding is emitted

#### Scenario: Undeclared field, column or table is a finding

- **WHEN** an event table carries a field outside the declared set, an
  options or interpretation table carries an extra or missing column, or a
  section carries a `###` table other than Options and Interpretation
- **THEN** an `intent.record_shape` finding names the decision id and the
  field, column or table

#### Scenario: Change without a decisions file is out of scope

- **WHEN** the change directory has no `decisions.md`
- **THEN** the command reports that no decision record was found and exits 0
  with zero findings (it never fabricates a record)

### Requirement: Closed vocabularies

Decision cells SHALL stay in closed vocabularies: `assent` ∈ {`stated`,
`selected`, `understood`, `ratified`}; `kind` ∈ {`purpose`, `end_state`,
`constraint`, `assumption`}; `grade` ∈ {`stated`, `ratified`, `standing`,
`assumed`}; `chosen` ∈ {`yes`, `no`}.

#### Scenario: Out-of-vocabulary value is a finding

- **WHEN** an `assent`, `kind`, `grade` or `chosen` cell holds a value
  outside its set
- **THEN** an `intent.record_shape` finding names the decision, the cell and
  the offending value

### Requirement: Phrase integrity

The `said` cell SHALL hold the human's message normalized: every run of
whitespace (including line breaks) collapsed to one space, then trimmed.
`said_sha256` SHALL be the lowercase hex SHA-256 of that normalized text in
UTF-8. The phrase hash detects edits made after capture; it does not prove
the record against the transcript.

#### Scenario: Matching phrase hash passes

- **WHEN** the SHA-256 of the `said` cell equals `said_sha256`
- **THEN** no `intent.said_hash` finding is emitted

#### Scenario: Edited phrase is caught offline

- **WHEN** the `said` cell has been changed after capture so that its SHA-256
  no longer equals `said_sha256`
- **THEN** an `intent.said_hash` finding names the decision id

### Requirement: Frame hash form

`frame_sha256` SHALL be a 64-character lowercase hex string: the SHA-256 of
the normalized frame message, kept for external verification. The command
SHALL check only its form.

#### Scenario: Malformed frame hash is a finding

- **WHEN** `frame_sha256` is not 64 lowercase hex characters
- **THEN** an `intent.record_shape` finding names the decision and the cell

### Requirement: Opaque provenance pointers

`source` and `frame` SHALL be pointers `<harness>:<session-id>:<message-id>`
with non-empty parts. The command SHALL check only their syntax, SHALL NOT
read any session store, and SHALL label every decision's transcript fidelity
`not_checked` in the report. Verifying the hashes, the frame order and the
option text against the transcript belongs to an external verifier.

#### Scenario: Malformed pointer is a finding

- **WHEN** a `source` or `frame` cell does not have three non-empty
  colon-separated parts
- **THEN** an `intent.record_shape` finding names the decision and the cell

#### Scenario: Fidelity is labeled, never claimed

- **WHEN** a record passes every check
- **THEN** the report lists each decision's transcript fidelity as
  `not_checked`, never as verified

### Requirement: Verbatim quotes

Every interpretation row whose `source` is not `none` SHALL carry a `quote`
that appears verbatim in the text its source names:

- `said` — the `said` cell;
- `option:<id>` — that option's `text` cell;
- `decision:<path>` — the file at that repository-relative path.

#### Scenario: Paraphrase passed off as a quote is caught

- **WHEN** a row's `quote` does not appear verbatim in the text its `source`
  names
- **THEN** an `intent.quote_not_verbatim` finding names the decision, the row
  id and the source

#### Scenario: Unsourced row needs no quote

- **WHEN** a row has `source` `none` and `quote` `none`
- **THEN** no quote finding is emitted for that row

### Requirement: Authority grade derivation

Each interpretation row's grade SHALL be derived mechanically and a row SHALL
NOT claim a grade above it: `stated` needs a verbatim quote from `said`;
`ratified` needs the engagement rule below; `standing` needs a `decision:`
path that resolves; everything else derives `assumed`. `stated`, `ratified`
and `standing` rank above `assumed`.

#### Scenario: Claiming less than derived is allowed

- **WHEN** a row claims `assumed` but its derived grade is `stated`
- **THEN** no finding is emitted (under-claiming authority is never penalized)

### Requirement: Ratification requires engagement

A row SHALL derive `ratified` only when its source names the option with
`chosen` = `yes`, its quote is verbatim in that option's text, and the human
engaged: the option's `edits` cell is non-empty and verbatim in `said`, or
the event's `assent` is `ratified`. Any other option quote derives `assumed`.

#### Scenario: Uncontested recommendation stays assumed

- **WHEN** a row quotes the chosen option, that option's `edits` cell is
  empty, and `assent` is `selected`
- **THEN** the derived grade is `assumed`, and a row claiming `ratified` gets
  an `intent.grade_inflated` finding naming both grades

#### Scenario: Engaged selection derives ratified

- **WHEN** a row quotes the chosen option and that option's `edits` cell is a
  non-empty verbatim substring of `said`
- **THEN** the derived grade is `ratified` and no finding is emitted for a
  row claiming `ratified`

#### Scenario: Quote from an unchosen option derives assumed

- **WHEN** a row's source names an option whose `chosen` is `no`
- **THEN** the derived grade is `assumed`

### Requirement: Required interpretation rows

Each decision whose `assent` is not `stated` SHALL have a non-empty Options
table with exactly one row where `chosen` = `yes`. Each decision SHALL carry
at least one interpretation row. The file as a whole (the change level)
SHALL carry at least one `purpose` row and at least one `end_state` row
across its decisions; later decisions may only refine them with constraints
and assumptions.

#### Scenario: Selection without options is a finding

- **WHEN** `assent` is `selected`, `understood` or `ratified` and the Options
  table is missing, empty, or has zero or more than one chosen row
- **THEN** an `intent.selection_unframed` finding names the decision

#### Scenario: Missing purpose or end state is a finding

- **WHEN** no decision in the file has a `purpose` row, or none has an
  `end_state` row
- **THEN** an `intent.slot_missing` finding names the file and the missing
  kind

#### Scenario: Empty decision is a finding

- **WHEN** a decision section has an empty or missing Interpretation table
- **THEN** an `intent.slot_missing` finding names the decision

### Requirement: Grounding links resolve

Each interpretation row's `grounds` cell SHALL be `none` or a comma-separated
list of `[[id]]` links naming the spec rows the row justifies. Every link
SHALL resolve to an intent, constraint, property, state or transition row in
the deployed corpus (`openspec/specs/`) or in a layer file under the change's
own `specs/` directory.

#### Scenario: Dangling grounding link is a finding

- **WHEN** a `grounds` link names an id that no corpus or change layer row
  defines
- **THEN** an `intent.grounds_dangling` finding names the decision, the row
  id and the link

#### Scenario: Ungrounded row is allowed

- **WHEN** a row's `grounds` cell is `none`
- **THEN** no grounding finding is emitted for that row

### Requirement: Change intent rows are rooted in a decision

When a change carries both a `decisions.md` and one or more layer files under
its `specs/` directory, each layer file's intent row (its frontmatter `id`)
SHALL be named in the `grounds` cell of at least one `purpose` or `end_state`
interpretation row.

#### Scenario: Unrooted intent row is a finding

- **WHEN** a change layer's intent row is grounded by no `purpose` or
  `end_state` row
- **THEN** an `intent.intent_unrooted` finding names the layer file and its
  intent id

#### Scenario: Change without layer files has nothing to root

- **WHEN** the change has a `decisions.md` but no layer files under `specs/`
- **THEN** no `intent.intent_unrooted` finding is emitted

### Requirement: Assumption surface advisory

The command SHALL warn, on the advisory channel only, for each spec row whose
every grounding interpretation row derives `assumed`: that row rests on the
agent's assumptions alone, not on the human's words. The advisory names the
spec row and the interpretation rows that ground it.

#### Scenario: Assumption-only grounding warns without failing

- **WHEN** a constraint row is named only in the `grounds` of rows that
  derive `assumed`
- **THEN** an `intent.rests_on_assumption` advisory names the constraint and
  the grounding rows, and the exit code is unaffected

#### Scenario: Mixed grounding is silent

- **WHEN** a spec row is grounded by at least one row that derives `stated`,
  `ratified` or `standing`
- **THEN** no `intent.rests_on_assumption` advisory is emitted for that row

### Requirement: Unresolved reference advisory

The command SHALL warn, on the advisory channel only, when an interpretation
row's `text` still contains an unresolved reference from the closed list
`this`, `these`, `those`, `the above`, `as above`, `aforementioned`,
`same as`, `option <n>`, matched as whole words and case-insensitively.

#### Scenario: Leftover reference warns without failing

- **WHEN** a `purpose` row's text reads "do option 2 as above"
- **THEN** an `intent.unresolved_reference` advisory names the decision, the
  row id and the matched tokens, and the exit code is unaffected

### Requirement: Read-only and model-free

`spk intent check` SHALL read only the change directory and the spec corpus.
It SHALL never read a session store, never call a language model or network
service, and never write a file.

#### Scenario: Check reads nothing outside the repository

- **WHEN** `spk intent check` runs with `HOME` pointing at an empty directory
- **THEN** its findings and labels are identical to a run with the real
  `HOME`, and no file is created or modified

### Requirement: Intent check exit contract

`spk intent check` SHALL emit through the standard envelope and SHALL exit:

- 0 when there are no findings (advisories and `not_checked` labels allowed);
- 1 when any `intent.*` finding exists;
- 2 when the change directory is missing or `decisions.md` cannot be parsed,
  with a labeled error and remediation, and with no partial findings.

#### Scenario: Findings exit 1

- **WHEN** a record has an `intent.grade_inflated` finding
- **THEN** the command exits 1 and the envelope lists the finding with its
  rule id

#### Scenario: Unparseable record exits 2

- **WHEN** `decisions.md` has a decision section with a malformed table
- **THEN** the command exits 2 with a labeled parse error naming the line, and
  emits no findings
