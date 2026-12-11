## ADDED Requirements

### Requirement: Decision record format

A change MAY carry a `decisions.md` file in its root with one or more
`## Decision: <id>` sections. Each section SHALL hold only fixed-schema
tables: an event table (`field | value`), an optional `### Options` table
(`option`, `text`, `chosen`, `edits`), an `### Interpretation` table (`id`,
`kind`, `text`, `quote`, `source`, `grade`), and any further `###` table that
another intent capability declares. Prose is never inspected.

#### Scenario: Well-formed record passes the shape check

- **WHEN** `spk intent check <change-dir>` reads a `decisions.md` whose
  event tables carry exactly the fields `captured_at`, `source`, `said`,
  `said_sha256`, `frame`, `frame_sha256`, `assent`, `tier`, `tier_reason`,
  `originator`, `interpreter` and `verifier`, whose other tables carry
  exactly the declared columns, and whose closed-vocabulary cells are all in
  their sets
- **THEN** no `intent.record_shape` finding is emitted

#### Scenario: Undeclared field or column is a finding

- **WHEN** an event table carries a field outside the declared set, an
  options or interpretation table carries an extra or missing column, or a
  section carries a `###` table that no intent capability declares
- **THEN** an `intent.record_shape` finding names the decision id and the
  field or column

#### Scenario: Change without a decisions file is out of scope

- **WHEN** the change directory has no `decisions.md`
- **THEN** the command reports that no decision record was found and exits 0
  with zero findings (it never fabricates a record)

### Requirement: Closed vocabularies

Decision cells SHALL stay in closed vocabularies: `assent` ∈ {`stated`,
`selected`, `understood`, `ratified`}; `tier` ∈ {`T0`, `T1`, `T2`}; `kind` ∈
{`purpose`, `end_state`, `constraint`, `assumption`}; `grade` ∈ {`stated`,
`ratified`, `standing`, `assumed`}; `chosen` ∈ {`yes`, `no`}.

#### Scenario: Out-of-vocabulary value is a finding

- **WHEN** an `assent`, `tier`, `kind`, `grade` or `chosen` cell holds a value
  outside its set
- **THEN** an `intent.record_shape` finding names the decision, the cell and
  the offending value

### Requirement: Phrase integrity

The `said` cell SHALL hold the human's message normalized: every run of
whitespace (including line breaks) collapsed to one space, then trimmed.
`said_sha256` SHALL be the lowercase hex SHA-256 of that normalized text in
UTF-8. `frame_sha256` SHALL be the SHA-256 of the frame message under the
same normalization.

#### Scenario: Matching phrase hash passes

- **WHEN** the SHA-256 of the `said` cell equals `said_sha256`
- **THEN** no `intent.said_hash` finding is emitted, whether or not any
  transcript is readable

#### Scenario: Edited phrase is caught offline

- **WHEN** the `said` cell has been changed after capture so that its SHA-256
  no longer equals `said_sha256`
- **THEN** an `intent.said_hash` finding names the decision id

### Requirement: Transcript pointers

`source` and `frame` SHALL be pointers `<harness>:<session-id>:<message-id>`
with `<harness>` ∈ {`pi`, `omp`, `codex`}. When the harness's local session
store is readable the command SHALL resolve each pointer; when it is not,
every check that needs the transcript SHALL be labeled `unverifiable`, never
passed.

#### Scenario: Missing store is labeled, never passed

- **WHEN** the session store for a pointer's harness is absent or unreadable
- **THEN** the decision is reported `unverifiable` with the reason, no
  `transcript_verified` label is emitted, and the exit code is unaffected
  unless `--require-transcripts` is given

#### Scenario: Dangling pointer is a finding

- **WHEN** the store is readable but the session or message id does not exist
- **THEN** an `intent.pointer_dangling` finding names the pointer

### Requirement: Frame fidelity

For resolved pointers the command SHALL check that the normalized `source`
text hashes to `said_sha256`, the normalized `frame` text hashes to
`frame_sha256`, the frame precedes the source in the same session, and every
option `text` cell is a verbatim substring of the normalized frame.

#### Scenario: Resolvable record verifies against the transcript

- **WHEN** both pointers resolve, both hashes match, the frame precedes the
  source, and every option text is a verbatim substring of the frame
- **THEN** the report lists the decision as `transcript_verified`

#### Scenario: Rewritten option is caught

- **WHEN** an option `text` cell is not a verbatim substring of the resolved
  frame
- **THEN** an `intent.option_not_in_frame` finding names the decision and the
  option id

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

### Requirement: Unresolved reference advisory

The command SHALL warn, on the advisory channel only, when an interpretation
row's `text` still contains an unresolved reference from the closed list
`this`, `these`, `those`, `the above`, `as above`, `aforementioned`,
`same as`, `option <n>`, matched as whole words and case-insensitively.

#### Scenario: Leftover reference warns without failing

- **WHEN** a `purpose` row's text reads "do option 2 as above"
- **THEN** an `intent.unresolved_reference` advisory names the decision, the
  row id and the matched tokens, and the exit code is unaffected

### Requirement: Transcript capture

`spk intent capture --source <harness>:<session-id>:<message-id>` SHALL read
the named message and the agent message immediately before it in the same
session, and emit a decision-section skeleton. The skeleton holds `said`
(normalized), `said_sha256`, `source`, `frame`, `frame_sha256` and
`captured_at`; the remaining event fields and every table row are left
`TODO`. Capture SHALL NOT write any file unless `--append <decisions.md>` is
given.

#### Scenario: Capture produces a skeleton that verifies

- **WHEN** capture runs on a resolvable user message
- **THEN** the emitted skeleton's `said` and both hashes pass the
  phrase-integrity and transcript-resolution checks unchanged

#### Scenario: Capture of a non-user message is refused

- **WHEN** the source pointer names an assistant or tool message, or a message
  with no preceding agent message
- **THEN** capture fails with a labeled error and a remediation hint, and
  emits nothing

### Requirement: Read-only and model-free

The `spk intent` verbs SHALL never modify a session store, never call a
language model or network service, and never write outside the explicit
`--append` target.

#### Scenario: Check leaves stores untouched

- **WHEN** `spk intent check` and `spk intent capture` run against readable
  stores
- **THEN** the store files' bytes and modification times are unchanged

### Requirement: Intent check exit contract

`spk intent check` SHALL emit through the standard envelope and SHALL exit:

- 0 when there are no findings (advisories and `unverifiable` labels allowed);
- 1 when any `intent.*` finding exists;
- 2 when the change directory is missing or `decisions.md` cannot be parsed,
  with a labeled error and remediation, and with no partial findings.

With `--require-transcripts`, any `unverifiable` label counts as a finding.

#### Scenario: Findings exit 1

- **WHEN** a record has an `intent.grade_inflated` finding
- **THEN** the command exits 1 and the envelope lists the finding with its
  rule id

#### Scenario: Unparseable record exits 2

- **WHEN** `decisions.md` has a decision section with a malformed table
- **THEN** the command exits 2 with a labeled parse error naming the line, and
  emits no findings
