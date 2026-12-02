# Design: add-binding-status-and-h2

## Context

Revision 23 pinned the bindings table placement and row shape before
any corpus file carried one. The first rollout (wlkt.1/.2) hit both
pins: confirmation provenance had no cell to live in (ebdg), and the
h3-under-Requirements placement collides with openspec's requirement
parser, so the corpus's first table used h2 and the parser gained an
accommodation that the format doc never blessed (kbrg).

## Goals / Non-Goals

- Goal: the format records what the rollout already does — a status
  cell the card consumes, an h2 placement the corpus uses.
- Goal: a typo'd status cannot silently downgrade a card tier.
- Non-Goal: changing the parser's table recognition (done in wlkt.2;
  this change pins the format around it).
- Non-Goal: new reference typing — `status` cites no target.
- Non-Goal: conform-record interplay — `attested` stays the card's
  derived tier (confirmed + evidence), not a status value.

## Decisions

### D1: `status` is an optional base field, not a typed reference

Precedent: `kind` is a base field of Constraint/Property with a
closed vocabulary; status behaves the same. So:
`BASE_ROW_FIELDS["scenario_binding"] = {id, status}` in
`row_shape.rs`; the Reference Typing table and `canonical()` are
untouched, keeping `schema_matches_typing_table` a no-op. The
allowed-set widening is one table row; undeclared columns still fire
`row_shape_closed` (the existing `kind`-column fixture proves it).

### D2: closed vocabulary {draft, confirmed}, absent ≡ draft, Issue channel

`grade()` (add-scenario-card) treats anything but `confirmed` as
`unconfirmed` — a typo silently downgrades, so the vocabulary must be
enforced, not defaulted. Closed vocabularies elsewhere are Issues
(`constraint_kind_closed`, `property_kind_closed`); the new rule
`scenario_binding_status_closed` follows: one labeled finding naming
file, row, and value. Values: `draft` (authored, unconfirmed),
`confirmed` (human-confirmed provenance). Absent ≡ `draft` keeps the
16 existing table-less-of-status corpus rows and every lazy-adopter
file parsing clean.

### D3: column order pinned — id, status, given, on, asserts, verifies

The parser zips cells to headers positionally; cells beyond the
header are dropped. The eight graph-views rows that jam `confirmed`
into a sixth header-less cell prove silent misalignment is real.
Declaring `status` second means an old five-column file with a
stray sixth cell still cannot silently bind `confirmed` into a
typed column — but a header that adds `status` while rows keep the
old cell order WOULD shift cells (given→status). The corpus edit
rewrites all rows to the declared order in the same change; the
slug rule + typing would catch any drift on future files (a shifted
`verifies` cites a non-Constraint or fires own-file/typing).

### D4: h2 acceptance is a format pin, not a parser change

`SectionCtx::on_h2`/`on_h3` already match `Scenario bindings` by
heading text (wlkt.2). The revision amends the format doc's
operative statement and `kinds.md`'s row-shape constraint to accept
both spellings; h3 stays legal (append-only history — the Revision
23 section keeps its original wording).

### D5: rule rides the existing lazy walk

`lint_scenario_bindings_family` returns early on table-less files;
the status walk goes inside the family (after the slug walk), so a
table-less file reports zero status findings — lazy adoption is
unchanged.

### D6: the change dogfoods its own formats

The delta's deployed capability gains an h2 `Scenario bindings`
table binding all eighteen scenarios (fifteen existing + three new)
to their constraints — binding-on-touch (the change adds scenarios
to the capability's Model) and zero unbound-hint fallout. The table
lands on the deployed file after the companion archive (wlkt.1's
direct-edit precedent), keeping the openspec delta in its plain
ADDED-Requirements shape.

## Risks / Trade-offs

- [Issue severity for a provenance typo] A misspelled `confirmed`
  fails lint (nonzero exit). Accepted: the alternative — advisory or
  silent default — re-creates the silent-downgrade bug this cell
  exists to kill, and the vocabulary is two words.
- [Positional zip hazard] Old-order rows under a new-order header
  shift cells. Mitigated in-change (corpus rewritten) and structurally
  (slug + typing + own-file rules catch shifted cells on any future
  file).
- [Re-keyed sidecar] The layer sidecar is derived from the deployed
  file by sed; a missed re-key would leave a deployed-id reference
  inside the sidecar. Caught by lint-deltas (`total_refs` on the
  `.layer` namespace).

## Migration Plan

1. Code + tests (red → green) behind `FORMAT_REVISION = 24`.
2. Format doc + kinds row-shape wording.
3. Gates (`just lint-specs`, `ah check`, `just ci`).
4. `just archive-change id=add-binding-status-and-h2` (companion
   re-keys + attaches the layer).
5. Deployed `linter-scenario_bindings` gains its bindings table;
   graph-views rows move to the six-column shape; re-run gates.

## Open Questions

- None. Vocabulary values and severity were pinned against the card's
  existing `grade()` semantics rather than re-designed.
