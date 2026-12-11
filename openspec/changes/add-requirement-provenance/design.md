# Design: add-requirement-provenance

## Context

The goal (the Intent section of `proposal.md`) is autonomy with less human
involvement. Two withdrawn drafts tried to get there by recording
conversations: transcript pointers, phrase hashes, option menus and a blind
backbrief of the human's message. A review found they duplicated sources the
repo already has, coupled a spec tool to harness session formats, and lost
their link to the spec at archive. Going back to the original discussion
showed that "context" and "cold read with references" were about the
*recorded intent and the spec* standing on their own, not about archiving the
chat.

What already exists and is reused:
- `single_root_reachable`: every row reaches its file's intent row;
- `total_refs` / `ref_kind_compatible`: references resolve;
- `guard_negation_total`, `terminal_states_emit`, `every_state_used`: gap
  finding no agent can argue with.

The one missing piece is the *authority* of each row.

## Goals / Non-Goals

**Goals**
- One place for the human's intent per change, readable cold.
- A grade per added row (stated / derived / assumed) that is checked, never
  just asserted.
- A review list for the human that contains only assumptions.

**Non-Goals**
- Recording conversations or transcripts.
- A format Revision or a new spec file kind.
- The semantic cold read and presenting the list to the human (a wai gate).

## Decisions

### D1 — the Intent lives in `proposal.md`
Every openspec change already has a `proposal.md`, and the owner's first
choice was a sidecar there with no format change. The grade matters only
while a change is in flight: once archived, its rows are accepted corpus and
later changes cite them as `derived`. So nothing needs deploying, the
archive companion is untouched, and no new file joins the repo's rationale
stores. Specodelic reads only the `## Intent` paragraph and the
`### Provenance` table; the rest of the proposal stays free prose.

### D2 — assumed is the default, never written ([[requirement.provenance.layer.assumed_listed]])
Making agents write a row for every assumption is work that gets skipped or
gamed. Instead an unlisted row *is* assumed, and the command lists them. The
agent's incentive points the right way: to shrink the human's review list it
has to ground rows in the intent or the corpus, and both are checked.

### D3 — derived must point outside the change ([[requirement.provenance.layer.no_self_derivation]])
The central rule from the intent-compiler discussion: an agent gets no credit
for criteria it invented. A `derived` ref that names a row the same change
defines would be exactly that, so it is a finding. Refs must resolve in the
deployed corpus (`openspec/specs/`) or name an existing decision record.

### D4 — intent rows must be stated ([[requirement.provenance.layer.intent_rows_stated]])
Each layer's intent row is the root every other row reaches
(`single_root_reachable`). If the root itself is an assumption, the whole
capability is. So the one mandatory provenance row per layer is its intent,
quoted from the human's Intent paragraph.

### D5 — the cold read is split ([[requirement.provenance.layer.cold_read_advisory]])
The mechanical half runs here: references must resolve (existing lint) and
the Intent paragraph and intent statements must not lean on context that
isn't there ("this", "as above", "option 2"). That check is a closed-list
advisory, because words like "this" have legitimate uses. The semantic half
(can a reader with no history restate the intent?) needs a model or a human
and belongs to the wai gate.

### D6 — read-only and model-free ([[requirement.provenance.layer.read_only_model_free]])
Scope A: specodelic makes drift visible and graded. It reads the change
directory, the corpus and `openspec/decisions/`, and nothing else.

## Risks / Trade-offs

- **The Intent paragraph is written by an agent, too.** It is the human's
  intent only once the human accepts the change. Mitigation: it is one short
  paragraph, the first thing in the proposal, and the human's acceptance of
  the change covers it. This is the one place human review is required.
- **`stated` quotes can be stretched.** A short quote can ground a broad row.
  The assumed list doesn't catch that; review of the stated rows does. Rows
  stay few because the Intent is one paragraph.
- **Opt-in.** A change without an `## Intent` section has no findings.
  Requiring it is a wai policy decision.

## Migration

None. Additive and opt-in.
