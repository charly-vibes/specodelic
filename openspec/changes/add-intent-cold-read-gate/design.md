# Design: add-intent-cold-read-gate

## Context

The decision record (`add-intent-decision-record`) makes a decision
*tamper-evident*. This change makes it *actionable*: it decides when the
interpretation can be read without the transcript, and when the work may
proceed without asking the human. Every rule traces to a verified protocol
(research note Addenda D and E) and to a failure mode those professions
documented.

## Goals / Non-Goals

**Goals**
- A cold-read gate that can't become a ritual: blind, discriminating, scored.
- Rigor proportional to consequence, with the tier set by consequences and
  never lowered by an agent.
- Default acceptance ("most will be ok until proven wrong") with the
  exclusions professions learned the hard way.

**Non-Goals**
- Running the reader model or the judge. A wai pipeline or skill does that
  and records the result; specodelic only checks the record.
- Holding windows open or notifying the human (the orchestrator's job).
- Proving independence. Family difference is *recorded*. Under scope A,
  "independence claims for agent-authored evidence" stay lost.

## Decisions

### D1 — tier from consequences, worst row governs ([[intent.acceptance.layer.tier_from_consequences]])
DO-178C assigns software levels by system safety assessment, and the most
severe failure condition governs. Bezos warns that treating a Type 1 decision
as Type 2 is the worse mistake, so `uncertain` maps to T2. The tier comes from
the consequences of the *interpretation*, not from the human's wording.
chatgpt's §3.6 example: "use a shared storage layer" sounds routine but can
mean a common failure domain. Writing the consequence rows is the
interpreter's job. A T1 or T2 decision without them is a finding, so an agent
can't dodge the gate by declaring T0 and leaving the table out. A T0 decision
with no consequences table is accepted; that is the cheap path for genuinely
routine work.

### D2 — agents can never lower a tier ([[intent.acceptance.layer.tier_monotone_agents]])
If the agenda-setter assigns tiers, it wins twice. The tier history is
append-only by convention, and the check compares consecutive rows. Only a
`human:<pointer>` row may lower a tier, and its pointer is resolved with the
same honest `unverifiable` semantics as intent-record.

### D3 — the blind backbrief ([[intent.acceptance.layer.backbrief_blind]], [[intent.acceptance.layer.backbrief_discriminating]])
This combines I-PASS synthesis by receiver, the Army backbrief, and DOE
three-way communication (paraphrase the meaning, repeat identifiers exactly),
with chatgpt's defence against *confirmation anchoring*: the reader gets
`said + frame + options`, never the interpretation. The answers are
held-out questions with mechanically checkable truth:

- chosen option;
- rejected set;
- verbatim identifiers;
- a non-empty violation example.

A backbrief that merely paraphrases gets accepted without anyone comparing it
to anything. That is the hear-back failure (crews take silence after a
read-back as confirmation), and it is what claude's recommendation 1 rules
out.

### D4 — equivalence is recorded, never computed ([[intent.acceptance.layer.verdict_recorded_not_computed]])
Whether `answer_purpose` means the same as the interpretation's purpose is
semantic. A judge (TypeSafe, a human, or a different-family model) records
`equivalent`, `divergent` or `unjudged`. Specodelic reads the cell and
enforces its consequences ([[intent.acceptance.layer.divergent_blocks]]), and
never pretends to judge it, the same split as conform's `unknown` verdict.

### D5 — reader independence is graded, not proven ([[intent.acceptance.layer.reader_independence]])
Same-family readers aren't independent the way a second auditor is (claude
§Part 3). At T2 that is a finding; at T1 an advisory, so cheap work isn't
blocked. AS 1215 defines its cold reader as *competent*, so
`reader_competence` is required text. The gate states what the reader was
assumed to know, rather than pretending the reader knows nothing.

### D6 — bounded default acceptance ([[intent.acceptance.layer.t0_window]], [[intent.acceptance.layer.t1_equivalent]], [[intent.acceptance.layer.t2_never_deemed]])
- **T0, lazy consensus:** the EU 2006/123 art. 13 conditions (deadline
  announced in advance) plus real reversibility. Apache's lazy consensus
  relies on many watchers. A single busy human's silence is more likely
  inattention than assent, so the window and the reversal path are mandatory.
- **T1, rebuttable presumption (FRE 301):** acceptance after an equivalent
  backbrief. The presumption shifts only the burden of producing evidence;
  see D8.
- **T2, never deemed (GDPR Recital 32, silence is not consent):** an
  uncontested pre-recommendation is a pre-ticked box.

### D7 — T2 read-back quotes every assumption ([[intent.acceptance.layer.t2_readback_complete]])
BeurkG §17 reads back the *final text*, not a summary, and summary screens get
clicked through (74% skip privacy policies). The delta message has to contain
every `assumed` row's text verbatim. This is checkable against the
transcript, so the human sees exactly what the agent added beyond their words.
The ordering rule (assent after the read-back and the backbrief review) stops
an early "ok" from being stretched to cover later assumptions.

### D8 — asymmetric challenges ([[intent.acceptance.layer.human_challenge_prevails]], [[intent.acceptance.layer.agent_challenge_needs_evidence]])
FRE 301 binds the party against whom the presumption runs. Here, objections
from agents and reviewers need evidence (as in Apache, a −1 needs a technical
justification, and an FDA clinical hold must be explained in writing). The
human never needs evidence: "that's not what I meant" wins outright, because
the human is the originator of the intent the whole record exists to protect.

### D9 — ratified ≠ verified ([[intent.acceptance.layer.verified_needs_evidence]])
Human approval doesn't prove technical correctness, and passing tests don't
prove the human wanted the tested behavior (chatgpt §3.5). `verified` needs a
concrete check reference *on top of* acceptance.

## Risks / Trade-offs

- **More record-keeping per decision.** Mitigation: T0 skips the backbrief,
  and the orchestrator writes the tables, not the human. The human's surface
  stays the T2 read-back and challenges.
- **Window checks depend on the check-time clock.** The window rule compares
  `window_opened_at + window_hours` with the run time; CI and local runs can
  disagree near the boundary. That is accepted: the result only moves from
  invalid to valid as time passes, never the reverse.
- **Severity labels are the interpreter's own words.** An agent can
  understate a consequence's severity. This is mitigated by the backbrief's
  violation answer and by the human's power to challenge and raise the tier,
  but not eliminated. This is the residual agenda-setting risk, stated
  honestly.

## Migration

None. Additive and opt-in, applied after `add-intent-decision-record`.
