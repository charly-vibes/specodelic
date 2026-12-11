#+TITLE: spk usage across pi/omp/codex traces — grounding for intent recording + autonomous requirements
#+DATE: 2026-12-11

* Method
- Corpus: every session JSONL under ~/.pi/agent/sessions, ~/.omp/agent/sessions, ~/.codex/sessions
  (scanner: assets/2026-12-11-spk-trace-scan.py — reproducible; terapia is per-session pi-only, hence a one-off scanner).
- Counted only tool calls whose spk/specodelic token is the FIRST word of a simple shell command
  (excludes AGENTS managed-block text, commit messages, bd descriptions, backtick prose, <file> placeholders).
- 5179 invocations after filtering (pi 3746, omp 1213, codex 220); 853 sessions; 46 project roots;
  2663 user prompts extracted from those sessions.
- Failure detection is a lower bound: outputs truncated to last 600 chars; many calls piped to /dev/null.

* F1 — External adoption is the majority
- charly/specodelic = 1675 calls (32%); the other 68% across ~45 repos
  (bogart 659, espectacular 269, gently 251, bajan 204, wanna 196, alfa 186, finanzas 180, renzi 134, ...).
- Relevance: scope A's demand gate ("a real external consumer") — consumers exist; they are all owner repos.

* F2 — In practice specodelic is a linter; the semantic layer was abandoned
- Verb share: lint 3042, graph 527, explain 464, compile 338, model-check 112, conform 78, verify 36, check 31.
- Monthly: model-check 7 → 85 → 20 → 0; conform 0 → 76 → 0 → 0 (Sep→Dec). December ≈ lint only.
- Conform/check verdicts observed in outputs: unknown 5, underspecified 3, forbidden 1, permitted 0.
- Failure rates: check 35%, conform 28%, new 23%, compile 12%, model-check 12%, explain 11%, lint 3%.
- Open friction issues: #17 (conform single-file lint gate dangles corpus refs; prose → unknown; undocumented
  trace schema), #18 (conform explain topic — NOW SHIPPED in 0.15.0, issue stale), #15 rustfmt churn, #20, #21/#22.
- Design consequence: an autonomous loop that leans on model-check/conform as the "un-bargainable challenger"
  leans on machinery real users stopped using. Lint is the only check with demonstrated adoption.

* F3 — The human intent is never recorded; it is amplified 13× by agents, unrecorded
- Human spec-related prompts: median 12.5 words, p90 30 words.
- Orchestrator→subagent briefs (119 found: "Complete assignment thoroughly: # Target ...",
  "You are the implementor ...", "Fixed semantics the spec must pin ..."): median 161 words.
- Semantics are invented in that gap by an agent and land in specs with no pointer back.
- 884 openspec proposal.md files across 80 repos: zero record verbatim human words
  (all "verbatim" hits are domain usage). Only specodelic decision notes do ("Ratified by the owner ('ok')").
- bogart's openspec/changes/*/intents/*.md (42 files) are agent-authored specodelic layers with ~90-word
  EARS statements — "intent" in the ecosystem means agent formalization, not human statement.
- The raw intent DOES survive — in session transcripts. Recording can be a pointer (harness, session id,
  message id, content hash) harvested mechanically, not an agent transcription.

* F4 — Recurring human correction: phase boundary not held
- 46/2544 human prompts are corrections (~1.8%). The dominant class, across repos:
  - "wait, why are you implementing? are all the specs ready?" (bajan 2026-09-28)
  - "why are you implementing? just do the soecs" (specodelic 2026-10-05)
  - "no, first lets define the specifications and how it will be done" (heaven 2026-12-03)
  - "wait why are you creating tickets in openspec???" (espectacular 2026-09-30)
- Second class: verification anxiety — "wait so the code is done? ... is all the specs covered?" (wanna),
  "wait, did we complete the scenario work?", "why did that issue happen? were there no tests?" (bogart).
- Design consequence: spec-before-implementation must be a gate, not a prompt.

* F5 — What agents fight inside lint
- Rule ids appearing in outputs (count / #projects): observability 250/17 (advisory), single_root_reachable
  100/11, coverage 85/16, total_refs 76/19, id_matches_file 68/21, guard_negation_total 37/8,
  terminal_states_emit 31/5, law_cases 29/6.
- 417 lint outputs were issue-free but warnings-present — advisory channel is where most text goes.
- Lint calls per session: median 2, p90 9, max 37 (fix loops are short; a few long grinds).

* F6 — Agent-UX papercuts (confirmed live on 0.15.0)
- spk new <id> fails "could not write openspec/specs/<dir>/spec.md: No such file or directory" — 5 trace
  occurrences across sessions, reproduced 2026-12-11 (does not mkdir the per-spec dir).
- spk explain <rule_id> → "unknown topic" (agents asked for guard_negation_total, single-root-reachable,
  linter.id_matches_file); explain lint-rules is the #1 topic (169) — agents look rules up individually.
- 64 agent attempts to json-parse spk output failed (lint 20, explain 13, compile 7, conform 6) —
  mixed human/JSON output or multiple envelopes on the pipe.

* Implications for the intent → autonomous-requirements design (decision 1a: sidecar)
1. Intent record = pointer into the transcript (session id + message id + sha256 of the prompt text) plus
   the verbatim text, harvested by a tool — not typed by the agent. Verifiable against ~/.pi/.omp/.codex.
2. Record the orchestrator brief too: it is where 12 words become 161 — the place interpretation happens.
   Every assumed requirement should trace to a brief line, every brief line to the human prompt or be "assumed".
3. Spec-before-impl phase gate (F4) is the most-requested missing behavior in the traces.
4. Use lint (adopted) as the primary mechanical challenger; treat model-check/conform as optional until
   #17's frictions are fixed — or fix #17 as a precondition of the autonomous loop.
5. Fix the cheap papercuts first: spk new mkdir, explain <rule_id>, stale #18.


* Addendum A — the intent is missing its context (owner, 2026-12-11)
Owner: "a human frase does not make any sense without the context".
Measured over 105 human spec-intent prompts (script: assets/2026-12-11-spk-trace-context.py):
| signal                                         | share        |
|------------------------------------------------+--------------|
| context-dependent (any signal)                 | 92/105 (87%) |
| deictic/anaphoric ("ok", "this", "a", "2")     | 75/105 (71%) |
| directly answers an agent question/menu        | 40/105 (38%) |
| first turn of the session                      | 27/105       |
| references an artifact (@file, URL, zip)       | 9/105        |
| preceding agent message, words                 | median 329, p90 715 |
Exemplars: "ticket and spec 2" → option 2 of the agent's menu ("My recommendation is option 2 ...");
"yes construct the specs correctly" → a redirect of the agent's offer, the meaning is in the delta.

Structural reading — agenda control: the human mostly SELECTS from options the agent DRAFTED.
Recording only the phrase hides the agent's agenda power; recording "ok" as ratifying a 329-word frame
lets the agent stuff requirements into its recommended option (the dominant gaming surface).

Context layers: (1) conversational frame — the answered agent turn + the thread's originating ask;
(2) artifacts — referenced files/URLs, content-hashed; (3) world — repo@HEAD, live tickets/specs;
(4) standing — decision notes, AGENTS.md, roadmap no-gos.

* Addendum B — professional protocols (draft from model knowledge — RECONCILED in Addendum D)
Verification: catitas topic dr-intent-context-protocols (job 52b7a41f, chatgpt + claude, 2026-12-11).
Treat every citation below as unverified until that run lands and is reconciled here.
| field        | protocol                                               | contribution                                       |
|--------------+--------------------------------------------------------+----------------------------------------------------|
| audit        | PCAOB AS 1215 / ISA 230 "experienced auditor, no previous connection" | the cold-read gate, as an existing standard |
| medicine     | I-PASS "synthesis by receiver"; SBAR                   | receiver restatement; record slots                 |
| medicine     | Joint Commission NPSG read-back (verbal orders, critical results) | read-back as a gate                    |
| medicine     | consent tiers implied / verbal / written informed       | formality graded by risk                           |
| aviation     | ICAO read-back for safety-related items only           | read-back is SELECTIVE — mandatory-everywhere = noise |
| military     | commander's intent (purpose, key tasks, end state); backbrief | intent exists so subordinates act when the plan breaks |
| contract law | UCC 1-303: express terms > course of performance > course of dealing > usage of trade | context resolution order |
| contract law | contra proferentem                                      | ambiguity resolved against the drafter (the agent) |
| contract law | silence is not acceptance (Restatement 2d § 69)         | exclusion list for default acceptance              |
| evidence law | rebuttable presumption (FRE 301)                        | "ok until proven wrong" with burden shifting       |
| admin law    | EU 2006/123 art. 13(4) tacit authorisation + exceptions | deemed approval with a closed exclusion list       |
| avionics     | DO-178C DAL A–E                                         | rigor scales with failure severity                 |
| req. eng.    | ISO/IEC/IEEE 29148 source + rationale + traceability    | context as a required field                        |
| architecture | Nygard ADR: Context section                             | context as a required field                        |
| open source  | Apache lazy consensus; justified −1 veto                | presumption where objection costs evidence         |

* Addendum C — design consequences (draft, pending verification)
** Context resolution order (UCC 1-303 analogue) — higher controls, lower only fills gaps
1. the human's express words (utterance)  2. this conversation (frame)
3. this repo's prior decisions (decision notes, earlier intents)  4. conventions (AGENTS.md, format, domain)
** Drafter rule (contra proferentem) — answers "should ratified count as human authority?"
Ambiguity in a frame the agent drafted resolves against the agent: the row grades "assumed", not "ratified".
"Ratified" covers only the option the human explicitly selected, quoted.
** Tiers (consequence × reversibility)
| tier | scope                                          | context required                     | acceptance                    |
|------+------------------------------------------------+--------------------------------------+-------------------------------|
| T0   | routine, reversible, internal                  | pointer + frame hash                 | lazy consensus                |
| T1   | standard behavior change                       | cold-read record                     | rebuttable presumption        |
| T2   | one-way door: public interface, data loss, security, irreversible | cold-read + human-confirmed backbrief | never deemed; silence ≠ consent |
** Presumption lifecycle (owner: "most will be ok until proven wrong")
presumed → settled | presumed → rebutted → revised. "Settled" never upgrades the authority grade
(stated / ratified / assumed). Rebuttal requires evidence (lint finding, failing test, conform
counterexample, justified human veto, E2E failure) — an unevidenced objection is void.
Excluded from presumption: T2, and anything contradicting a decision note or roadmap no-go.
** Cold-read gate (AS 1215 analogue)
Mechanical: pointers resolve; hashes match; quotes verbatim in utterance or frame; slots present
(purpose, end state, bounds); no unresolved deixis left in the resolution ("this", "that", "option 2",
"as above" — lintable). Judgment: backbrief — a fresh agent (prefer a different model family; pinky's
independent-verifier pattern) given ONLY the record restates the intent; equivalence judged (TypeSafe).
** Sidecar shape (decision 1a: in openspec change proposal.md, no format revision)
said (verbatim + pointer + sha256) · answering (frame pointer + quoted span) · purpose · end state ·
bounds (constraints, no-gos, decision ids) · tier (+ reason)

* Addendum D — verification reconciled (catitas dr-intent-context-protocols, 2026-12-11)
Sources: data/raw/dr-intent-context-protocols/{chatgpt/transcript.md, claude/transcript.dom.md}
(lossy DOM harvests; claude conv 7c34d9d5; both cite primary sources with URLs — still provider-retrieved,
paywalled items marked unverified by the providers themselves).
** Verdicts (chatgpt / claude) — no claim refuted outright; most need qualification
| # | claim                       | chatgpt   | claude                          | correction that matters                                        |
|---+-----------------------------+-----------+---------------------------------+----------------------------------------------------------------|
| 1 | AS 1215 / ISA 230           | confirmed | confirmed, incomplete           | reader is a DEFINED competent professional; record who reviewed + when |
| 2 | I-PASS / SBAR               | confirmed | confirmed                       | I-PASS has receiver-side verification; SBAR does not           |
| 3 | Joint Commission read-back  | partial   | partial + out of date           | verbal-order read-back was never an NPSG; NPSGs → NPGs 2026-01-01; current location unverified |
| 4 | consent tiers               | partial   | partial                         | form, information and validity are separate axes; "informed" at every tier |
| 5 | ICAO read-back              | confirmed | confirmed                       | add controller HEAR-BACK duty                                  |
| 6 | commander's intent/backbrief| partial   | partial                         | restating = confirmation brief; backbrief = subordinate's OWN plan |
| 7 | UCC 1-303 hierarchy         | partial   | confirmed, "only fill gaps" wrong | lower layers also give meaning to express terms; conflict rule, not algorithm |
| 8 | contra proferentem          | partial   | confirmed w/ caveat (§206)      | last-resort tie-breaker, not a first-resort presumption        |
| 9 | silence ≠ acceptance (§69)  | confirmed | confirmed                       | three exceptions exist                                         |
|10 | rebuttable presumption FRE 301 | partial | partial                        | shifts burden of PRODUCTION only, never persuasion             |
|11 | EU 2006/123 art. 13(4)      | partial   | confirmed                       | deadline published in advance + applicant told silence = approval |
|12 | DO-178C DAL                 | partial   | correct, wrong term             | "software levels"; assigned by system safety assessment; worst failure governs |
|13 | ISO 29148                   | partial   | partial, key part unverified    | "traceable" not among §5.2.5 characteristics; per-requirement source/rationale unverified |
|14 | Nygard ADR                  | confirmed | confirmed (order)               | Title, Context, Decision, Status, Consequences; superseded, never edited |
|15 | Apache lazy consensus       | partial   | confirmed w/ caveat             | barred for code under review-then-commit; 72h is a recommendation |
** Added protocols (Part 2) with direct design contributions
- Notarial practice, BeurkG §§13, 17 (claude): drafter has a POSITIVE DUTY to elicit the true will,
  explain consequences, read the FINAL TEXT back (not a summary). Closest analogue to our agent.
- 21 CFR 11.50 (claude): every signature states its MEANING (review / approval / responsibility / authorship)
  → record what the human's "ok" meant.
- DOE three-way communication (claude): paraphrase the meaning, repeat identifiers EXACTLY.
- FRCP 36 (claude): deemed admission only for single, separately stated propositions; withdrawable.
- FDA IND 30-day rule (claude): proceed by default; an objection must be written, with reasons.
- GDPR Recital 32 (claude): silence / pre-ticked boxes are not consent → an agent-pre-recommended option
  merely not contested is a pre-ticked box; never counts at T2.
- Directive 93/13/EEC arts 3, 5 (claude): pre-drafted terms presumed NOT individually negotiated; the drafter
  bears the burden of proving negotiation; doubt resolves for the consumer → better drafter rule than §206.
- COMPare (claude): 87% of 67 trials needed outcome-switching corrections → freeze the frame at decision.
- Bezos Type 1/2 (claude): treating a one-way door as two-way is the worse error → uncertain tier rounds UP.
- Nuclear graded approach + 10 CFR 50.59; SPIRIT; FDA IRB independent review; teach-back; closed loop (chatgpt).
** Evidence on whether protocols work
I-PASS: errors −23% (24.5→18.8 /100 admissions), preventable adverse events −30%, n=10,740 — before/after,
bundle (not the mnemonic alone). SBAR: moderate evidence, best for phone. Teach-back: 19/20 moderate studies
positive. WHO checklist pilot positive; Ontario MANDATED rollout null → mandate without use fails.
Privacy policies: 74% skipped. Automation-bias review (74 studies): over-reliance on recommendations —
exactly our agent-proposes / human-picks shape.
** Documented failure modes → gate requirements
read-back ritual; hear-back failure (silence after read-back taken as confirmation); checklist box-ticking;
consent forms nobody reads; documentation hiding contradictory evidence; protocol fatigue.
** Agent gaming attacks (chatgpt 3.6) → defences
option framing → keep the FULL option set, audit omissions · scope laundering → explicit assumption status ·
context laundering (agent statements cited as human approval) → authorship separation · confirmation
anchoring → BLIND backbrief (reader never sees the agent's interpretation) · test gaming → independent
oracles · objection suppression → predefined objection rules · approval inflation → separate selection /
comprehension / ratification · abstraction-level choice ("shared storage" sounds routine) → tier computed
from CONSEQUENCES of the interpretation, not from the phrase.

* Addendum E — revised design (supersedes Addendum C where they differ)
Core reframe (chatgpt, adopted): intent is a DECISION EVENT — provenance, frame (full option set), selection,
interpretation, assumptions, authority, evidence. Requirements are a downstream projection of it.
Central invariant (chatgpt): a human's selection authorises only the selected alternative — never the
interpretations, assumptions or consequences the agent introduces afterwards.
1. Assent meaning (21 CFR 11.50): per event record selected | understood | ratified (never one approved bool);
   distinguish acknowledgement, restatement and execution authorisation as three events.
2. Context order, revised: for a selection reply the operative express term is the QUOTED OPTION TEXT plus the
   human's edits — not the phrase. Split interpretation precedence from constraint precedence; lower layers
   may give meaning to express terms (UCC 1-303(d)), not only fill gaps.
3. Drafter rule, revised (93/13/EEC replaces contra proferentem): agent-drafted options are presumed not
   negotiated → graded "assumed" until there is evidence the human engaged (edited, chose among real
   alternatives, restated). Burden on the agent. Uncontested pre-recommendation = pre-ticked box (GDPR).
4. Rebuttal asymmetry (FRE 301): the evidence requirement binds agents and reviewers, NEVER the human —
   "that's not what I meant" wins outright.
5. Tier assignment: from a consequence assessment of the INTERPRETATION (DO-178C, Bezos); worst consequence
   governs; agent may never lower a tier, the human may; uncertain → round up.
6. Default acceptance: T0 requires an announced window + real reversibility (2006/123 art. 13, Apache's many
   watchers vs one busy human); deemed acceptance only on single, separately stated propositions, withdrawable
   (FRCP 36); objection must be written with reasons when raised by an agent (IND).
7. Cold-read gate, revised: state the reader's assumed competence (AS 1215 note); record who reviewed + when;
   backbrief is BLIND (record only, never the agent's interpretation), DISCRIMINATING (held-out questions:
   which option was chosen, which rejected, what would violate the intent), SCORED against the frozen frame,
   paraphrase + exact identifiers (DOE); reader from a different model family (same family ≠ independent).
8. T2 confirmation: show the DELTA from the human's literal words, read back the final text (BeurkG §17) —
   a summary screen will be clicked through (74% skip).
9. Freeze the frame at the decision (COMPare) → later spec drift is checkable against it.
10. Roles: originator (human) / interpreter (agent) / verifier (independent); interpreter is never the sole
    verifier above T0. Ratified ≠ verified: human approval does not prove correctness; tests do not prove intent.
** Revised sidecar shape (still decision 1a, proposal.md, no format revision)
decision event: id · captured_at · said (verbatim + pointer + sha256) · frame (pointer + sha256 + FULL option
set, frozen) · selection (option id + human edits + assent meaning) · interpretation (purpose, end state,
binding constraints, assumptions — each quote-backed or graded assumed) · consequence assessment → tier ·
roles (originator, interpreter, verifier) · cold-read record (reader competence, blind backbrief answers,
score, reviewer, when) · status (captured → framed → interpreted → cold-read → provisional | awaiting-human →
ratified → verified | challenged → superseded).
