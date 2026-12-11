---
id: intent.acceptance.layer
kind: intent
statement: "WHEN a decision record is checked, THE intent check SHALL derive its tier from the recorded consequences, require a blind scored backbrief at T1 and T2, admit default acceptance only for T0 within an announced reversible window, never deem a T2 decision accepted, and let a human challenge prevail without evidence."
---

# intent-acceptance — dual-format layer (sidecar)

## Purpose
Turn a verified decision record into an actionable one: the tier follows from
the interpretation's consequences, the cold read is a blind, scored
backbrief, default acceptance is bounded and reversible, and a T2 decision
needs an explicit human read-back. Specodelic only checks recorded results;
it never runs a reader or judges meaning.

## Constraints

| id                            | kind      | expr                                                                                                                                                                                              | traces_to                 |
|-------------------------------|-----------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------|
| tier_from_consequences        | invariant | `derived tier = worst consequence row (routine ∧ reversible → T0; standard → T1; one_way ∨ uncertain ∨ ¬reversible → T2); declared tier < derived tier is a finding; T1 or T2 without a consequences table is a finding` | [[intent.acceptance.layer]] |
| tier_monotone_agents          | invariant | `a tier-history row that lowers the tier is by a human whose pointer resolves to a user message (or is labeled unverifiable), never by an agent`                                                     | [[intent.acceptance.layer]] |
| backbrief_present             | invariant | `tier ∈ {T1, T2} ⇒ a backbrief table exists carrying exactly the declared fields`                                                                                                                  | [[intent.acceptance.layer]] |
| backbrief_blind               | invariant | `backbrief inputs == said+frame+options — the reader never received the interpretation table`                                                                                                      | [[intent.acceptance.layer]] |
| backbrief_discriminating      | invariant | `answer_chosen == the chosen option id, answer_rejected == the set of unchosen ids, every identifier is verbatim in said or the chosen option text, answer_violation is non-empty; stated decisions answer none for chosen and rejected` | [[intent.acceptance.layer]] |
| reader_independence           | invariant | `reader_competence is non-empty; reader_family == interpreter_family is a finding at T2 and an advisory at T1; family difference is reported as recorded, never as proven independence`             | [[intent.acceptance.layer]] |
| verdict_recorded_not_computed | invariant | `judge_verdict ∈ {equivalent, divergent, unjudged} is read from the record and never computed — specodelic makes no semantic-equivalence judgment`                                                  | [[intent.acceptance.layer]] |
| divergent_blocks              | invariant | `judge_verdict == divergent ⇒ status ∉ {provisional, ratified, verified}`                                                                                                                          | [[intent.acceptance.layer]] |
| t0_window                     | invariant | `tier T0 ∧ status provisional ⇒ window_opened_at is a timestamp ∧ window_hours > 0 ∧ the window elapsed at check time ∧ reversible_how is non-empty`                                               | [[intent.acceptance.layer]] |
| t1_equivalent                 | invariant | `tier T1 ∧ status provisional ⇒ the backbrief has no findings ∧ judge_verdict == equivalent`                                                                                                        | [[intent.acceptance.layer]] |
| t2_never_deemed               | invariant | `tier T2 ⇒ status ≠ provisional, and status == ratified requires human_assent ≠ none`                                                                                                              | [[intent.acceptance.layer]] |
| t2_readback_complete          | invariant | `tier T2 ∧ ratified ⇒ the delta_shown agent message quotes every assumed row text verbatim, and the human_assent user message follows both delta_shown and reviewed_at`                             | [[intent.acceptance.layer]] |
| verified_needs_evidence       | invariant | `status == verified ⇒ verification names a test id, rule id or run id, and the decision was provisional or ratified before; human approval alone never verifies`                                    | [[intent.acceptance.layer]] |
| human_challenge_prevails      | invariant | `a challenge by a human is upheld without evidence, and an upheld challenge leaves status ∈ {challenged, superseded}`                                                                               | [[intent.acceptance.layer]] |
| agent_challenge_needs_evidence| invariant | `a challenge by an agent with evidence == none has outcome void`                                                                                                                                   | [[intent.acceptance.layer]] |
| acceptance_finding_effect     | effect    | `intent.finding(rule, decision, detail) — an acceptance rule failed for the named decision; reported through the intent-record exit contract (exit 1)`                                              | [[intent.acceptance.layer]] |

## Model

### States
- `captured`
- `interpreted`
- `cold_read`
- `provisional`
- `awaiting_human`
- `ratified`
- `verified`
- `challenged`
- `superseded`

### Transitions

| id                 | from           | to             | guard                                                                                                                                                                                                                        |
|--------------------|----------------|----------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| interpret          | captured       | interpreted    | [[intent.acceptance.layer.tier_from_consequences]] ∧ [[intent.acceptance.layer.tier_monotone_agents]]                                                                                                                        |
| backbrief          | interpreted    | cold_read      | [[intent.acceptance.layer.backbrief_present]] ∧ [[intent.acceptance.layer.backbrief_blind]] ∧ [[intent.acceptance.layer.backbrief_discriminating]] ∧ [[intent.acceptance.layer.reader_independence]] ∧ [[intent.acceptance.layer.verdict_recorded_not_computed]] |
| deem_t0            | interpreted    | provisional    | [[intent.acceptance.layer.t0_window]]                                                                                                                                                                                        |
| accept_t1          | cold_read      | provisional    | [[intent.acceptance.layer.t1_equivalent]] ∧ [[intent.acceptance.layer.divergent_blocks]]                                                                                                                                     |
| escalate_t2        | cold_read      | awaiting_human | [[intent.acceptance.layer.t2_never_deemed]]                                                                                                                                                                                  |
| ratify             | awaiting_human | ratified       | [[intent.acceptance.layer.t2_readback_complete]] ∧ [[intent.acceptance.layer.divergent_blocks]]                                                                                                                              |
| verify_provisional | provisional    | verified       | [[intent.acceptance.layer.verified_needs_evidence]]                                                                                                                                                                          |
| verify_ratified    | ratified       | verified       | [[intent.acceptance.layer.verified_needs_evidence]]                                                                                                                                                                          |
| human_challenge    | provisional    | challenged     | [[intent.acceptance.layer.human_challenge_prevails]]                                                                                                                                                                         |
| human_challenge_r  | ratified       | challenged     | [[intent.acceptance.layer.human_challenge_prevails]]                                                                                                                                                                         |
| human_challenge_v  | verified       | challenged     | [[intent.acceptance.layer.human_challenge_prevails]]                                                                                                                                                                         |
| agent_challenge    | provisional    | challenged     | [[intent.acceptance.layer.agent_challenge_needs_evidence]]                                                                                                                                                                   |
| supersede          | challenged     | superseded     | `a newer decision section names this decision in its superseded_by chain`                                                                                                                                                    |

## Properties

| id                    | kind | derives_from                                          | generator                           | predicate                                                                                                   |
|-----------------------|------|-------------------------------------------------------|-------------------------------------|-------------------------------------------------------------------------------------------------------------|
| p_tier_derivation     | unit | [[intent.acceptance.layer.tier_from_consequences]]    | `arbitrary_consequence_rows()`      | `finding ⟺ declared tier < worst-row tier; uncertain worst row ⇒ derived T2`                                 |
| p_tier_monotone       | unit | [[intent.acceptance.layer.tier_monotone_agents]]      | `arbitrary_tier_history()`          | `lowering row by agent ⇒ intent.tier_lowered_by_agent; lowering row by resolving human pointer ⇒ no finding`  |
| p_backbrief_present   | unit | [[intent.acceptance.layer.backbrief_present]]         | `t1_decision_without_backbrief()`   | `intent.backbrief_missing names the decision and every missing field`                                        |
| p_blind               | unit | [[intent.acceptance.layer.backbrief_blind]]           | `backbrief_with_interpretation_input()` | `inputs ≠ said+frame+options ⇒ intent.backbrief_not_blind`                                              |
| p_discriminating      | unit | [[intent.acceptance.layer.backbrief_discriminating]]  | `arbitrary_backbrief_answers()`     | `wrong chosen, wrong rejected set, paraphrased identifier or empty violation ⇒ intent.backbrief_divergent`     |
| p_independence        | unit | [[intent.acceptance.layer.reader_independence]]       | `same_family_backbrief_per_tier()`  | `T2 same family ⇒ finding; T1 same family ⇒ advisory only; output never says proven independent`             |
| p_verdict_read        | unit | [[intent.acceptance.layer.verdict_recorded_not_computed]] | `backbrief_with_each_verdict()`  | `reported verdict equals the recorded cell; out-of-set verdict ⇒ intent.record_shape`                        |
| p_divergent_blocks    | unit | [[intent.acceptance.layer.divergent_blocks]]          | `divergent_decision_each_status()`  | `divergent ∧ status ∈ {provisional, ratified, verified} ⇒ intent.accepted_while_divergent`                   |
| p_t0_window           | unit | [[intent.acceptance.layer.t0_window]]                 | `t0_provisional_window_variants()`  | `missing window, unelapsed window or empty reversible_how ⇒ intent.default_acceptance_invalid`               |
| p_t1_equivalent       | unit | [[intent.acceptance.layer.t1_equivalent]]             | `t1_provisional_unjudged()`         | `provisional ∧ verdict ≠ equivalent ⇒ intent.default_acceptance_invalid`                                     |
| p_t2_never_deemed     | unit | [[intent.acceptance.layer.t2_never_deemed]]           | `t2_provisional_or_silent()`        | `provisional, or ratified with human_assent none ⇒ intent.t2_not_ratified`                                   |
| p_t2_readback         | unit | [[intent.acceptance.layer.t2_readback_complete]]      | `t2_readback_missing_assumption()`  | `assumed row text ∉ delta message ⇒ intent.readback_incomplete; assent before read-back ⇒ intent.t2_not_ratified` |
| p_verified_evidence   | unit | [[intent.acceptance.layer.verified_needs_evidence]]   | `verified_without_reference()`      | `verified ∧ verification none ⇒ intent.verified_without_evidence`                                            |
| p_human_prevails      | unit | [[intent.acceptance.layer.human_challenge_prevails]]  | `human_challenge_each_outcome()`    | `human challenge ∧ outcome ≠ upheld ⇒ finding; upheld ∧ status accepted ⇒ intent.challenge_ignored`          |
| p_agent_evidence      | unit | [[intent.acceptance.layer.agent_challenge_needs_evidence]] | `agent_challenge_without_evidence()` | `agent ∧ evidence none ∧ outcome ≠ void ⇒ intent.challenge_unevidenced`                               |
| p_acceptance_exit     | unit | [[intent.acceptance.layer.acceptance_finding_effect]] | `record_with_one_acceptance_finding()` | `exit 1 ∧ envelope lists the finding with its intent.* rule id`                                          |

## Requirements
### Requirement: Layer sidecar contract

This sidecar is the dual-format layer for the `intent-acceptance` capability
and SHALL be deployed verbatim by the archive companion; the plain deltas in
`spec.md` beside it are its openspec face.

#### Scenario: Archive deploys the layer

- **WHEN** `just archive-change id=add-intent-cold-read-gate` runs after the
  change is implemented
- **THEN** the capability deploys with this layer attached fail-closed
