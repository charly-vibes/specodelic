# Design: add-intent-decision-record

## Context

The trace study (`.wai/projects/specodelic/research/2026-12-11-title-spk-usage-across-pi-omp-codex-traces-gr.md`)
found that human intent reaches agents as short phrases that are mostly
*selections* from agent-drafted menus, and that no artifact keeps them. The
verified protocol research (same note, Addenda D and E) pins the design
principles this change implements:

- **audit provenance:** AS 1215 / ISA 230;
- **transmission vs. restatement vs. authorisation as separate events:**
  chatgpt's correction to claim 3;
- **recording what an assent means:** 21 CFR 11.50;
- **the drafter bears the burden of showing negotiation:** Directive 93/13/EEC;
- **freezing the frame at decision time:** COMPare.

The central invariant: *a human's selection authorises only the option they
selected, never the interpretations or consequences the agent adds
afterwards.*

## Goals / Non-Goals

**Goals**
- A record format that holds a decision *with its context* (frame and full
  option set), using fixed-schema tables only.
- Mechanical integrity checks that an agent can't argue past.
- Capture straight from the transcript, so the human's words are never
  retyped.

**Non-Goals**
- Judging whether an interpretation is *correct* or semantically equivalent.
  That is the cold-read gate's job (`add-intent-cold-read-gate`), and the
  judging itself stays outside specodelic.
- Tier semantics, acceptance windows, rebuttal and the presumption lifecycle
  (also the follow-up change).
- Any format Revision. Per-row provenance cells stay out of scope (session
  decision d2 in `decisions.md`).
- Orchestrating the intent-to-spec loop (a wai pipeline or skill, not
  specodelic).

## Decisions

### D1 — `decisions.md` as a separate sidecar, not a `proposal.md` section
The human chose "a sidecar in `proposal.md`" (decisions.md, d2, option a).
This design puts the record in a separate `decisions.md` beside
`proposal.md`. The reason: specodelic parses fixed-schema tables only and
never inspects prose, and `proposal.md` is free prose governed by openspec's
own template. The record keeps its own file, has no frontmatter (so `spk lint`
ignores it), and needs no change to openspec validation. This is a deviation
from the literal choice. It is recorded honestly in `decisions.md` as row
d2.a1, graded `assumed`, and the reviewer should confirm or overturn it.

### D2 — normalized phrase hashing ([[intent.record.layer.hash_integrity]])
`said_sha256` hashes the whitespace-normalized text: every run collapsed to
one space, then trimmed. Raw-byte hashing would make every multi-line phrase
fail offline, because a table cell can't hold a newline. With normalization
the hash check runs without any transcript. Transcript verification applies
the same normalization to the resolved message. The d4 decision in this
change's own record is the multi-line case.

### D3 — transcripts are optional evidence, never assumed ([[intent.record.layer.pointer_honesty]])
CI and other machines have no session stores. Resolution therefore has three
outcomes:

- `transcript_verified`: hashes match, the frame precedes the source, and
  every option is verbatim in the frame;
- a finding: the store is readable but the pointer dangles or something
  mismatches;
- `unverifiable`: the store is absent. This mirrors the trust ledger's
  `unverified_claims` discipline.

`--require-transcripts` turns `unverifiable` into a finding for local
pre-archive runs.

Resolvers are read-only and harness-specific:
- pi and omp: JSONL with `message.role` plus a `toolCallId` pairing;
- codex: `response_item` / `event_msg` payloads.

These shapes were measured by the trace scanner in
`.wai/projects/specodelic/research/assets/2026-12-11-spk-trace-scan.py`.

### D4 — option text must come verbatim from the frame ([[intent.record.layer.pointer_honesty]])
This is the defence against **option framing** and **post-hoc option
rewriting** (chatgpt critique §3.6). Without it, the agent writes its options
into the record *after* the fact, worded to favour its reading. Requiring a
verbatim substring of the hashed frame freezes the agenda as the human
actually saw it.

### D5 — grade derivation and the engagement rule ([[intent.record.layer.grade_not_inflated]])
Grades are derived, never asserted. `ratified` needs a quote from the chosen
option *plus* evidence that the human engaged with it: their edits appear
verbatim in `said`, or an explicit `assent: ratified`. This is the 93/13/EEC
burden shift: an agent-drafted option is presumed not negotiated. An
uncontested recommendation is a pre-ticked box (GDPR Recital 32) and derives
`assumed`. `standing` covers repo decision notes, the third layer of the
context order. Under-claiming is never penalized.

### D6 — unresolved references are advisory ([[intent.record.layer.reference_advisory]])
Words like "this" and "that" have legitimate non-referential uses ("ensure
that X"). A hard gate would be noisy, and noisy gates get gamed or ignored
(the checklist-fatigue failure mode). The list is closed and small, and the
check only warns.

### D7 — no model calls, no store writes ([[intent.record.layer.read_only_model_free]])
Specodelic stays a spec tool under scope A. Anything that needs judgment (a
backbrief, equivalence) is recorded by other tools and only *checked* here.

## Risks / Trade-offs

- **The `edits` cell is weak evidence of engagement.** Decision d5's edit
  "proposals" (plural) qualifies under the rule but barely shows engagement.
  Mitigation: the cold-read gate's blind backbrief, and T2's mandatory human
  read-back, sit on top of this.
- **Transcript formats drift.** The resolvers are pinned by fixtures taken
  from real session shapes, and a format change surfaces as `unverifiable`,
  never as a false pass.
- **Escaped pipes in cells.** Open issues #21 and #22 report that `\|`
  splits cells. Phrases containing `|` are rare, but capture must refuse them
  with a labeled error until #21 is fixed. Silent truncation would break the
  hash check confusingly.
- **Adoption.** The record is opt-in per change (no `decisions.md`, no
  findings). Making it mandatory is a policy question for the follow-up
  change and for wai pipeline wiring.

## Migration

None. The format is additive, opt-in, and changes no existing behavior.
