//! Slice-1 RED pin for `provenance` (openspec/changes/add-requirement-provenance,
//! tasks §0–1): parse-or-refuse and the `provenance.table_shape` finding
//! class, over the real binary. The later slices' rules (row refs, verbatim
//! quotes, advisories) are deliberately NOT tested here; the fixtures carry
//! their inputs (unlisted `p1` and `held`) but slice 1 pins none of them.
//!
//! Exit contract pinned from the delta's "Provenance exit contract":
//! 0 = no findings (advisories allowed), 1 = any `provenance.*` finding
//! (the envelope contract lint maps failures to), 2 = the change dir or
//! its proposal.md is missing, or the table is unparseable — labeled
//! error, remediation hint, zero partial findings.

#[path = "common/mod.rs"]
mod common;

use assert_cmd::Command;
use common::UnwrapPanic;
use serde_json::Value;

/// Fixture root: tests/fixtures/provenance/<name>.
fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/provenance")
        .join(name)
}

/// Run the real binary on a change dir; return (exit code, parsed JSON
/// envelope). The envelope's field names are the ones every other verb
/// emits (`ok`, `envelope_kind`, `data`, `warnings`, `hints`).
fn run_provenance(path: &std::path::Path) -> (Option<i32>, Value) {
    let out = Command::cargo_bin("specodelic")
        .unwrap_p()
        .args(["provenance", path.to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap_p();
    (out.status.code(), json)
}

/// The envelope's findings array — empty when the key is absent.
fn findings(json: &Value) -> Vec<Value> {
    json["data"]["findings"].as_array().cloned().unwrap_or_default()
}

/// The labeled-error text: every warning message the envelope carries,
/// newline-joined (error envelopes label their refusal on the warning
/// channel — the compile refusals' shape).
fn labels(json: &Value) -> String {
    json["warnings"]
        .as_array()
        .map(|ws| {
            ws.iter()
                .filter_map(|w| w["message"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// Every finding must carry the provenance rule id, name the offending
/// row and name the offending cell kind — serialized per finding so the
/// assertion names which record failed.
fn assert_table_shape_finding(json: &Value, row_id: &str, cell_kind: &str) {
    let fs = findings(json);
    assert!(
        fs.iter().any(|f| {
            let dump = format!("{f}");
            f["rule_id"].as_str() == Some("provenance.table_shape")
                && dump.contains(row_id)
                && dump.contains(cell_kind)
        }),
        "no provenance.table_shape finding names row `{row_id}` and cell `{cell_kind}`: {json}"
    );
}

/// Delta refusal scenarios — "Unparseable table exits 2" (a data row with
/// fewer cells than the header), "Provenance exit contract" bullet 1
/// (missing proposal.md), and the missing change directory (same refusal
/// class): each refuses with exit 2, an error envelope, a labeled error,
/// a remediation hint, and zero partial findings; the unparseable table's
/// label must name the offending line.
#[test]
fn provenance_refusals_exit2_with_zero_findings() {
    // (change-dir path suffix under tests/fixtures/provenance, whether the
    // labeled error must name the offending table line).
    const REFUSALS: &[(&str, bool)] = &[
        ("malformed_table", true),
        ("missing_proposal", false),
        ("does-not-exist", false),
    ];
    for &(name, expects_line_number) in REFUSALS {
        let (code, json) = run_provenance(&fixture(name));
        assert_eq!(code, Some(2), "case {name}: exits 2: {json}");
        assert_eq!(json["ok"], serde_json::json!(false), "case {name}: refusal envelope: {json}");
        assert_eq!(
            json["envelope_kind"],
            serde_json::json!("error"),
            "case {name}: error envelope: {json}"
        );
        assert!(
            findings(&json).is_empty(),
            "case {name}: no partial findings: {json}"
        );
        assert!(
            !labels(&json).is_empty(),
            "case {name}: labeled error present: {json}"
        );
        assert!(
            json["hints"].as_array().is_some_and(|h| !h.is_empty()),
            "case {name}: refusal carries a remediation hint: {json}"
        );
        if expects_line_number {
            let label = labels(&json);
            assert!(
                label.chars().any(|c| c.is_ascii_digit()),
                "case {name}: labeled error names the offending line: {label}"
            );
        }
    }
}

/// Delta scenario "Malformed provenance table is a finding": each shape
/// deviation is a `provenance.table_shape` finding naming the row and
/// the cell — exit 1 per "Findings exit 1".
#[test]
fn provenance_table_shape_mutants_are_findings() {
    // (fixture name, offending row id, offending cell kind).
    const MUTANTS: &[&[&str; 3]] = &[
        &["extra_column", "demo.prov.layer", "note"],
        &["bad_basis", "demo.prov.layer.locked", "basis"],
        &["non_link_row", "demo.prov.layer.locked", "row"],
        &["duplicate_row", "demo.prov.layer", "row"],
    ];
    for &[fixture_name, row_id, cell_kind] in MUTANTS {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(code, Some(1), "case {fixture_name}: findings exit 1: {json}");
        assert_table_shape_finding(&json, row_id, cell_kind);
    }
}

/// Delta scenario "Change without an Intent section is out of scope":
/// exit 0, zero findings, and the report says no intent was found.
#[test]
fn provenance_no_intent_exit0() {
    let (code, json) = run_provenance(&fixture("no_intent"));
    assert_eq!(code, Some(0), "no intent is out of scope, exit 0: {json}");
    assert_eq!(json["ok"], serde_json::json!(true), "success envelope: {json}");
    assert!(findings(&json).is_empty(), "zero findings: {json}");
    let out = Command::cargo_bin("specodelic")
        .unwrap_p()
        .args(["provenance", fixture("no_intent").to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("no intent found"), "reports no intent: {stdout}");
}
