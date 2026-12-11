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

* Addendum B — professional protocols (UNVERIFIED — from model knowledge; verification dispatched)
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
