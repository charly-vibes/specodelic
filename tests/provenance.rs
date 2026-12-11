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
    json["data"]["findings"]
        .as_array()
        .cloned()
        .unwrap_or_default()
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
        assert_eq!(
            json["ok"],
            serde_json::json!(false),
            "case {name}: refusal envelope: {json}"
        );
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
        assert_eq!(
            code,
            Some(1),
            "case {fixture_name}: findings exit 1: {json}"
        );
        assert_table_shape_finding(&json, row_id, cell_kind);
    }
}

/// Delta scenario "Change without an Intent section is out of scope":
/// exit 0, zero findings, and the report says no intent was found.
#[test]
fn provenance_no_intent_exit0() {
    let (code, json) = run_provenance(&fixture("no_intent"));
    assert_eq!(code, Some(0), "no intent is out of scope, exit 0: {json}");
    assert_eq!(
        json["ok"],
        serde_json::json!(true),
        "success envelope: {json}"
    );
    assert!(findings(&json).is_empty(), "zero findings: {json}");
    let out = Command::cargo_bin("specodelic")
        .unwrap_p()
        .args([
            "provenance",
            fixture("no_intent").to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("no intent found"),
        "reports no intent: {stdout}"
    );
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
        (
            "unknown_row",
            "provenance.row_unknown",
            "demo.prov.layer.ghost",
        ),
        (
            "ref_unresolved",
            "provenance.ref_unresolved",
            "specodelic.no_such_row",
        ),
    ];
    for &(fixture_name, rule_id, named_link) in CASES {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(
            code,
            Some(1),
            "case {fixture_name}: findings exit 1: {json}"
        );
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
        assert_eq!(
            code,
            Some(1),
            "case {fixture_name}: findings exit 1: {json}"
        );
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
    assert_eq!(
        json["ok"],
        serde_json::json!(true),
        "success envelope: {json}"
    );
    assert!(findings(&json).is_empty(), "zero findings: {json}");
}

/// Delta requirement "Stated rows quote the intent", scenario "Paraphrase
/// is caught": a stated ref that rewords its intent sentence — same
/// meaning, different words — is `provenance.quote_not_verbatim` naming
/// that row; findings exit 1 per "Provenance exit contract".
#[test]
fn provenance_paraphrased_quotes_are_findings() {
    let (code, json) = run_provenance(&fixture("paraphrased_quote"));
    assert_eq!(code, Some(1), "findings exit 1: {json}");
    let matching = findings(&json)
        .iter()
        .filter(|f| {
            let dump = format!("{f}");
            f["rule_id"].as_str() == Some("provenance.quote_not_verbatim")
                && dump.contains("demo.prov.layer.locked")
        })
        .count();
    assert_eq!(
        matching, 1,
        "exactly one provenance.quote_not_verbatim finding names `demo.prov.layer.locked`: {json}"
    );
}

/// Delta requirement "Stated rows quote the intent", scenario "Quote
/// across a line break passes": a stated quote whose words split across
/// two physical lines still matches after whitespace normalization, so
/// no finding is emitted and the change exits 0.
#[test]
fn provenance_quote_across_linebreak_passes() {
    let (code, json) = run_provenance(&fixture("quote_linebreak"));
    assert_eq!(code, Some(0), "line-wrapped quote passes: {json}");
    assert_eq!(
        json["ok"],
        serde_json::json!(true),
        "success envelope: {json}"
    );
    assert!(findings(&json).is_empty(), "zero findings: {json}");
}

/// Delta requirement "Intent rows are stated", scenario "Assumed or
/// derived intent row is a finding" (basis `derived` on the change's
/// intent row) plus a Provenance table where the intent row is absent
/// entirely — each is exactly one `provenance.intent_not_stated` finding
/// naming both the layer file and the intent id, exit 1 per "Provenance
/// exit contract".
#[test]
fn provenance_intent_rows_must_be_stated() {
    // (fixture name, deviation description for the assert prefix).
    const CASES: &[(&str, &str)] = &[
        ("derived_intent", "basis derived"),
        ("missing_intent_row", "row absent"),
    ];
    for &(fixture_name, description) in CASES {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(
            code,
            Some(1),
            "case {fixture_name} ({description}): findings exit 1: {json}"
        );
        let matching = findings(&json)
            .iter()
            .filter(|f| {
                let dump = format!("{f}");
                f["rule_id"].as_str() == Some("provenance.intent_not_stated")
                    && dump.contains("layer.md")
                    && dump.contains("demo.prov.layer")
            })
            .count();
        assert_eq!(
            matching, 1,
            "case {fixture_name} ({description}): exactly one provenance.intent_not_stated finding names `layer.md` and `demo.prov.layer`: {json}"
        );
    }
}

/// Delta requirement "Assumed rows are listed": when a change layer defines
/// rows the Provenance table does not list, the report carries exactly one
/// `provenance.assumed` advisory (not a finding) naming the layer, the
/// unlisted row ids, and the layer's stated/derived/assumed counts — exit
/// stays 0 and findings stay empty per "Provenance exit contract" (slide
/// 4, tasks §4). When every layer row is listed (`fully_listed`), no
/// assumed advisory is emitted.
#[test]
fn provenance_assumed_rows_are_listed_per_layer() {
    // (fixture name, expected unlisted row ids or None when fully listed,
    // expected (stated, derived, assumed) counts or None when fully listed).
    const CASES: &[(&str, Option<&[&str]>, Option<(u32, u32, u32)>)] = &[
        (
            "clean",
            Some(&["demo.prov.layer.p1", "demo.prov.layer.model.held"]),
            Some((3, 2, 2)),
        ),
        ("fully_listed", None, None),
    ];
    for &(fixture_name, expected_assumed, expected_counts) in CASES {
        let (code, json) = run_provenance(&fixture(fixture_name));
        assert_eq!(
            code,
            Some(0),
            "case {fixture_name}: advisories exit 0: {json}"
        );
        assert!(
            findings(&json).is_empty(),
            "case {fixture_name}: advisories are not findings: {json}"
        );
        let assumed: Vec<&Value> = json["data"]["advisories"]
            .as_array()
            .map(|as_| {
                as_.iter()
                    .filter(|a| a["rule_id"].as_str() == Some("provenance.assumed"))
                    .collect()
            })
            .unwrap_or_default();
        match expected_assumed {
            Some(expected_ids) => {
                assert_eq!(
                    assumed.len(),
                    1,
                    "case {fixture_name}: exactly one provenance.assumed advisory: {json}"
                );
                let dump = format!("{}", assumed[0]);
                assert!(
                    dump.contains("demo-prov/layer.md") || dump.contains("demo.prov.layer"),
                    "case {fixture_name}: advisory names the layer: {dump}"
                );
                for id in expected_ids {
                    assert!(
                        dump.contains(id),
                        "case {fixture_name}: advisory lists unlisted row `{id}`: {dump}"
                    );
                }
                // The layer's other rows are listed, so must not appear as unlisted.
                for listed in [
                    "demo.prov.layer.locked",
                    "demo.prov.layer.model.confirmed",
                    "demo.prov.layer.resolves",
                    "demo.prov.layer.confirm",
                ] {
                    assert!(
                        !dump.contains(listed),
                        "case {fixture_name}: advisory must not list listed row `{listed}`: {dump}"
                    );
                }
                if let Some((stated, derived, total_assumed)) = expected_counts {
                    for (label, count) in [
                        ("stated", stated),
                        ("derived", derived),
                        ("assumed", total_assumed),
                    ] {
                        assert!(
                            dump.contains(&count.to_string()),
                            "case {fixture_name}: advisory reports {label} count {count}: {dump}"
                        );
                    }
                }
            }
            None => {
                assert!(
                    assumed.is_empty(),
                    "case {fixture_name}: fully listed layer emits no assumed advisory: {json}"
                );
            }
        }
    }
}

/// Delta requirement "Cold-read advisory": a deixis reference from the
/// closed list (`the above`, …) inside the Intent paragraph with no
/// stated ref quoting it is one `provenance.unresolved_reference`
/// advisory naming the location and the matched token — exit stays 0 and
/// findings stay empty per "Provenance exit contract" (tasks §4).
#[test]
fn provenance_leftover_reference_warns_without_failing() {
    let (code, json) = run_provenance(&fixture("as_above_intent"));
    assert_eq!(code, Some(0), "advisories exit 0: {json}");
    assert!(
        findings(&json).is_empty(),
        "advisories are not findings: {json}"
    );
    let matching: Vec<&Value> = json["data"]["advisories"]
        .as_array()
        .map(|as_| {
            as_.iter()
                .filter(|a| a["rule_id"].as_str() == Some("provenance.unresolved_reference"))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        matching.len(),
        1,
        "exactly one provenance.unresolved_reference advisory: {json}"
    );
    let dump = format!("{}", matching[0]);
    assert!(
        dump.contains("as above"),
        "advisory names the matched token `as above`: {dump}"
    );
    assert!(
        dump.contains("option <n>"),
        "advisory names the matched token `option <n>`: {dump}"
    );
    assert!(
        dump.contains("proposal.md"),
        "advisory names the location `proposal.md`: {dump}"
    );
}

/// Run the real binary with arbitrary args; return (exit code, raw stdout).
fn run_raw(args: &[&str]) -> (Option<i32>, String) {
    let out = Command::cargo_bin("specodelic")
        .unwrap_p()
        .args(args)
        .output()
        .unwrap_p();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Sorted (relative path, byte length) pairs of the fixture tree — the
/// write-nothing snapshot compared before and after the runs.
fn fixture_snapshot(root: &std::path::Path) -> Vec<(String, u64)> {
    fn walk(dir: &std::path::Path, rel: &str, acc: &mut Vec<(String, u64)>) {
        for entry in std::fs::read_dir(dir).unwrap_p() {
            let entry = entry.unwrap_p();
            let path = entry.path();
            let name = entry.file_name().into_string().unwrap_or_default();
            let child_rel = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            if path.is_dir() {
                walk(&path, &child_rel, acc);
            } else {
                acc.push((child_rel, path.metadata().map(|m| m.len()).unwrap_or(0)));
            }
        }
    }
    let mut acc = Vec::new();
    walk(root, "", &mut acc);
    acc.sort();
    acc
}

/// Delta requirement "Read-only and model-free", scenario "Check writes
/// nothing": the provenance check must produce identical results with
/// HOME pointed at an empty directory and must not create or modify any
/// file under the change tree. This is a guard pinning an already-true
/// invariant (nothing writes today) — it exists so a future model-backed
/// implementation cannot silently start writing.
#[test]
fn provenance_read_only_is_home_independent() {
    let clean = fixture("clean");
    let before = fixture_snapshot(&clean);

    // (a) default environment
    let (code_a, json_a) = run_provenance(&clean);

    // (b) HOME at a fresh empty temp directory
    let home = std::env::temp_dir().join(format!(
        "spk-prov-ro-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&home).unwrap_p();
    let raw_b = Command::cargo_bin("specodelic")
        .unwrap_p()
        .args(["provenance", clean.to_str().unwrap_p(), "--json"])
        .env("HOME", &home)
        .output()
        .unwrap_p();
    let code_b = raw_b.status.code();
    let json_b: Value = serde_json::from_slice(&raw_b.stdout).unwrap_p();
    let _ = std::fs::remove_dir_all(&home);

    assert_eq!(code_a, code_b, "same exit under an empty HOME");
    // Identical envelopes except `meta` (run duration differs per run).
    let (mut a, mut b) = (json_a.clone(), json_b.clone());
    a["meta"] = Value::Null;
    b["meta"] = Value::Null;
    assert_eq!(a, b, "identical envelope (modulo meta) under an empty HOME");

    let after = fixture_snapshot(&clean);
    assert_eq!(before, after, "fixture tree unchanged by the two runs");
}

/// Delta task 5.1: the explain-topic docs check requires a `provenance`
/// topic. `spk explain provenance` must succeed (exit 0 per cmd_explain's
/// known-topic path) and its output must document the topic itself, the
/// three grades (`stated`, `derived`, `assumed`), the `Intent` section,
/// and the `exit` contract. Today `provenance` is not in guide::TOPICS, so
/// the unknown-topic path exits 2 — that failure is the RED.
#[test]
fn provenance_explain_documents_provenance_topic() {
    let (code, stdout) = run_raw(&["explain", "provenance"]);
    assert_eq!(code, Some(0), "known topic exits 0: {stdout}");
    let lower = stdout.to_lowercase();
    for needle in [
        "provenance",
        "stated",
        "derived",
        "assumed",
        "intent",
        "exit",
    ] {
        assert!(
            lower.contains(needle),
            "explain output names `{needle}`: {stdout}"
        );
    }
}

/// Delta requirement "Unresolvable reference" (ro5u finding, decisions-path
/// restriction): a `derived` ref that is a plain path — not a `[[link]]` —
/// resolves only when it is a repository-relative path to an existing file
/// under `openspec/decisions/`. Anything else — a repo file outside
/// decisions (`Cargo.toml` on the `resolves` row) or an absolute path
/// (`/etc/hosts` on the `confirm` row) — is a `provenance.ref_unresolved`
/// finding naming that row and path. RED today: `check_refs` accepts ANY
/// existing path, so both rows pass silently and the change exits 0.
#[test]
fn provenance_path_refs_must_live_under_decisions() {
    let (code, json) = run_provenance(&fixture("path_ref_outside_decisions"));
    assert_eq!(
        code,
        Some(1),
        "case path_ref_outside_decisions: findings exit 1: {json}"
    );
    let unresolved: Vec<String> = findings(&json)
        .iter()
        .filter(|f| f["rule_id"].as_str() == Some("provenance.ref_unresolved"))
        .map(|f| format!("{f}"))
        .collect();
    assert_eq!(
        unresolved.len(),
        2,
        "case path_ref_outside_decisions: exactly two ref_unresolved findings: {json}"
    );
    assert!(
        unresolved.iter().any(|f| f.contains("Cargo.toml")),
        "case path_ref_outside_decisions: the repo-file-outside-decisions ref is unresolved: {unresolved:?}"
    );
    assert!(
        unresolved.iter().any(|f| f.contains("/etc/hosts")),
        "case path_ref_outside_decisions: the absolute-path ref is unresolved: {unresolved:?}"
    );
}

/// Delta requirement "No self-derivation" (ro5u finding, model-row
/// spelling): a layer-defined row includes the Model section's rows, so a
/// derived `[[link]]` to `demo.prov.layer.model.held` — a state the
/// change's own layer defines — is `provenance.self_derived`, not
/// `provenance.ref_unresolved`. RED today: the self-derivation arm uses
/// the shared resolver's link spelling only, so the model row falls
/// through to the unresolved arm instead.
#[test]
fn provenance_model_row_self_derivation_is_a_finding() {
    let (code, json) = run_provenance(&fixture("self_derived_model"));
    assert_eq!(
        code,
        Some(1),
        "case self_derived_model: findings exit 1: {json}"
    );
    let self_derived: Vec<String> = findings(&json)
        .iter()
        .filter(|f| f["rule_id"].as_str() == Some("provenance.self_derived"))
        .map(|f| format!("{f}"))
        .collect();
    assert_eq!(
        self_derived.len(),
        1,
        "case self_derived_model: exactly one self_derived finding: {json}"
    );
    assert!(
        self_derived[0].contains("demo.prov.layer.model.held"),
        "case self_derived_model: the finding names the model row: {}",
        self_derived[0]
    );
    assert!(
        finding_by_rule(&json, "provenance.ref_unresolved").is_none(),
        "case self_derived_model: no ref_unresolved misclassification: {json}"
    );
}

/// Delta requirement on the table parser's link cells (ro5u finding,
/// padded link): the shared `split_cells` trims each cell, and the shared
/// parser trims link targets, so a row cell spelled
/// `[[ demo.prov.layer.locked ]]` — inner padding, stated basis and
/// verbatim ref unchanged — must stay the same link. Zero findings, exit
/// 0. RED today: `one_link` does not trim the target, so the padded
/// spelling is no link at all and produces false `row_unknown` and
/// `intent_not_stated` findings.
#[test]
fn provenance_padded_link_cells_stay_clean() {
    let (code, json) = run_provenance(&fixture("padded_link"));
    assert_eq!(
        code,
        Some(0),
        "case padded_link: the padded link is the same link, exit 0: {json}"
    );
    assert!(
        findings(&json).is_empty(),
        "case padded_link: no findings for inner link padding: {json}"
    );
}

/// Guard tests for the cold-read advisory's two under-covered arms (ro5u
/// finding d — documented as such; both pass on the shipped behavior):
///
/// (a) the `option <n>` arm (spec scenario "Leftover reference warns
///     without failing": "do option 2 as above") — the intent advisory
///     names BOTH matched tokens, the canonical `option <n>` spelling
///     (the match is case-insensitive, the report canonical) and
///     `as above`.
/// (b) the layer-statement source (spec "Cold-read advisory": the scan
///     covers "a change layer's intent `statement`") — a listed token in
///     the layer statement yields exactly one advisory naming the layer
///     file, while the Intent prose of the same fixture carries no listed
///     token and stays silent.
#[test]
fn provenance_cold_read_covers_option_n_and_layer_statements() {
    // (a) the option <n> arm in the Intent prose.
    let (code, json) = run_provenance(&fixture("as_above_intent"));
    assert_eq!(code, Some(0), "case as_above_intent: advisories exit 0: {json}");
    let advisories: Vec<String> = json["data"]["advisories"]
        .as_array()
        .map(|as_| {
            as_.iter()
                .filter(|a| {
                    a["rule_id"].as_str() == Some("provenance.unresolved_reference")
                })
                .map(|a| format!("{a}"))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        advisories.len(),
        1,
        "case as_above_intent: exactly one unresolved_reference advisory: {json}"
    );
    assert!(
        advisories[0].contains("option <n>"),
        "case as_above_intent: advisory names the option <n> token: {}",
        advisories[0]
    );
    assert!(
        advisories[0].contains("as above"),
        "case as_above_intent: advisory names the as above token: {}",
        advisories[0]
    );

    // (b) the layer-statement source, with the Intent prose silent.
    let (code, json) = run_provenance(&fixture("deixis_in_layer_statement"));
    assert_eq!(
        code,
        Some(0),
        "case deixis_in_layer_statement: advisories exit 0: {json}"
    );
    let advisories: Vec<&Value> = json["data"]["advisories"]
        .as_array()
        .map(|as_| {
            as_.iter()
                .filter(|a| {
                    a["rule_id"].as_str() == Some("provenance.unresolved_reference")
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        advisories.len(),
        1,
        "case deixis_in_layer_statement: exactly one unresolved_reference advisory: {json}"
    );
    let dump = format!("{}", advisories[0]);
    assert!(
        dump.contains("layer.md"),
        "case deixis_in_layer_statement: advisory names the layer file: {dump}"
    );
    assert!(
        dump.contains("as above"),
        "case deixis_in_layer_statement: advisory names the matched token: {dump}"
    );
}
