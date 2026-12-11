# Proposal: add-intent-decision-record

## Why

Specs in this ecosystem are written by agents from very short human phrases,
and the human's words are never kept. A trace study over 5,179 `spk` calls in
853 pi/omp/codex sessions (2026-12-11) found:

- **Nobody records the intent.** Across 884 openspec proposals in 80 repos,
  none quotes what the human actually said. Human spec prompts have a median
  of 12.5 words. The agent-written briefs built from them have a median of
  161 words, and nothing links the two.
- **The phrase is meaningless without its context.** 87% of 105 spec-intent
  prompts can't be understood alone. 38% answer a question or menu the agent
  had just posed ("ticket and spec 2" means option 2 of a 329-word message).
  The human mostly *chooses* from options the agent *drafted*. A record that
  keeps only the phrase hides that the agent set the agenda. A record that
  treats "ok" as approving the whole message lets the agent pack extra
  requirements into its recommended option.

This change gives specodelic a **decision record** that holds each intent
together with its context, plus mechanical checks so the record can't be
quietly embellished. Evidence: `.wai/projects/specodelic/research/2026-12-11-title-spk-usage-across-pi-omp-codex-traces-gr.md`
(Findings F3–F4, Addenda A, D, E). This change's own intent is recorded in
`decisions.md` beside this file, which is the format's first use.

## What Changes

- **New sidecar file, `decisions.md`, in a change's root.** It holds one
  `## Decision: <id>` section per human decision, using fixed-schema tables
  only:
  - an **event** table: the verbatim phrase; a pointer to the transcript
    message plus its sha256; a pointer to the *frame* (the agent message being
    answered) plus its sha256; what the human's assent meant (`selected`,
    `understood` or `ratified`); the tier and the reason for it; and the
    originator, interpreter and verifier roles;
  - an **options** table: the full option set the frame offered, quoted
    verbatim, with the chosen option marked and any human edits recorded;
  - an **interpretation** table: purpose, end state, constraints and
    assumptions. Each row carries a quote, the source of that quote, and an
    authority grade (`stated`, `ratified`, `standing` or `assumed`).
- **New command `spk intent check <change-dir>`.** It runs mechanical checks
  only:
  - the record has a closed shape;
  - the hash of the phrase matches;
  - pointers resolve and options are verbatim from the frame (checked against
    local transcripts when they are readable; otherwise labeled
    `unverifiable`, never a silent pass);
  - every quote appears verbatim in its declared source;
  - a row may not claim a higher grade than its quote supports (a `ratified`
    row needs a quote from the chosen option *and* evidence that the human
    engaged with it);
  - the required purpose and end-state rows are present;
  - unresolved references ("this", "option 2", "as above") left in the
    interpretation are reported as an advisory.
- **New command `spk intent capture --source <harness>:<session>:<message>`.**
  It writes the skeleton of a decision section (the verbatim phrase, its hash,
  the frame pointer and its hash) straight from the transcript, so the agent
  never retypes the human's words.
- Specodelic only reads transcripts. It never edits them and never calls a
  model.

## Capabilities

### New Capabilities
- `intent-record`: the decision-record sidecar format, its transcript capture,
  and the mechanical integrity checks over it (shape, hashes, pointers,
  verbatim quotes, grade derivation, required rows).

### Modified Capabilities
- None. The dual-format protocol and the lint rules stay unchanged:
  `decisions.md` has no frontmatter, so `spk lint` ignores it, and the new
  checks live in the separate `spk intent` verb.

## Impact

- **Dual-format protocol: not touched.** No format Revision. Per-row
  provenance cells are explicitly out of scope (decision 1a of the
  2026-12-11 session: start with the sidecar and earn the format change).
- **Lint rules: not touched.** The `spk intent check` findings are a new
  family, `intent.*`, encoded by the `intent-record` layer rows.
- **Code:** a new `src/intent.rs` (record parser, checks, capture) and
  `src/intent/transcripts.rs` (read-only resolvers for pi, omp and codex
  session stores); a new `intent` subcommand in `src/commands/`; an explain
  topic `intent`.
- **Out of scope:**
  - the cold-read gate (blind backbrief), the tier and acceptance rules, and
    the presumption lifecycle. Those belong to the follow-up change
    `add-intent-cold-read-gate`, which depends on this one;
  - the wai pipeline or skill that runs the intent-to-spec loop;
  - judging semantic equivalence (TypeSafe or a human);
  - any claim that the interpretation is *correct*. The checks prove integrity
    and provenance, not meaning.
- **Scope A (2026-11-18 decision):** consistent. This makes interpretation
  drift visible and graded. It adds no runner, no registry and no claim of
  independence.
