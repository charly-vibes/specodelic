# Tasks: add-scenario-rollout-wiring

## 1. Wiring

- [x] 1.1 `justfile`: `scenario-view <slug>` renders the card through
      the real binary; `scenario-view-gate` runs the byte-stable RED
      gate; `scenario-waves` runs the per-capability meter.
- [x] 1.2 `scripts/scenario_view_gate.py`: fixture card rendered twice
      (edges + mermaid) through `target/debug/specodelic`; fails on
      any drift, on a nonzero render exit, and on a no_projection
      render (the fixture binding must resolve).
- [x] 1.3 `scripts/scenario_wave_status.py`: groups the
      scenario_binding_table_absent / scenario_binding_unbound_scenario
      hints by capability dir; prints unstarted / partial / totals;
      exit 0 always (a meter, not a gate).
- [x] 1.4 `AGENTS.md`: the binding-on-touch policy line under
      Conventions, per the policy's own rule (same change).

## 2. Tests

- [x] 2.1 `tests/cli/scenario_rollout.rs`: the gate script exits 0
      with byte-identical renders; the meter exits 0 and prints the
      per-capability lines (graph-views partial) and the totals.

## 3. Gates

- [x] 3.1 `just scenario-view-gate` green; `just scenario-waves` green.
- [x] 3.2 `cargo test --test cli scenario_rollout` green.
- [x] 3.3 `openspec validate --strict` on this change; `just
      lint-specs` clean post-archive.
