//! Scenario-rollout wiring tests (add-scenario-rollout-wiring, ticket
//! specodelic-wlkt.2).
//!
//! Purpose: the `just scenario-view` recipe and the binding-on-touch
//! meter are gates, not decorations — every_state_used's lesson applied
//! to tooling. These tests invoke the real gate script and the real
//! meter so a regression in either fails CI, not just a human's
//! glance.
//!
//! Responsibilities: run `python3 scripts/scenario_view_gate.py` (the
//! byte-stable RED gate over a fixture card, rendered twice through
//! the real binary) and `python3 scripts/scenario_wave_status.py` (the
//! unannotated-hint meter grouped per capability), asserting exit 0
//! and the load-bearing output lines. Python must be on PATH (the
//! repo's doc gates already require it).

use super::*;
use crate::common::UnwrapPanic;
use std::path::Path;
use std::process::Command;

fn script(name: &str) -> Command {
    let mut cmd = Command::new("python3");
    cmd.arg(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts")
            .join(name),
    );
    cmd.current_dir(env!("CARGO_MANIFEST_DIR"));
    cmd
}

/// The RED gate (wlkt.2 acceptance): the recipe's render is
/// byte-identical twice — asserted by the script over a fixture card.
#[test]
fn scenario_view_gate_renders_a_fixture_card_byte_identically_twice() {
    let out = script("scenario_view_gate.py").output().unwrap_p();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "gate output: {text}");
    assert!(text.contains("byte-identical across two runs"), "{text}");
    assert!(!text.contains("no_projection"), "the card rendered: {text}");
}

/// The second-wave meter (wlkt.2 acceptance): unannotated-hint counts
/// per capability are visible — the graph-views pilot shows as
/// partial, the totals line shrinks as rows land.
#[test]
fn scenario_wave_meter_prints_per_capability_counts() {
    let out = script("scenario_wave_status.py").output().unwrap_p();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("binding-on-touch meter"), "{text}");
    assert!(text.contains("graph-views —"), "{text}");
    assert!(text.contains("scenario(s) unbound"), "{text}");
    assert!(text.contains("totals:"), "{text}");
}
