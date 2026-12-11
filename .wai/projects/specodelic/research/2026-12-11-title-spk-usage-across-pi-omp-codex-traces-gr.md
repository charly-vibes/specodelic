#+TITLE: spk usage across pi/omp/codex traces — grounding for intent recording + autonomous requirements
#+DATE: 2026-12-11

* Method
- Corpus: every session JSONL under ~/.pi/agent/sessions, ~/.omp/agent/sessions, ~/.codex/sessions
  (scanner: /tmp/spkscan/scan.py — reproducible; terapia is per-session pi-only, hence a one-off scanner).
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

