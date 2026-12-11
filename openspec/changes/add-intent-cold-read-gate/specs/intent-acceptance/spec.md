## ADDED Requirements

### Requirement: Consequence-based tier

A decision SHALL carry a `### Consequences` table (`id`, `consequence`,
`severity`, `reversible`) with `severity` ∈ {`routine`, `standard`,
`one_way`, `uncertain`} and `reversible` ∈ {`yes`, `no`}. The derived tier
SHALL be the worst row: `routine` with `reversible` = `yes` gives T0;
`standard` gives T1; `one_way`, `uncertain` or `reversible` = `no` gives T2.
A declared `tier` below the derived tier is a finding.

#### Scenario: Understated tier is a finding

- **WHEN** a decision declares `tier` T1 but one consequence row has
  `severity` `one_way`
- **THEN** an `intent.tier_understated` finding names the decision, the
  declared tier, the derived tier and the row that forced it

#### Scenario: Uncertain severity rounds up

- **WHEN** the worst consequence row has `severity` `uncertain`
- **THEN** the derived tier is T2

#### Scenario: Missing consequences block every tier but T0

- **WHEN** a decision declares T1 or T2 and has no `### Consequences` table
- **THEN** an `intent.consequences_missing` finding names the decision

### Requirement: Tier history is monotone for agents

A decision MAY carry a `### Tier history` table (`at`, `tier`, `by`,
`reason`) in chronological order, with `by` either `agent:<name>` or
`human:<pointer>`. A row that lowers the tier relative to the previous row
SHALL be by a human whose pointer resolves to a human message, or be a
finding.

#### Scenario: Agent lowering a tier is a finding

- **WHEN** a tier-history row lowers T2 to T1 with `by` `agent:pi/claude`
- **THEN** an `intent.tier_lowered_by_agent` finding names the decision and
  the row

#### Scenario: Human lowering a tier is allowed

- **WHEN** a lowering row has `by` `human:<pointer>` and the pointer resolves
  to a user message, or is labeled `unverifiable` when the store is absent
- **THEN** no tier finding is emitted for that row

### Requirement: Backbrief record

Every T1 or T2 decision SHALL carry a `### Backbrief` table (`field | value`)
with exactly the fields `reader`, `reader_family`, `interpreter_family`,
`reader_competence`, `inputs`, `answer_chosen`, `answer_rejected`,
`answer_violation`, `answer_purpose`, `identifiers`, `judge`,
`judge_verdict`, `reviewed_by` and `reviewed_at`. T0 decisions MAY omit it.

#### Scenario: Missing backbrief at T1 is a finding

- **WHEN** a T1 or T2 decision has no Backbrief table, or the table is missing
  a declared field
- **THEN** an `intent.backbrief_missing` finding names the decision and any
  missing fields

### Requirement: Blind backbrief inputs

The backbrief `inputs` cell SHALL be exactly `said+frame+options`: the reader
received the human's phrase, the frame and the options, and never the
Interpretation table. Any other value is a finding.

#### Scenario: Reader shown the interpretation is a finding

- **WHEN** `inputs` names the interpretation (for example
  `said+frame+options+interpretation`)
- **THEN** an `intent.backbrief_not_blind` finding names the decision

### Requirement: Discriminating backbrief answers

The backbrief SHALL be scored mechanically: `answer_chosen` must equal the
chosen option id; `answer_rejected` must equal the set of unchosen option ids;
every comma-separated `identifiers` entry must appear verbatim in `said` or in
the chosen option's text; and `answer_violation` must be non-empty.

#### Scenario: Wrong chosen option is divergent

- **WHEN** `answer_chosen` names an option other than the chosen one
- **THEN** an `intent.backbrief_divergent` finding names the decision and the
  field

#### Scenario: Paraphrased identifier is divergent

- **WHEN** an `identifiers` entry is not a verbatim substring of `said` or the
  chosen option text
- **THEN** an `intent.backbrief_divergent` finding names the identifier

#### Scenario: Decision without options scores only what exists

- **WHEN** the decision's assent is `stated` and it has no Options table
- **THEN** `answer_chosen` and `answer_rejected` must be `none`, and only the
  identifiers, violation and purpose rules apply

### Requirement: Reader competence and independence

The backbrief SHALL state `reader_competence` as non-empty text. When
`reader_family` equals `interpreter_family`, a T2 decision SHALL get a finding
and a T1 decision an advisory. The command SHALL describe family difference
as recorded, never as proven independence.

#### Scenario: Same-family reader at T2 is a finding

- **WHEN** a T2 backbrief has `reader_family` equal to `interpreter_family`
- **THEN** an `intent.reader_not_independent` finding names the decision

#### Scenario: Same-family reader at T1 warns

- **WHEN** a T1 backbrief has `reader_family` equal to `interpreter_family`
- **THEN** an advisory names the decision and the exit code is unaffected

### Requirement: Recorded equivalence verdict

`judge_verdict` SHALL be one of `equivalent`, `divergent` or `unjudged`, as
recorded by the external judge named in `judge`. Specodelic SHALL NOT compute
semantic equivalence. A `divergent` verdict SHALL block every accepted
status.

#### Scenario: Divergent verdict blocks acceptance

- **WHEN** `judge_verdict` is `divergent` and the acceptance `status` is
  `provisional`, `ratified` or `verified`
- **THEN** an `intent.accepted_while_divergent` finding names the decision

### Requirement: Acceptance record

Each decision SHALL carry an `### Acceptance` table (`field | value`) with the
fields `status`, `window_opened_at`, `window_hours`, `reversible_how`,
`human_assent`, `delta_shown`, `verification` and `superseded_by`. `status`
SHALL be one of `captured`, `interpreted`, `cold_read`, `provisional`,
`awaiting_human`, `ratified`, `verified`, `challenged` or `superseded`.
Unused fields hold `none`.

#### Scenario: Unknown status is a finding

- **WHEN** `status` holds a value outside the closed set
- **THEN** an `intent.record_shape` finding names the decision and the value

### Requirement: Default acceptance for T0

A T0 decision SHALL be `provisional` without a human reply only when
`window_opened_at` is a timestamp, `window_hours` is a positive integer, the
window has elapsed at check time, and `reversible_how` is non-empty.

#### Scenario: Unannounced window blocks default acceptance

- **WHEN** a T0 decision is `provisional` with `window_opened_at` `none`, a
  window that has not elapsed, or an empty `reversible_how`
- **THEN** an `intent.default_acceptance_invalid` finding names the decision
  and the unmet condition

### Requirement: Provisional acceptance for T1

A T1 decision SHALL be `provisional` only when its backbrief has no findings
and its `judge_verdict` is `equivalent`.

#### Scenario: Unjudged T1 cannot be provisional

- **WHEN** a T1 decision is `provisional` and its `judge_verdict` is
  `unjudged`
- **THEN** an `intent.default_acceptance_invalid` finding names the decision

### Requirement: T2 is never deemed accepted

A T2 decision SHALL NOT be `provisional`. It MAY be `ratified` only when
`delta_shown` points to an agent message that quotes every `assumed`
interpretation row's text verbatim, and `human_assent` points to a later user
message, both after `reviewed_at`.

#### Scenario: Silence is not acceptance at T2

- **WHEN** a T2 decision is `provisional`, or `ratified` with `human_assent`
  `none`
- **THEN** an `intent.t2_not_ratified` finding names the decision

#### Scenario: Read-back missing an assumption is a finding

- **WHEN** the resolved `delta_shown` message does not contain the text of an
  `assumed` row verbatim
- **THEN** an `intent.readback_incomplete` finding names the decision and the
  row id

#### Scenario: Assent before the read-back is a finding

- **WHEN** the resolved `human_assent` message precedes the `delta_shown`
  message or `reviewed_at`
- **THEN** an `intent.t2_not_ratified` finding names the ordering violation

### Requirement: Verified is distinct from ratified

A decision SHALL be `verified` only when `verification` names a concrete
check reference (test id, rule id or run id) and the decision was previously
`provisional` or `ratified`. Human approval alone never makes a decision
`verified`.

#### Scenario: Verified without a reference is a finding

- **WHEN** `status` is `verified` and `verification` is `none`
- **THEN** an `intent.verified_without_evidence` finding names the decision

### Requirement: Asymmetric challenges

A decision MAY carry a `### Challenges` table (`id`, `by`, `pointer`,
`evidence`, `outcome`) with `outcome` ∈ {`upheld`, `rejected`, `void`}. A
human challenge SHALL be `upheld` without evidence. An agent challenge with
`evidence` `none` SHALL be `void`. An upheld challenge SHALL leave the status
`challenged` or `superseded`.

#### Scenario: Human challenge always prevails

- **WHEN** a challenge has `by` `human:<pointer>` and an outcome other than
  `upheld`
- **THEN** an `intent.human_challenge_overridden` finding names the decision
  and the challenge

#### Scenario: Unevidenced agent challenge is void

- **WHEN** a challenge has `by` `agent:<name>`, `evidence` `none` and an
  outcome other than `void`
- **THEN** an `intent.challenge_unevidenced` finding names the challenge

#### Scenario: Upheld challenge reopens the decision

- **WHEN** a challenge is `upheld` and `status` is `provisional`, `ratified`
  or `verified`
- **THEN** an `intent.challenge_ignored` finding names the decision
