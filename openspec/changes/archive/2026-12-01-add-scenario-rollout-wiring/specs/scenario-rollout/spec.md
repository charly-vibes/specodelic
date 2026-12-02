## Purpose

The scenario-rollout wiring: the adoption engine for the bindings
layer, made runnable and checkable. `just scenario-view <slug>`
renders one slug's scenario card through the real binary;
`scripts/scenario_view_gate.py` is the RED gate — a fixture card must
render byte-identically twice in every format, re-rendered from the
binary, never a captured expectation; `scripts/scenario_wave_status.py`
is the binding-on-touch meter — the rollout-meter hints grouped per
capability, whose totals line shrinks as annotation rows land.
Ticket specodelic-wlkt.2; the policy this wiring serves lives in the
repo AGENTS.md (binding-on-touch: a Model-touching change annotates
the scenarios it touches in the same change).

## ADDED Requirements

### Requirement: The scenario-view recipe renders byte-stable

The wiring SHALL provide `just scenario-view <slug>` rendering the
scenario card through the real binary, and a gate
(`scripts/scenario_view_gate.py`) that renders a fixture card twice
and passes only when both renders are byte-identical in every format
and the fixture slug renders the real card, never the
`no_projection` element.

#### Scenario: The gate catches drift

- **WHEN** the fixture card renders twice through the real binary in
  each format and the two renders differ
- **THEN** `just scenario-view-gate` exits nonzero naming the drifting
  format

#### Scenario: The gate passes byte-identical

- **WHEN** the fixture card renders twice unchanged
- **THEN** `just scenario-view-gate` exits 0 with a byte-identical
  verdict per format

### Requirement: The binding-on-touch meter shows the waves

The wiring SHALL provide a meter (`scripts/scenario_wave_status.py`)
that groups the scenario-bindings rollout-meter hints per capability
directory and prints unstarted / partial / totals lines — exit 0
always, a meter never a gate — so the second wave (linter-*) is
tracked by the hints the corpus itself emits.

#### Scenario: The meter counts the unbound

- **WHEN** the corpus carries capability files with unbound scenarios
- **THEN** the meter prints one line per capability with its unbound
  count and a totals line that shrinks as rows land
