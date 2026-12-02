# Change: Add bindings status cell + h2 placement (Revision 24)

## Why

Revision 23's scenario-bindings layer shipped with two gaps its first
rollout (specodelic-wlkt.1/.2) exposed, filed as specodelic-ebdg and
specodelic-kbrg:

1. **Provenance cannot be recorded.** The binding row shape is
   `{id}` + the four typed reference columns only — no status cell.
   wlkt.1's sixteen graph-views rows were human-confirmed in two HITL
   batches, but that confirmation lives only in commit history and
   the close reason; the scenario card (add-scenario-card) already
   grades a `status` cell off `Row::cells` into its confidence tiers,
   so the data channel exists while the format refuses to declare
   the column. The corpus already jams `confirmed` into a sixth,
   header-less cell on eight rows — silently dropped by the parser.
2. **The pinned placement collides with openspec.** Revision 23 pins
   the table as `### Scenario bindings` at the end of `##
   Requirements` — but in the dual-format corpus an h3 under
   `## Requirements` parses as a requirement with no scenarios. The
   parser has accepted the h2 spelling since the wlkt.2
   accommodation (`an_h2_placed_bindings_table_parses_the_same_rows`),
   and the corpus's first table (graph-views) uses h2; the format
   doc still pins the colliding spelling.

## What Changes

- **Format Revision 24** (`openspec/specs/specodelic/spec.md`, edited
  in place per the format-revision precedent; `FORMAT_REVISION` moves
  23 → 24 in `src/guide.rs`):
  - The binding row shape grows one optional base field, `status`,
    in the closed vocabulary {`draft`, `confirmed`} — the absent
    cell is `draft`. Column order pinned: `id`, `status`, then the
    four typed reference columns. Not a Reference Typing row: status
    cites no target, so the typing table and `canonical()` are
    unchanged.
  - The bindings table may sit as `### Scenario bindings` at the end
    of `## Requirements` (Revision 23's spelling) OR as a trailing
    `## Scenario bindings` h2 — the openspec-parseable placement the
    corpus uses. The parser is unchanged (it has recognized the
    table by its own heading since wlkt.2); this pins the acceptance
    in the format.
- **`openspec/specs/kinds/spec.md`**: `scenario_binding_row_shape`
  states the new base set {`id`, `status`} and both placements.
- **`linter-scenario_bindings`** (delta + layer sidecar): new
  invariant `status_vocabulary` + Issue-level rule
  `scenario_binding_status_closed` (a typo'd status silently
  downgrades a card tier, so a closed vocabulary gets a labeled
  finding — same channel as `constraint_kind_closed`) + new
  requirement with three scenarios; the model's transitions cite the
  new constraint. `BASE_ROW_FIELDS` gains `status` for
  `scenario_binding` (`src/lint/row_shape.rs`).
- **Corpus adoption**: graph-views' sixteen binding rows move to the
  declared six-column shape with `status = confirmed` — recording
  the confirmation wlkt.1's HITL batches already performed (ticket
  specodelic-ebdg's motivation); `linter-scenario_bindings` itself
  gains its own bindings table binding all eighteen scenarios to
  their constraints (binding-on-touch: this change adds scenarios to
  the capability's Model).
- **Contracts**: `.espectacular/linter-scenario_bindings/` gains the
  three new scenario TOMLs mapped to the new rule's tests.

## Impact

- Affected specs: `specodelic`, `kinds`, `linter-scenario_bindings`
- Affected code:
  - `src/lint/row_shape.rs` (base fields)
  - `src/lint/rules.rs` + `src/lint/mod.rs` (new rule + catalog)
  - `src/guide.rs` (`FORMAT_REVISION`)
  - `src/spec.rs` (doc comments only — parser unchanged)
  - message strings quoting the h3 spelling (and one test assertion)
- No Reference Typing / Schema-as-data change (`status` is a base
  field, not a morphism — `schema_matches_typing_table` untouched).
- Tickets: specodelic-ebdg, specodelic-kbrg.
