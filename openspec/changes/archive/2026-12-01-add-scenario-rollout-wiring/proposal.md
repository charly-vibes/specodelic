# Change: Add scenario-rollout wiring — the recipe, the byte-stable RED gate, and the binding-on-touch meter

## Why

The scenario-bindings rollout (ticket specodelic-wlkt) adopted a
touch-driven engine: a change that touches a capability's Model
section annotates the scenarios it touches in the same change. An
engine nobody can see or run is decorative — every_state_used's lesson
for tooling. wlkt.1 landed the pilot annotations; this change wires
the engine: the `just scenario-view` recipe over a950's card, a RED
gate proving the render is byte-stable, and a meter that shows the
unannotated-hint count per capability (the linter-* family is the
named second wave). Ticket specodelic-wlkt.2.

## What Changes

- **New tooling capability `scenario-rollout`** (this change's delta +
  layer): the recipe renders one slug's scenario card through the real
  binary; a gate script (`scripts/scenario_view_gate.py`) renders a
  fixture card twice and fails unless both renders are byte-identical
  in every format — never a hand-captured expectation; a meter script
  (`scripts/scenario_wave_status.py`) groups the rollout-meter hints
  per capability and prints the shrink-only totals line.
- **`justfile`**: three recipes — `scenario-view <slug>`,
  `scenario-view-gate`, `scenario-waves`.
- **`AGENTS.md`** (edited in the same change, per the policy itself):
  the binding-on-touch policy line under Conventions — a
  Model-touching change annotates the scenarios it touches in the same
  change (draft/confirmed provenance awaits ticket specodelic-ebdg's
  status-cell revision).

## Out of Scope

- The status cell for binding rows (ticket specodelic-ebdg).
- Backfill of the 13 unannotated graph-views scenarios (backfill-on-touch).
- linter-* family annotation waves (second wave; tracked by
  `just scenario-waves`, scheduled by Model-touching work).
