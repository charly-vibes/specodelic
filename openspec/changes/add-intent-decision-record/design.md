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

A Rule-of-5 review (2026-12-11, decision d6) found that the first draft put
harness integration (transcript resolvers, capture) and workflow state (the
cold-read gate's tiers, windows and acceptance lifecycle) into specodelic,
while deferring the one part only specodelic can check: the link between a
decision and the spec rows it justifies. This design keeps in specodelic only
what is checkable from the repository alone.

## Goals / Non-Goals

**Goals**
- A record format that holds a decision *with its context* (frame pointer and
  hash, full option set), using fixed-schema tables only.
- Mechanical integrity checks an agent can't argue past, that run identically
  on any machine and in CI.
- Traceability from spec rows to human decisions: a change's new intents are
  rooted in a decision, and rows resting only on agent assumptions are
  surfaced for review.

**Non-Goals**
- Reading transcripts. Capture and transcript verification belong to session
  tooling (a follow-up ticket outside this repo).
- The cold-read gate, tiers, acceptance and challenges. These are workflow
  state and belong to a wai pipeline gate (a follow-up ticket). The former
  change `add-intent-cold-read-gate` is withdrawn.
- Judging whether an interpretation is *correct* or semantically equivalent.
- Any format Revision. Per-row provenance cells stay out of scope (decision
  d2, constraint c1).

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

### D2 — normalized phrase hashing, honestly scoped ([[intent.record.layer.hash_integrity]])
`said_sha256` hashes the whitespace-normalized text: every run collapsed to
one space, then trimmed, so a multi-line phrase fits a table cell (the d4
decision in this change's own record is the multi-line case). The agent
writes both the cell and the hash, so offline the check only detects edits
made after capture. It is not tamper evidence; that needs the transcript.

### D3 — pointers are opaque here ([[intent.record.layer.fidelity_not_claimed]])
CI and other machines have no session stores, so a transcript-dependent check
in specodelic would mostly report `unverifiable`, and resolvers would couple a
spec linter to three harnesses' session formats. Specodelic therefore checks
only the pointer and hash *syntax* and labels every decision's transcript
fidelity `not_checked`, never verified (the trust ledger's
`unverified_claims` discipline). The `frame_sha256` stays in the record as the
anchor an external verifier needs: it can resolve `source` and `frame`,
recompute both hashes, check the frame precedes the source, and check every
option text is verbatim in the frame.

### D4 — grade derivation and the engagement rule ([[intent.record.layer.grade_not_inflated]])
Grades are derived, never asserted. `ratified` needs a quote from the chosen
option *plus* evidence that the human engaged with it: their edits appear
verbatim in `said`, or an explicit `assent: ratified`. This is the 93/13/EEC
burden shift: an agent-drafted option is presumed not negotiated. An
uncontested recommendation is a pre-ticked box (GDPR Recital 32) and derives
`assumed`. `standing` covers repo decision notes, the third layer of the
context order. Under-claiming is never penalized.

### D5 — grounding goes decision → spec row ([[intent.record.layer.grounds_resolve]], [[intent.record.layer.intent_rooted]])
Each interpretation row names the spec rows it justifies in a `grounds` cell
of `[[id]]` links. The links live in the sidecar, so no spec-row column and
no format Revision are needed (d2.c1). Resolution reuses the lint reference
resolver over the deployed corpus plus the change's own layer files. The
mandatory part is narrow: each layer the change adds must have its intent row
grounded by a `purpose` or `end_state` row, which is the checkable form of
"the human's intention is the root of requirements" (d1.p1). Grounding
individual constraints is encouraged, not required, so the record stays cheap
for routine changes ("most will be ok until proven wrong", d4.c2).

### D6 — the assumption surface replaces the read-back gate ([[intent.record.layer.assumption_surface]])
The withdrawn cold-read gate required a human read-back of every `assumed`
row at its highest tier. The spk-native form is an advisory: any spec row
whose every grounding row derives `assumed` rests on the agent's assumptions
alone, and is listed by name. A reviewer or a wai gate can act on that list;
specodelic only reports it, and the exit code is unaffected.

### D7 — unresolved references are advisory ([[intent.record.layer.reference_advisory]])
Words like "this" and "that" have legitimate non-referential uses ("ensure
that X"). A hard gate would be noisy, and noisy gates get gamed or ignored
(the checklist-fatigue failure mode). The list is closed and small, and the
check only warns.

### D8 — no model calls, no store reads, no writes ([[intent.record.layer.read_only_model_free]])
Specodelic stays a spec tool under scope A. Anything that needs judgment or a
transcript is recorded by other tools and, where it lands in the record, only
*checked* here.

## Risks / Trade-offs

- **The `edits` cell is weak evidence of engagement.** Decision d5's edit
  "proposals" (plural) qualifies under the rule but barely shows engagement.
  Mitigation: the assumption surface, external transcript verification, and
  human review.
- **Option-set completeness is unchecked.** A frame can carry asks the
  Options table omits (d5's frame also asked "Should I push them?", added to
  the record only on review). Deciding what counts as an option in prose is
  interpretive, so specodelic doesn't try; transcript verification and review
  own it.
- **Grounding can be gamed by citing the intent row from any purpose row.**
  The rooting check proves a link exists, not that it is apt; the assumption
  surface and review cover the rest.
- **Escaped pipes in cells.** Open issues #21 and #22 report that `\|`
  splits cells. Phrases containing `|` are rare; the parser must refuse such
  a record with a labeled error until #21 is fixed rather than truncate it.
- **Adoption.** The record is opt-in per change (no `decisions.md`, no
  findings). Making it mandatory is a policy question for wai pipeline wiring.

## Migration

None. The format is additive, opt-in, and changes no existing behavior.
