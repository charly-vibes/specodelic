# Proposal: add-intent-cold-read-gate

## Why

`add-intent-decision-record` proves a decision record is *intact*: the
human's words are unedited, the options are verbatim from the frame, the
quotes are real and the grades aren't inflated. It does not prove that the
interpretation can be *understood* without the transcript. It also says
nothing about when a decision may be acted on.

The owner set two requirements (session decision d4, recorded in
`../add-intent-decision-record/decisions.md`): "cold read with references
should be a gate", and "most will be ok until proven wrong".

Verified protocol research (`.wai/projects/specodelic/research/2026-12-11-title-spk-usage-across-pi-omp-codex-traces-gr.md`,
Addenda D and E) shows how professions do both without turning them into
rituals:

- **AS 1215:** a cold reader with *defined* competence;
- **I-PASS synthesis by receiver** and the **Army backbrief:** the receiver
  restates the intent before acting;
- **DO-178C software levels** and **Bezos Type 1/2 decisions:** rigor scales
  with consequence, and an uncertain tier rounds up;
- **FRE 301:** a rebuttable presumption shifts only the burden of producing
  evidence;
- **EU 2006/123 art. 13, FRCP 36, Apache voting:** default acceptance only
  with an announced window and real reversibility;
- **GDPR Recital 32:** silence is not consent where it matters;
- **BeurkG §17:** the final text is read back.

The documented failure modes the gate is built to avoid:

- read-back becoming a ritual;
- hear-back failure;
- forms nobody reads (74% skip);
- automation bias toward the agent's recommendation.

## What Changes

New `###` tables in each `decisions.md` decision section, checked by
`spk intent check`:

- **Consequence-based tiers (`### Consequences`).** Rows list the
  interpretation's consequences with `severity` (`routine`, `standard`,
  `one_way` or `uncertain`) and `reversible`. The derived tier is the worst
  consequence: `uncertain` and `one_way` give T2. A declared tier below the
  derived tier is a finding. The tier comes from the *consequences of the
  interpretation*, never from the wording of the phrase.
- **Tier history (`### Tier history`).** An agent may never lower a tier. A
  human may, with a pointer to the message where they did.
- **Blind, discriminating backbrief (`### Backbrief`).** Required at T1 and
  T2.
  - The reader receives only the phrase, the frame and the options, *never*
    the agent's interpretation.
  - It answers held-out questions: which option was chosen, which were
    rejected, what would violate the intent, the purpose, and the exact
    identifiers.
  - The answers are scored mechanically against the record. The semantic
    equivalence verdict is recorded by an external judge (TypeSafe or a
    human), never computed by specodelic.
  - The reader's assumed competence is stated.
  - At T2, a reader from the same model family as the interpreter is a
    finding.
- **Acceptance lifecycle (`### Acceptance`).**
  - **T0:** may go `provisional` only with an announced window and a stated
    way to reverse it.
  - **T1:** may go `provisional` only after an `equivalent` backbrief.
  - **T2:** is never deemed accepted. `ratified` requires a human assent
    pointer after the backbrief, plus a delta read-back message that quotes
    every `assumed` row verbatim.
  - `verified` requires a verification reference, because ratified ≠
    verified.
- **Challenges (`### Challenges`).** A human challenge always prevails: no
  evidence is needed and the status moves to `challenged` or `superseded`.
  An agent challenge without evidence is void.

## Capabilities

### New Capabilities
- `intent-acceptance`: consequence-based tiering, the blind backbrief record
  and its mechanical scoring, the acceptance lifecycle with its default
  acceptance and exclusions, and challenge handling, all over the
  `decisions.md` record.

### Modified Capabilities
- None. `intent-record` (from `add-intent-decision-record`) already admits
  further `###` tables declared by an intent capability. This change declares
  them. The dual-format protocol and the lint rules are untouched.

## Impact

- **Depends on** `add-intent-decision-record`: its parser, transcript
  resolvers, normalization and exit contract. It must be applied after that
  change and archived after it.
- **Code:** a new `src/intent/acceptance.rs` with checks over the new tables,
  wired into the same `spk intent check` run and the same envelope; extends
  `spk explain intent`.
- **Out of scope:**
  - *running* a backbrief or a judge (a wai pipeline or skill calls the
    reader model and TypeSafe; specodelic only checks the recorded result);
  - notifying humans or holding acceptance windows open (the orchestrator's
    job; the record carries the window and the check compares it with the
    run time);
  - making `decisions.md` mandatory for every change (a policy decision for
    a later pipeline-wiring change).
- **Scope A:** consistent. This is a gate over recorded evidence with honest
  labels. It adds no runner and claims no independence for agent-authored
  evidence: family independence is *recorded*, never proven.
