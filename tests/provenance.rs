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

/// The envelope's first finding whose `rule_id` matches — for the refs
/// tests, which pin "exactly one" per mutant.
fn finding_by_rule<'a>(json: &'a Value, rule_id: &str) -> Option<&'a Value> {
    json["data"]["findings"]
        .as_array()?
        .iter()
        .find(|f| f["rule_id"].as_str() == Some(rule_id))
}

/// Delta scenarios "Row outside the change" (`provenance.row_unknown`:
/// the derived row [[demo.prov.layer.ghost]] is defined by no change
/// layer file, while its ref stays valid) and "Unresolvable reference"
/// (`provenance.ref_unresolved`: the ref [[specodelic.no_such_row]]
/// names no deployed row, no change row, no decisions path) — each
/// mutant yields exactly one finding of its rule naming the offending
/// link, and findings exit 1 per "Provenance exit contract".
#[test]
fn provenance_bad_refs_are_findings() {
    // (fixture name, expected rule id, named link the finding must mention).
    const CASES: &[(&str, &str, &str)] = &[
        ("unknown_row", "provenance.row_unknown", "demo.prov.layer.ghost"),
        ("ref_unresolved", "provenance.ref_unresolved", "specodelic.no_such_row"),
    ];
    for &(fixture_name, rule_id, named_link) in CASES {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(code, Some(1), "case {fixture_name}: findings exit 1: {json}");
        assert!(
            finding_by_rule(&json, rule_id).is_some(),
            "case {fixture_name}: no {rule_id} finding: {json}"
        );
        let matching = findings(&json)
            .iter()
            .filter(|f| {
                let dump = format!("{f}");
                f["rule_id"].as_str() == Some(rule_id) && dump.contains(named_link)
            })
            .count();
        assert_eq!(
            matching, 1,
            "case {fixture_name}: exactly one {rule_id} finding names `{named_link}`: {json}"
        );
    }
}

/// Delta requirement "No self-derivation": a derived ref that names a row
/// the change itself defines is `provenance.self_derived` — both when it
/// names a change-only row ([[demo.prov.layer.locked]]) and when the
/// change redefines an otherwise-deployed row (`redefined.md` defines
/// [[specodelic.total_refs]], and change-defined wins). Exit 1 each.
#[test]
fn provenance_self_derived_refs_are_findings() {
    // (fixture name, named ref the finding must mention).
    const CASES: &[(&str, &str)] = &[
        ("self_derived", "demo.prov.layer.locked"),
        ("self_derived_redefined", "specodelic.total_refs"),
    ];
    for &(fixture_name, named_ref) in CASES {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(code, Some(1), "case {fixture_name}: findings exit 1: {json}");
        let hit = json["data"]["findings"]
            .as_array()
            .map(|fs| {
                fs.iter()
                    .find(|f| {
                        let dump = format!("{f}");
                        f["rule_id"].as_str() == Some("provenance.self_derived")
                            && dump.contains(named_ref)
                    })
                    .is_some()
            })
            .unwrap_or(false);
        assert!(
            hit,
            "case {fixture_name}: no provenance.self_derived finding names `{named_ref}`: {json}"
        );
    }
}

/// Delta scenario "Listed rows belong to the change" as a negative: the
/// clean change's rows and derived refs all resolve, so it exits 0 with
/// an empty findings array (advisories, when they land later, are not
/// findings and must not flip this).
#[test]
fn provenance_clean_change_has_no_findings() {
    let (code, json) = run_provenance(&fixture("clean"));
    assert_eq!(code, Some(0), "clean change exits 0: {json}");
    assert_eq!(json["ok"], serde_json::json!(true), "success envelope: {json}");
    assert!(findings(&json).is_empty(), "zero findings: {json}");
}
