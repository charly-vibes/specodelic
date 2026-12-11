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

The owner's intent (decision d1 in `decisions.md`) is to keep the human's
intention as the root of requirements so that requirements can later be
defined more autonomously. For specodelic that means one thing it alone can
check: **every spec row a change adds traces back to an interpreted human
decision, and rows resting only on agent assumptions are visible.**

This change gives specodelic a **decision record** that holds each intent with
its context, mechanical checks that the record isn't quietly embellished, and
**grounding links** from the record into the spec corpus. Evidence:
`.wai/projects/specodelic/research/2026-12-11-title-spk-usage-across-pi-omp-codex-traces-gr.md`
(Findings F3–F4, Addenda A, D, E). This change's own intent is recorded in
`decisions.md` beside this file, which is the format's first use.

## What Changes

- **New sidecar file, `decisions.md`, in a change's root.** It holds one
  `## Decision: <id>` section per human decision, using fixed-schema tables
  only:
  - an **event** table: the verbatim phrase and its sha256; opaque pointers to
    the transcript message and to the *frame* (the agent message being
    answered), plus the frame's sha256; what the human's assent meant
    (`selected`, `understood` or `ratified`); and the originator, interpreter
    and verifier roles;
  - an **options** table: the option set the frame offered, quoted verbatim,
    with the chosen option marked and any human edits recorded;
  - an **interpretation** table: purpose, end state, constraints and
    assumptions. Each row carries a quote, its source, an authority grade
    (`stated`, `ratified`, `standing` or `assumed`) and a `grounds` cell
    linking the spec rows it justifies.
- **New command `spk intent check <change-dir>`.** It runs mechanical checks
  over the file and the spec corpus only:
  - closed shape and vocabularies; pointer and hash syntax;
  - the phrase hash matches (detects post-capture edits);
  - every quote appears verbatim in its declared source;
  - a row may not claim a higher grade than its quote supports (a `ratified`
    row needs a quote from the chosen option *and* evidence that the human
    engaged with it);
  - the required purpose and end-state rows are present;
  - every `grounds` link resolves to a corpus or change layer row;
  - every layer the change adds has its intent row grounded by a purpose or
    end-state row;
  - advisories for spec rows grounded only by `assumed` rows, and for
    unresolved references ("this", "option 2", "as above").
- **Transcript fidelity is labeled `not_checked`.** Specodelic never reads a
  session store and never calls a model. Capturing a decision from a
  transcript and verifying the hashes, frame order and option text against it
  belong to session tooling (tracked as a follow-up outside this repo).

## Capabilities

### New Capabilities
- `intent-record`: the decision-record sidecar format, its mechanical
  integrity checks (shape, phrase hash, verbatim quotes, grade derivation,
  required rows) and its grounding links into the spec corpus.

### Modified Capabilities
- None. The dual-format protocol and the lint rules stay unchanged:
  `decisions.md` has no frontmatter, so `spk lint` ignores it, and the new
  checks live in the separate `spk intent` verb.

## Impact

- **Dual-format protocol: not touched.** No format Revision: grounding lives
  in the sidecar (decision → spec row), not in a new spec-row column
  (decision d2, constraint c1).
- **Lint rules: not touched.** The `spk intent check` findings are a new
  family, `intent.*`, encoded by the `intent-record` layer rows.
- **Code:** a new `src/intent.rs` (record parser, checks, corpus-link
  resolution reusing the lint reference resolver); a new `intent` subcommand
  in `src/commands/`; an explain topic `intent`.
- **Out of scope, moved out of specodelic (decision d6):**
  - transcript capture and transcript verification (session tooling, e.g.
    terapia or a harness extension);
  - the cold-read gate (blind backbrief and judge), consequence tiers, the
    acceptance lifecycle, acceptance windows and challenges (a wai pipeline
    gate). The former follow-up change `add-intent-cold-read-gate` is
    withdrawn;
  - judging semantic equivalence (TypeSafe or a human);
  - checking that the Options table lists *every* option the frame offered.
    That is interpretive and is left to transcript verification and review;
  - any claim that the interpretation is *correct*. The checks prove
    integrity and traceability, not meaning.
- **Scope A (2026-11-18 decision):** consistent. This makes interpretation
  drift visible and graded. It adds no runner, no registry and no claim of
  independence.
