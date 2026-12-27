// (split from tests/cli.rs — specodelic-g17 file_lines ratchet)
use super::*;
use crate::common::UnwrapPanic;

// ---- specodelic-zo9: dual_format_valid lint rule (retired by
// Revision 19, add-delta-layer-sidecar — the mirror it policed is
// unwritable in a plain delta, so the half-format shape is no longer a
// finding; the CLI test keeps checking the retirement end to end) ----

#[test]
fn lint_no_longer_flags_half_format_dual_file_via_cli() {
    // A file with frontmatter + ## ADDED Requirements but no sibling
    // ## Requirements used to fire dual_format_valid; Revision 19
    // retired the rule with the mirror.
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("spec.md"),
        "---\nid: spec\nkind: intent\nstatement: \"THE change SHALL be dual-format\"\n---\n\n## ADDED Requirements\n\n### Requirement: Something\nThe system SHALL do the thing.\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        !stdout.contains("dual_format_valid"),
        "the rule is retired: {stdout}"
    );
}

// ---- specodelic-6pi: recursive spec collection, no silent empty success ----

#[test]
fn lint_finds_specs_in_nested_directories() {
    // collect_specs must recurse: a spec in a subdirectory is linted,
    // not silently ignored (beads specodelic-6pi).
    let dir = tempfile::tempdir().unwrap_p();
    let nested = dir.path().join("domain").join("deep");
    std::fs::create_dir_all(&nested).unwrap_p();
    write_bad_ears_spec(&nested.join("nested_spec.md"), "nested_spec");
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        stdout.contains("nested_spec.md"),
        "nested spec must be linted: {stdout}"
    );
    assert!(stdout.contains("ears_syntax"));
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn lint_skips_hidden_and_build_directories() {
    // Recursive collection must not sweep .git/, target/, node_modules/:
    // exactly the top-level spec is linted, junk specs are never read.
    let dir = tempfile::tempdir().unwrap_p();
    write_bad_ears_spec(&dir.path().join("top_spec.md"), "top_spec");
    for junk in [".git", "target", "node_modules"] {
        let j = dir.path().join(junk);
        std::fs::create_dir_all(&j).unwrap_p();
        let id = format!("junk_{}", junk.trim_start_matches('.'));
        write_bad_ears_spec(&j.join(format!("{id}.md")), &id);
    }
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    assert_eq!(json["data"]["files_linted"], 1, "only the top-level spec");
    let issues = json["data"]["issues"].as_array().unwrap_p();
    assert!(!issues.is_empty(), "top_spec's ears_syntax must fire");
    assert!(
        issues.iter().all(|i| i["file"]
            .as_str()
            .map(|f| f.contains("top_spec.md"))
            .unwrap_or(false)),
        "no finding may come from hidden/build dirs: {issues:?}"
    );
}

#[test]
fn lint_fails_with_hint_when_no_specs_found() {
    // A directory with no spec files must not yield a silent ok:true —
    // that's a false green (beads specodelic-6pi). Failure message rides
    // stderr even in JSON mode (convention of record).
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(dir.path().join("README.md"), "# not a spec\n").unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(stderr.contains("no spec files found"), "stderr: {stderr}");
    // JSON mode keeps the remediation hint inside the envelope (stdout);
    // the footer prints to stderr only in human mode (convention of record)
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(stdout.contains("frontmatter"), "envelope hint: {stdout}");
    // Invocation error exits 2 (specodelic-7rr item 2) — distinct from
    // findings (1); the envelope kind agrees (error).
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn lint_fails_on_parse_error_even_when_other_specs_parse() {
    // specodelic-in9: a malformed frontmatter file in a directory that
    // also holds parseable specs rode the warnings channel of a success
    // envelope — exit 0 — so the pre-commit gate let a corrupted spec
    // commit (empirically verified with a gate-probe commit). A parse
    // error is a failure regardless of the rest of the batch.
    let dir = tempfile::tempdir().unwrap_p();
    let good = dir.path().join("good.md");
    write_parse_fixture(&good, "good");
    let broken = dir.path().join("broken.md");
    std::fs::write(&broken, "---\nid: [unclosed\nkind: intent\n---\nbody\n").unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_ne!(
        out.status.code(),
        Some(0),
        "parse error must fail the lint stage (exit 0 = gate passes)"
    );
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        stdout.contains("broken.md"),
        "the parse error must name the offending file: {stdout}"
    );

    // Single malformed file keeps its labeled invocation failure (exit 2).
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(dir.path().join("broken.md"), "---\nid: [unclosed\n").unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn lint_corpus_is_fully_clean() {
    // The corpus is the first dogfood target: every spec file must parse,
    // every reference must resolve, and every constraint must be covered
    // by a deriving property (beads specodelic-qc8 closed the last gaps).
    let out = spk()
        .args(["lint", "openspec/specs", "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    // 47 = the migrated corpus (22) + the capability specs deployed before
    // the single-tree migration (jf1, 44 at that count) + the
    // svc-contracts-pack capability (add-svc-contracts-pack, 2026-10-14)
    // + the conform capability (add-conform, 2026-10-16)
    // + the graph-views capability (add-graph-views, s8fg task 7.1
    // companion archive, 2026-10-19).
    // 48 = + the audit capability (add-evidence-audit companion archive,
    // specodelic-x0wy, 2026-11-11).
    // 49 = + the content-advisories checker (specodelic-xci).
    // 50 = + the check capability (add-check-judge-verb companion archive,
    // specodelic-sqgv, 2026-11-18).
    // 51 = + the scenario-bindings checker spec (lksd's deployed
    // companion, openspec/specs/linter-scenario_bindings/spec.md).
    // 52 = + the scenario-reconciliation checker spec (vkxv's deployed
    // companion, openspec/specs/linter-scenario_reconciliation/spec.md).
    // 53 = + the scenario-rollout wiring spec (wlkt.2's deployed
    // companion, openspec/specs/scenario-rollout/spec.md).
    // 54 = + the requirement-provenance capability (add-requirement-
    // provenance companion archive, specodelic-9g04.7, 2026-12-11).
    assert_eq!(data["files_linted"], 54);
    let issues = data["issues"].as_array().unwrap_p();
    assert!(issues.is_empty(), "corpus lint findings: {issues:?}");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn graph_corpus_is_fully_resolved() {
    let out = spk()
        .args(["graph", "openspec/specs", "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    assert!(data["dangling"].as_array().unwrap_p().is_empty());
    assert!(data["edges"].as_array().unwrap_p().len() > 300);
    // specodelic-cxq (2026-09-30): the corpus is reconciled with the
    // Reference Typing table — zero typing-forbidden edges, and the
    // graph therefore exits 0 (the old "violations tolerated until
    // cxq" escape hatch is gone).
    let violations = data["violations"].as_array().unwrap_p();
    assert!(
        violations.is_empty(),
        "corpus typing violations: {violations:?}"
    );
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn graph_real_id_files_resolve_corpus_wide_and_typos_dangle() {
    // Revision 18 (specodelic-mcy): the self-containment law retired
    // with `id: spec` — distinct real-id files resolve corpus-wide (a
    // cross-file ref between them produces an edge, no dangling), while
    // a typo'd file segment still dangles (the CORR-001 protection now
    // rests on real ids, not on a scoped index).
    let dir = tempfile::tempdir().unwrap_p();
    let a = dir.path().join("demo-a");
    let b = dir.path().join("demo-b");
    std::fs::create_dir_all(&a).unwrap_p();
    std::fs::create_dir_all(&b).unwrap_p();
    std::fs::write(
        a.join("spec.md"),
        "---\nid: demo.a\nkind: intent\nstatement: \"THE a SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| local_a | invariant | `x` | [[demo.a]] |\n| cross | invariant | `cites beta's row` | [[demo.a]] |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[demo.a.local_a]] ∧ [[demo.b.row_in_b]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| pa | unit | [[demo.a.local_a]] | `g()` | `x` |\n| pc | unit | [[demo.a.cross]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    std::fs::write(
        b.join("spec.md"),
        "---\nid: demo.b\nkind: intent\nstatement: \"THE b SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| row_in_b | invariant | `z` | [[demo.b]] |\n\n## Model\n\n### States\n\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s2 | s2 | [[demo.b.row_in_b]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| pb | unit | [[demo.b.row_in_b]] | `g()` | `z` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        !stdout.contains("demo.b.row_in_b is not defined"),
        "cross-file ref between real-id files must resolve: {stdout}"
    );
    // Typo'd file segment still dangles.
    let c = dir.path().join("demo-c");
    std::fs::create_dir_all(&c).unwrap_p();
    std::fs::write(
        c.join("spec.md"),
        "---\nid: demo.c\nkind: intent\nstatement: \"THE c SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| cc | invariant | `x` | [[demo.c]] |\n\n## Model\n\n### States\n\n- `s3`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s3 | s3 | [[demo.ccc.cc]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| pc | unit | [[demo.c.cc]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        stdout.contains("demo.ccc"),
        "typo'd file segment must dangle in the graph: {stdout}"
    );
}

/// Rev 7 of kinds.md — CORR-003 (RED first): intent_row_shape now
/// acknowledges optionally-declared frontmatter keys (currently
/// `checked_against_core`, per openspec/specs/AGENTS.md) beside the three base
/// fields. The linter's frontmatter_valid stays a subset check, so a
/// spec carrying the extra key must lint clean — this pins the
/// spec-text reading at tool level (a future stricter check would fail
/// here loudly, never silently).
#[test]
fn extra_frontmatter_key_lints_clean() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("extra.md"),
        "---\nid: extra\nkind: intent\nchecked_against_core: clear\nstatement: \"THE extra SHALL carry an optional key\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c | invariant | `x` | [[extra]] |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[extra.c]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|-----------|\n| p | unit | [[extra.c]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0), "exit 0");
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    let issues = json["data"]["issues"].as_array().unwrap_p();
    assert!(
        issues.is_empty(),
        "optional frontmatter key must lint clean (subset reading): {issues:?}"
    );
    // The parser must actually capture the key as an extra field, not
    // silently drop it — this is what makes the spec-text assertion
    // meaningful rather than vacuous (an unparsed key would "pass" any
    // future strict check).
    let out = spk()
        .args([
            "parse",
            dir.path().join("extra.md").to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    assert!(
        json["data"]["intent"]["extra"]["checked_against_core"].is_string(),
        "parser captures the extra frontmatter field: {json}"
    );
}

/// Rev 10 tiered own-file reachability (specodelic-erb, RED first):
/// `single_root_reachable` lands on the file's OWN intent through
/// own-file primary linkage; cross-file typed edges (guard citations of
/// foreign constraints, satisfies, observes) are outbound leaves, never
/// reachability paths. Tiered: a row whose ONLY tie is cross-file gets
/// an advisory warning (warnings channel), never a silent pass — while
/// a row with no path to ANY intent still hard-fails.
#[test]
fn cross_file_only_rows_warn_advisory_never_silent() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("base.md"),
        "---\nid: base\nkind: intent\nstatement: \"THE base SHALL anchor\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| base_invariant | invariant | `x` | [[base]] |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[base.base_invariant]] |\n",
    )
    .unwrap_p();
    std::fs::write(
        dir.path().join("consumer.md"),
        "---\nid: consumer\nkind: intent\nstatement: \"THE consumer SHALL consume\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| orphan_c | invariant | `y` | |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[base.base_invariant]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap_p();
    let issues = json["data"]["issues"]
        .as_array()
        .unwrap_p()
        .iter()
        .filter(|i| i["rule_id"] == "linter.single_root_reachable")
        .cloned()
        .collect::<Vec<_>>();
    // Hard tier: the unlinked row still fails.
    assert_ne!(out.status.code(), Some(0), "orphan row must hard-fail");
    assert!(
        issues
            .iter()
            .any(|i| i["message"].as_str().unwrap_p().contains("orphan_c")),
        "row with no path to ANY intent must hard-fail: {issues:?}"
    );
    // The cross-file-only component {t, s1} must NOT hard-fail.
    assert!(
        !issues.iter().any(|i| i["message"]
            .as_str()
            .unwrap_p()
            .contains("[[base.base_invariant]]"))
            || !issues.iter().any(|i| {
                let m = i["message"].as_str().unwrap_p();
                (m.contains(" t") || m.contains("s1")) && !m.contains("orphan_c")
            }),
        "cross-file-only rows must not ride the issues channel: {issues:?}"
    );
    // Advisory tier: the same rows warn on the warnings channel.
    let warnings: Vec<String> = json["warnings"]
        .as_array()
        .unwrap_p()
        .iter()
        .map(|w| w["message"].as_str().unwrap_or_default().to_string())
        .collect();
    assert!(
        warnings.iter().any(|w| w.contains("single_root_reachable")
            && w.contains("t")
            && w.contains("s1")
            && w.contains("cross-file")),
        "cross-file-only rows must produce the advisory warning: {warnings:?}"
    );
}

/// add-error-contract task 1.1 (RED first): the corpus must publish the
/// cross-cutting output contract — openspec/specs/errors/spec.md owns the three
/// `extension_point` rows, each pointing at its own intent and each
/// covered by a falsifying property (error_property_names_label's
/// coverage half is enforced today; the exact-label half is tier 2).
/// Fails before openspec/specs/errors/spec.md exists — observed RED 2026-09-30.
#[test]
fn error_contract_rows_are_published() {
    let out = spk()
        .args(["graph", "openspec/specs", "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let edges = json["data"]["edges"].as_array().unwrap_p();
    for row in [
        "envelope_error_kind",
        "exit_code_mapping",
        "remediation_hint_present",
    ] {
        let id = format!("errors.{row}");
        assert!(
            edges.iter().any(|e| e["kind"] == "constraints.traces_to"
                && e["from"] == id
                && e["to"] == "errors"),
            "contract row {id} not published (no traces_to edge to its own intent)"
        );
        assert!(
            edges
                .iter()
                .any(|e| e["kind"] == "properties.derives_from" && e["to"] == id),
            "contract row {id} has no falsifying property"
        );
    }
}

/// add-error-contract task 2.1 (RED first): the per-file gaps named
/// mechanically from the graph. After phase 2 this holds:
/// - every failure terminal (inbound transitions.to, no outbound
///   transitions.from, name containing "fail") emits exactly ONE
///   file-owned labeled error Constraint (single_labeled_failure at
///   model altitude), and every label is property-covered;
/// - the exact label set per file matches the phase-2 plan (compile
///   splits extraction/emission; multi-class files split failure states);
/// - every failure transition with ≥1 guard citations cites exactly the
///   citation set of its success sibling (guard_negation_typed, D2);
/// - the only zero-citation failure guards are orchestrate's carved-out
///   stage-fails (the D2 carve-out is a checked list);
/// - no state carries ≥2 inbound failure transitions with differing
///   citation sets (failure_class_is_state, D2a).
#[test]
fn failure_terminals_emit_labeled_errors() {
    #[rustfmt::skip]
    let out = spk().args(["graph", "openspec/specs", "--json"]).output().unwrap_p(); // at the function_lines ratchet
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let edges = json["data"]["edges"].as_array().unwrap_p();
    let e = |k: &str| -> Vec<(String, String)> {
        edges
            .iter()
            .filter(|x| x["kind"] == k)
            .map(|x| {
                (
                    x["from"].as_str().unwrap_p().to_string(),
                    x["to"].as_str().unwrap_p().to_string(),
                )
            })
            .collect()
    };
    let to_state = e("transitions.to");
    let from_state = e("transitions.from");
    let guard = e("transitions.guard");
    let emits = e("states.emits");
    let derives = e("properties.derives_from");

    let outbound: std::collections::BTreeSet<&str> =
        from_state.iter().map(|(_, s)| s.as_str()).collect();
    let mut inbound: std::collections::BTreeMap<&str, Vec<&str>> =
        std::collections::BTreeMap::new();
    for (f, t) in &to_state {
        inbound.entry(t.as_str()).or_default().push(f);
    }
    // failure terminals: terminal states named *fail* (node id is
    // <file-id>.<state-id> — linter.failure_shape)
    let is_fail_state = |node: &str| -> bool {
        node.rsplit_once('.')
            .map(|(_, st)| st.contains("fail"))
            .unwrap_or(false)
    };
    let failure_terminals: Vec<&str> = inbound
        .iter()
        .filter(|(s, _)| !outbound.contains(**s) && is_fail_state(s))
        .map(|(s, _)| *s)
        .collect();
    assert!(
        failure_terminals.len() >= 20,
        "expected the split corpus's failure terminals, got {failure_terminals:?}"
    );

    // exactly one labeled error per failure state, label property-covered
    for s in &failure_terminals {
        let targets: Vec<&String> = emits
            .iter()
            .filter(|(f, _)| f.as_str() == *s)
            .map(|(_, t)| t)
            .collect();
        assert_eq!(
            targets.len(),
            1,
            "failure terminal {s} must emit exactly one labeled error"
        );
        let label = targets[0];
        assert!(
            derives.iter().any(|(_, t)| t == label),
            "error label {label} has no falsifying property"
        );
    }

    // exact label set per file (phase-2 plan)
    let expected: &[(&str, &[&str])] = &[
        (
            "compile",
            &["compile.extraction_failure", "compile.emission_failure"],
        ),
        (
            "rename",
            &[
                "rename.validation_failure",
                "rename.apply_failure",
                "rename.post_check_failure",
            ],
        ),
        (
            "linter.coverage",
            &[
                "linter.coverage.count_failure",
                "linter.coverage.law_case_failure",
            ],
        ),
        (
            "linter.referential_integrity",
            &[
                "linter.referential_integrity.index_failure",
                "linter.referential_integrity.resolution_failure",
            ],
        ),
        (
            "linter.ears_syntax",
            &[
                "linter.ears_syntax.pattern_failure",
                "linter.ears_syntax.id_check_failure",
            ],
        ),
        (
            "linter.external_completeness",
            &[
                "linter.external_completeness.manifest_failure",
                "linter.external_completeness.mapping_failure",
                "linter.external_completeness.resolution_failure",
            ],
        ),
        ("linter.frontmatter", &["linter.frontmatter.check_failure"]),
        ("linter.graph_shape", &["linter.graph_shape.check_failure"]),
        (
            "linter.model_shape",
            &[
                "linter.model_shape.pairing_failure",
                "linter.model_shape.field_check_failure",
            ],
        ),
        (
            "linter.schema_shape",
            &[
                "linter.schema_shape.kind_check_failure",
                "linter.schema_shape.diff_failure",
                "linter.schema_shape.parser_audit_failure",
            ],
        ),
        ("graph", &["graph.extraction_failure"]),
        (
            "kinds",
            &["kinds.kind_assignment_failure", "kinds.shape_check_failure"],
        ),
        (
            "merge",
            &[
                "merge.collision_failure",
                "merge.reverification_failure",
                "merge.merge_aborted",
            ],
        ),
        (
            "orchestrate",
            &[
                "orchestrate.lint_stage_failure",
                "orchestrate.compile_stage_failure",
                "orchestrate.model_check_stage_failure",
                "orchestrate.verify_stage_failure",
            ],
        ),
        ("verify", &["verify.verification_failure"]),
    ];
    for (file, labels) in expected {
        let prefix = format!("{file}.");
        let mut got: Vec<&str> = emits
            .iter()
            .filter(|(f, _)| f.as_str().starts_with(&prefix))
            .map(|(_, t)| t.as_str())
            .collect();
        got.sort();
        let mut want: Vec<&str> = labels.to_vec();
        want.sort();
        assert_eq!(got, want, "emits label set mismatch for {file}");
    }

    // guard_negation_typed + failure_class_is_state, mechanically
    let from_of: std::collections::BTreeMap<&str, &str> = from_state
        .iter()
        .map(|(t, s)| (t.as_str(), s.as_str()))
        .collect();
    let to_of: std::collections::BTreeMap<&str, &str> = to_state
        .iter()
        .map(|(t, s)| (t.as_str(), s.as_str()))
        .collect();
    let cites = |t: &str| -> Vec<&str> {
        let mut v: Vec<&str> = guard
            .iter()
            .filter(|(f, _)| f.as_str() == t)
            .map(|(_, x)| x.as_str())
            .collect();
        v.sort();
        v
    };
    let mut by_state: std::collections::BTreeMap<&str, Vec<&str>> =
        std::collections::BTreeMap::new();
    for (t, s) in &to_of {
        if is_fail_state(s) {
            by_state.entry(*s).or_default().push(t);
        }
    }
    for (s, fails) in &by_state {
        // failure_class_is_state: differing citation sets must be split
        let mut sets: Vec<Vec<&str>> = fails.iter().map(|t| cites(t)).collect();
        sets.sort();
        sets.dedup();
        assert_eq!(
            sets.len(),
            1,
            "state {s} carries {}/{} differing failure citation sets — split the classes",
            sets.len(),
            fails.len()
        );
        for t in fails {
            let c = cites(t);
            if c.is_empty() {
                // the D2 carve-out is a checked list: only orchestrate's
                // stage-fails may stay prose
                assert!(
                    t.starts_with("orchestrate."),
                    "zero-citation failure guard {t} is outside the carve-out list"
                );
                continue;
            }
            // the success siblings from the same source state are what
            // the failure guard negates (a disjunction negates the union);
            // citation sets must be equal
            let src = from_of.get(t).copied().unwrap_p();
            let siblings: Vec<&str> = to_of
                .iter()
                .filter(|(id, to)| from_of.get(*id).copied() == Some(src) && !is_fail_state(to))
                .map(|(id, _)| *id)
                .collect();
            assert!(
                !siblings.is_empty(),
                "failure transition {t} has no success sibling"
            );
            let mut want: Vec<&str> = siblings.iter().flat_map(|s| cites(s)).collect();
            want.sort();
            want.dedup();
            assert_eq!(
                c,
                cites(siblings[0]),
                "failure transition {t} must cite exactly its negated sibling's citation set"
            );
        }
    }
}

// ---- specodelic-ct5: linter.failure_shape checker (openspec/specs/linter-failure_shape/spec.md) ----
// The three rules are graph-decidable per file; these tests reuse the
// failure_terminals_emit_labeled_errors derivation (above) at single-file
// lint altitude: mute terminals, label collisions, and guard negation
// totals are lint findings (tier 2 of errors.md's enforcement_routed row).

/// A lint-clean tool file with one failure terminal that emits a labeled
/// error, guarded by the sibling's citation set — the shape every rule
/// below perturbs.
fn write_clean_failure_shape_spec(path: &std::path::Path, id: &str) {
    std::fs::write(
        path,
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE tool SHALL label its failures\"\n---\n\
             \n## Constraints\n\
             \n| id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | inv | invariant | `x` | [[{id}]] |\n\
             | x_failure | effect | `{id}.x_failure(detail)` | [[{id}]] |\n\
             \n## Model\n\
             \n### States\n\
             \n- s\n\
             - failed (emits: `[[{id}.x_failure]]`)\n\
             \n### Transitions\n\
             \n| id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | ok | s | s | [[{id}.inv]] |\n\
             | boom | s | failed | [[{id}.inv]] |\n\
             \n## Properties\n\
             \n| id | kind | derives_from | generator | predicate |\n\
             |----|------|--------------|-----------|------------|\n\
             | p_inv | unit | [[{id}.inv]] | `g()` | `x` |\n\
             | p_x | unit | [[{id}.x_failure]] | `g()` | `x` |\n"
        ),
    )
    .unwrap_p();
}

fn lint_issues(dir: &tempfile::TempDir) -> (Option<i32>, Vec<String>) {
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let issues = json["data"]["issues"]
        .as_array()
        .unwrap_p()
        .iter()
        .map(|i| i["rule_id"].as_str().unwrap_p().to_string())
        .collect();
    (out.status.code(), issues)
}

/// terminal_states_emit: a failure terminal that emits nothing is a
/// finding — the corpus's pre-add-error-contract shape, now labeled
/// (mute_terminal_rejected).
#[test]
fn lint_mute_failure_terminal_flagged() {
    let dir = tempfile::tempdir().unwrap_p();
    write_clean_failure_shape_spec(&dir.path().join("d-mute.md"), "d.mute");
    // strip the emits cell from the failure state
    let p = dir.path().join("d-mute.md");
    let text = std::fs::read_to_string(&p).unwrap_p();
    std::fs::write(
        &p,
        text.replace("- failed (emits: `[[d.mute.x_failure]]`)", "- failed"),
    )
    .unwrap_p();

    let (code, issues) = lint_issues(&dir);
    assert_eq!(code, Some(1));
    assert_eq!(
        issues,
        vec!["linter.terminal_states_emit".to_string()],
        "exactly the mute-terminal finding, nothing else: {issues:?}"
    );
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let msg = json["data"]["issues"][0]["message"].as_str().unwrap_p();
    assert!(msg.contains("failed"), "names the mute state: {msg}");
    assert!(
        msg.contains("emits"),
        "carries a remediation hint (remediation_hint_present): {msg}"
    );
}

/// error_labels_unique: two error Constraints sharing a variant head
/// collide within the file (label_collision_rejected). The dotted row id
/// makes the second emitted label's head `x_failure` again — a future
/// format change dropping the namespacing law is caught here.
#[test]
fn lint_error_label_collision_flagged() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("d-lbl.md"),
        "---\nid: d.lbl\nkind: intent\nstatement: \"THE d SHALL label its failures\"\n---\n\
         \n## Constraints\n\
         \n| id | kind | expr | traces_to |\n\
         |----|------|------|-----------|\n\
         | inv | invariant | `x` | [[d.lbl]] |\n\
         | x_failure | effect | `d.lbl.x_failure(detail)` | [[d.lbl]] |\n\
         | sub.x_failure | effect | `d.lbl.sub.x_failure(detail)` | [[d.lbl]] |\n\
         \n## Model\n\
         \n### States\n\
         \n- s\n\
         - f1 (emits: `[[d.lbl.x_failure]]`)\n\
         - f2 (emits: `[[d.lbl.sub.x_failure]]`)\n\
         \n### Transitions\n\
         \n| id | from | to | guard |\n\
         |----|------|----|-------|\n\
         | ok | s | s | [[d.lbl.inv]] |\n\
         | boom1 | s | f1 | [[d.lbl.inv]] |\n\
         | boom2 | s | f2 | [[d.lbl.inv]] |\n\
         \n## Properties\n\
         \n| id | kind | derives_from | generator | predicate |\n\
         |----|------|--------------|-----------|------------|\n\
         | p_inv | unit | [[d.lbl.inv]] | `g()` | `x` |\n\
         | p_x | unit | [[d.lbl.x_failure]] | `g()` | `x` |\n\
         | p_sub | unit | [[d.lbl.sub.x_failure]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let (code, issues) = lint_issues(&dir);
    assert_eq!(code, Some(1));
    assert!(
        issues.contains(&"linter.error_labels_unique".to_string()),
        "the collision is labeled: {issues:?}"
    );
}

/// guard_negation_total, zero-citation leg: a failure transition citing
/// nothing and off the carve-out list is a finding, never a silent pass
/// (zero_citation_flagged).
#[test]
fn lint_zero_citation_failure_guard_flagged() {
    let dir = tempfile::tempdir().unwrap_p();
    write_clean_failure_shape_spec(&dir.path().join("d-zc.md"), "d.zc");
    let p = dir.path().join("d-zc.md");
    let text = std::fs::read_to_string(&p).unwrap_p();
    std::fs::write(
        &p,
        text.replace(
            "| boom | s | failed | [[d.zc.inv]] |",
            "| boom | s | failed | `the world ends` |",
        ),
    )
    .unwrap_p();

    let (code, issues) = lint_issues(&dir);
    assert_eq!(code, Some(1));
    assert_eq!(
        issues,
        vec!["linter.guard_negation_total".to_string()],
        "exactly the zero-citation finding, nothing else: {issues:?}"
    );
}

/// guard_negation_total, carve-out leg: orchestrate's stage-fail
/// transitions stay prose-guarded — the carve-out is CHECKED membership
/// (file orchestrate + the four stage-fail transition ids), not assumed
/// (carved_out_guard_passes).
#[test]
fn lint_carved_out_stage_fail_passes() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("orchestrate.md"),
        "---\nid: orchestrate\nkind: intent\nstatement: \"THE orchestrate SHALL stage its checks\"\n---\n\
         \n## Constraints\n\
         \n| id | kind | expr | traces_to |\n\
         |----|------|------|-----------|\n\
         | inv | invariant | `x` | [[orchestrate]] |\n\
         | lint_stage_failure | effect | `orchestrate.lint_stage_failure(stage, detail)` | [[orchestrate]] |\n\
         \n## Model\n\
         \n### States\n\
         \n- stage\n\
         - lint_failed (emits: `[[orchestrate.lint_stage_failure]]`)\n\
         \n### Transitions\n\
         \n| id | from | to | guard |\n\
         |----|------|----|-------|\n\
         | lint_ok | stage | stage | [[orchestrate.inv]] |\n\
         | lint_fail | stage | lint_failed | `¬lint_ok.guard` |\n\
         \n## Properties\n\
         \n| id | kind | derives_from | generator | predicate |\n\
         |----|------|--------------|-----------|------------|\n\
         | p_inv | unit | [[orchestrate.inv]] | `g()` | `x` |\n\
         | p_lsf | unit | [[orchestrate.lint_stage_failure]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let (code, issues) = lint_issues(&dir);
    assert_eq!(code, Some(0), "carve-out membership is checked: {issues:?}");
    assert!(issues.is_empty(), "no findings: {issues:?}");
}

/// guard_negation_total, mismatch leg: a failure transition citing a set
/// that differs from its success siblings' union is a finding —
/// citation-set inequality is graph-decidable
/// (negation_set_mismatch_flagged).
#[test]
fn lint_negation_set_mismatch_flagged() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("d-mm.md"),
        "---\nid: d.mm\nkind: intent\nstatement: \"THE d SHALL negate its guards\"\n---\n\
         \n## Constraints\n\
         \n| id | kind | expr | traces_to |\n\
         |----|------|------|-----------|\n\
         | inv | invariant | `x` | [[d.mm]] |\n\
         | other | invariant | `y` | [[d.mm]] |\n\
         | x_failure | effect | `d.mm.x_failure(detail)` | [[d.mm]] |\n\
         \n## Model\n\
         \n### States\n\
         \n- s\n\
         - failed (emits: `[[d.mm.x_failure]]`)\n\
         \n### Transitions\n\
         \n| id | from | to | guard |\n\
         |----|------|----|-------|\n\
         | ok | s | s | [[d.mm.inv]] |\n\
         | boom | s | failed | [[d.mm.other]] |\n\
         \n## Properties\n\
         \n| id | kind | derives_from | generator | predicate |\n\
         |----|------|--------------|-----------|------------|\n\
         | p_inv | unit | [[d.mm.inv]] | `g()` | `x` |\n\
         | p_other | unit | [[d.mm.other]] | `g()` | `x` |\n\
         | p_x | unit | [[d.mm.x_failure]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let (code, issues) = lint_issues(&dir);
    assert_eq!(code, Some(1));
    assert_eq!(
        issues,
        vec!["linter.guard_negation_total".to_string()],
        "exactly the negation-mismatch finding, nothing else: {issues:?}"
    );
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let msg = json["data"]["issues"][0]["message"].as_str().unwrap_p();
    assert!(
        msg.contains("d.mm.inv"),
        "the finding names the expected citation set: {msg}"
    );
}

/// total_extraction (openspec/specs/graph/spec.md): a Transition's `from`/`to` cells are
/// typed reference fields (→ State) and must yield exactly one edge each.
#[test]
fn graph_extracts_from_to_state_edges() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("t.md"),
        "---\nid: t\nkind: intent\nstatement: \"THE t SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x` | [[t]] |\n\n## Model\n\n### States\n\n- `a`\n- `b`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| go | a | b | [[t.c1]] |\n| bad | a | zz | [[t.c1]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    let edges = data["edges"].as_array().unwrap_p();
    for (kind, to) in [("transitions.from", "t.a"), ("transitions.to", "t.b")] {
        assert!(
            edges
                .iter()
                .any(|e| e["kind"] == kind && e["from"] == "t.go" && e["to"] == to),
            "missing {kind} state edge: {edges:?}"
        );
    }
    // An unknown state in from/to dangles — never silently dropped.
    let dangling = data["dangling"]
        .as_array()
        .unwrap_p()
        .iter()
        .map(|d| d.as_str().unwrap_p())
        .collect::<Vec<_>>()
        .join("; ");
    assert!(
        dangling.contains("zz"),
        "unknown from/to state must dangle: {dangling}"
    );
}

/// edge_kind_matches_typing (openspec/specs/graph/spec.md): the graph never records an
/// edge the Reference Typing table wouldn't allow — a Constraint's
/// `traces_to` must resolve to an Intent, so a traces_to→Constraint row
/// surfaces as a labeled violation instead of a silent edge.
#[test]
fn graph_typing_forbidden_edge_is_reported_not_recorded() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("t.md"),
        "---\nid: t\nkind: intent\nstatement: \"THE t SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x` | [[t]] |\n| c2 | invariant | `y` | [[t.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p1 | unit | [[t.c1]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    let edges = data["edges"].as_array().unwrap_p();
    // Control: the legal derives_from edge is still recorded.
    assert!(
        edges
            .iter()
            .any(|e| e["kind"] == "properties.derives_from" && e["to"] == "t.c1"),
        "legal derives_from edge must be recorded: {edges:?}"
    );
    assert!(
        !edges
            .iter()
            .any(|e| e["kind"] == "constraints.traces_to" && e["to"] == "t.c1"),
        "typing-forbidden edge must not be recorded: {edges:?}"
    );
    let violations = data["violations"].as_array().unwrap_p();
    assert!(
        violations
            .iter()
            .any(|v| v["edge_kind"] == "constraints.traces_to" && v["to"] == "t.c1"),
        "forbidden edge must surface as a labeled violation: {violations:?}"
    );
    assert_eq!(out.status.code(), Some(1));
}

/// specodelic-huf: the Reference Typing table's **Appears on** column is
/// normative — `derives_from` appears on Property rows only. A Constraint
/// row carrying `derives_from` is out-of-format: a labeled typing
/// violation, never a recorded edge — and therefore never a member of any
/// acyclic edge set (linter-graph_shape.md's invariant is qualified to
/// the same edge set).
#[test]
fn constraint_row_derives_from_is_a_typing_violation() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("t.md"),
        "---\nid: t\nkind: intent\nstatement: \"THE t SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to | derives_from |\n|----|------|------|-----------|--------------|\n| c1 | invariant | `x` | [[t]] | [[t.c2]] |\n| c2 | invariant | `y` | [[t]] | |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| go | s1 | s1 | [[t.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p1 | unit | [[t.c1]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    let edges = data["edges"].as_array().unwrap_p();
    // Control: the legal property→constraint derives_from edge is still
    // recorded.
    assert!(
        edges
            .iter()
            .any(|e| e["kind"] == "properties.derives_from" && e["to"] == "t.c1"),
        "legal derives_from edge must be recorded: {edges:?}"
    );
    assert!(
        !edges
            .iter()
            .any(|e| e["kind"] == "constraints.derives_from"),
        "a Constraint-row derives_from must not be recorded as an edge: {edges:?}"
    );
    let violations = data["violations"].as_array().unwrap_p();
    assert!(
        violations
            .iter()
            .any(|v| v["edge_kind"] == "constraints.derives_from" && v["to"] == "t.c2"),
        "out-of-format source must surface as a labeled violation: {violations:?}"
    );
    assert_eq!(out.status.code(), Some(1));
}

/// supersedes_dag (openspec/specs/linter-graph_shape/spec.md) + total_extraction: the
/// `supersedes` column yields edges (Constraint→Constraint, Property→
/// Property), a supersedes cycle is reported rather than silently served,
/// and a cross-kind supersedes is a typing violation.
#[test]
fn graph_supersedes_edges_cycle_and_typing() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("t.md"),
        "---\nid: t\nkind: intent\nstatement: \"THE t SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to | supersedes |\n|----|------|------|-----------|------------|\n| c1 | invariant | `x` | [[t]] | [[t.c2]] |\n| c2 | invariant | `y` | [[t]] | [[t.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate | supersedes |\n|----|------|--------------|-----------|------------|------------|\n| p1 | unit | [[t.c1]] | `g()` | `x` | [[t.c1]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["graph", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let data = &json["data"];
    let edges = data["edges"].as_array().unwrap_p();
    assert!(
        edges.iter().any(|e| e["kind"] == "constraints.supersedes"
            && e["from"] == "t.c1"
            && e["to"] == "t.c2"),
        "supersedes edge must be recorded: {edges:?}"
    );
    let cycles = data["supersedes_cycles"].as_array().unwrap_p();
    assert!(
        cycles
            .iter()
            .any(|c| c.as_str().unwrap_p().contains("t.c1")
                && c.as_str().unwrap_p().contains("t.c2")),
        "supersedes cycle must be reported: {cycles:?}"
    );
    let violations = data["violations"].as_array().unwrap_p();
    assert!(
        violations
            .iter()
            .any(|v| v["edge_kind"] == "properties.supersedes"),
        "cross-kind supersedes must be a typing violation: {violations:?}"
    );
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn lint_synthetically_bad_file_fails_with_rule_name() {
    let dir = tempfile::tempdir().unwrap_p();
    let bad = dir.path().join("bad_spec.md");
    std::fs::write(
        &bad,
        "---\nid: bad_spec\nkind: intent\nstatement: \"the system should maybe work\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| a | invariant | `x` | [[bad_spec]] |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s2 | |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[bad_spec.a]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    // ears_syntax (no SHALL) + guard_required (empty guard) both fire
    assert!(stdout.contains("ears_syntax"));
    assert!(stdout.contains("guard_required"));
    // self-describing findings: rule id + semantics in the JSON payload
    assert!(stdout.contains("linter.ears_syntax"));
    assert!(stdout.contains("rule_semantics"));
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn bad_ears_finding_carries_rule_id_and_semantics() {
    // spec scenario: agent reads a finding without repo access — the
    // JSON finding names the rule id and states what the rule requires
    let dir = tempfile::tempdir().unwrap_p();
    let bad = dir.path().join("bad_spec.md");
    std::fs::write(
        &bad,
        "---\nid: bad_spec\nkind: intent\nstatement: \"the system should maybe work\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| a | invariant | `x` | [[bad_spec]] |\n\n## Model\n\n### States\n\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s2 | |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[bad_spec.a]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    let ears = json["data"]["issues"]
        .as_array()
        .unwrap_p()
        .iter()
        .find(|i| i["rule_id"] == "linter.ears_syntax")
        .unwrap_p();
    assert!(!ears["rule_semantics"].as_str().unwrap_p().is_empty());
    // the bare `rule` field was dropped in the review pass — rule_id is
    // the single naming (rule ids are stable, linter.<name>)
}

#[test]
fn human_output_shows_rule_id() {
    // spec scenario: human output shows the rule id
    let dir = tempfile::tempdir().unwrap_p();
    let bad = dir.path().join("bad_spec.md");
    std::fs::write(
        &bad,
        "---\nid: bad_spec\nkind: intent\nstatement: \"the system should maybe work\"\n---\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--human"])
        .output()
        .unwrap_p();
    assert_ne!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap_p()
            .contains("linter.ears_syntax")
    );
}

/// specodelic-7c7: model_present promises no differential — an absent
/// Model section and an empty-but-present one parse to the same empty
/// states/transitions vectors, so both must produce the identical
/// finding (label, message, exit code). The message states the
/// presence requirement and the counts only; it must not claim that
/// empty-but-present is treated differently from absent.
#[test]
fn model_present_absent_and_empty_produce_identical_finding() {
    let absent =
        "---\nid: absent_model\nkind: intent\nstatement: \"THE system SHALL exist\"\n---\n";
    // Model section present but empty: States heading with no bullets,
    // Transitions heading with a header-only table (no rows).
    let empty_present = "---\nid: empty_model\nkind: intent\nstatement: \"THE system SHALL exist\"\n---\n\n## Model\n\n### States\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n";

    let findings = |body: &str, name: &str| {
        let dir = tempfile::tempdir().unwrap_p();
        std::fs::write(dir.path().join(name), body).unwrap_p();
        let out = spk()
            .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
            .output()
            .unwrap_p();
        assert_eq!(out.status.code(), Some(1), "{name}: lint must exit 1");
        let json: serde_json::Value =
            serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
        json["data"]["issues"].as_array().unwrap_p().to_vec()
    };

    let absent_issues = findings(absent, "absent_model.md");
    let empty_issues = findings(empty_present, "empty_model.md");

    for (name, issues) in [
        ("absent", &absent_issues),
        ("empty-but-present", &empty_issues),
    ] {
        assert_eq!(
            issues.len(),
            1,
            "{name}: exactly one finding expected, got {issues:?}"
        );
        let issue = &issues[0];
        assert_eq!(issue["rule_id"], "linter.model_present");
        let msg = issue["message"].as_str().unwrap_p();
        assert!(
            msg.contains("0 states, 0 transitions"),
            "{name}: counts must still be reported: {msg}"
        );
        assert!(
            msg.contains("must exist"),
            "{name}: remediation value must be retained: {msg}"
        );
        assert!(
            !msg.contains("empty-but-present") && !msg.contains("beats absent"),
            "{name}: no differential claim allowed: {msg}"
        );
    }

    // the two cases are indistinguishable to a consumer: same message
    assert_eq!(
        absent_issues[0]["message"], empty_issues[0]["message"],
        "absent and empty-but-present must produce the identical finding"
    );
}

/// specodelic-d8c: the Reference Typing table is enforced by the linter —
/// a guard citing a non-invariant constraint exits 1 with the labeled
/// `linter.ref_kind_compatible` finding (JSON + human), and the clean
/// twin corpus exits 0.
#[test]
fn lint_ref_kind_guard_violation_fires_labeled() {
    let mk = |guard: &str| {
        let dir = tempfile::tempdir().unwrap_p();
        std::fs::write(
            dir.path().join("rk-t.md"),
            format!(
                "---\nid: rk.t\nkind: intent\nstatement: \"THE rk SHALL type\"\n---\n\
                 \n## Constraints\n\
                 \n| id | kind | expr | traces_to |\n\
                 |----|------|------|-----------|\n\
                 | inv | invariant | `x` | [[rk.t]] |\n\
                 | soft | advisory | `hint` | [[rk.t]] |\n\
                 \n## Model\n\
                 \n### States\n\
                 \n- s1\n\
                 \n### Transitions\n\
                 \n| id | from | to | guard |\n\
                 |----|------|----|-------|\n\
                 | ok | s1 | s1 | {guard} |\n\
                 \n## Properties\n\
                 \n| id | kind | derives_from | generator | predicate |\n\
                 |----|------|--------------|-----------|------------|\n\
                 | p_inv | unit | [[rk.t.inv]] | `g()` | `x` |\n\
                 | p_soft | unit | [[rk.t.soft]] | `g()` | `x` |\n"
            ),
        )
        .unwrap_p();
        dir
    };
    // Violating corpus: guard → advisory constraint.
    let dir = mk("[[rk.t.soft]]");
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(1), "typing violation exits 1");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let issues = json["data"]["issues"].as_array().unwrap_p();
    let hit = issues
        .iter()
        .find(|i| i["rule_id"] == "linter.ref_kind_compatible")
        .unwrap_or_else(|| panic!("labeled ref_kind_compatible finding: {issues:?}"));
    assert!(
        hit["message"].as_str().unwrap_p().contains("[[rk.t.soft]]"),
        "finding names the target"
    );
    assert!(
        hit["message"]
            .as_str()
            .unwrap_p()
            .contains("Reference Typing"),
        "finding carries a remediation hint naming the table"
    );
    assert!(
        !hit["rule_semantics"].as_str().unwrap_p().is_empty(),
        "finding carries the rule semantics"
    );
    let human = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--human"])
        .output()
        .unwrap_p();
    assert!(
        String::from_utf8(human.stdout)
            .unwrap_p()
            .contains("linter.ref_kind_compatible"),
        "human output shows the rule id"
    );
    // Clean twin: guard → invariant constraint exits 0.
    let clean = mk("[[rk.t.inv]]");
    let out = spk()
        .args(["lint", clean.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0), "clean twin exits 0");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    assert!(json["data"]["issues"].as_array().unwrap_p().is_empty());
}

#[test]
fn explain_lint_rules_renders_the_rule_catalog() {
    // `explain lint-rules` renders from the same table the linter emits
    // from — the rendered catalog is exactly the emittable rule id set
    let out = spk()
        .args(["explain", "lint-rules", "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0));
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    let body = json["data"]["body"].as_str().unwrap_p();
    assert!(!body.contains("{{"));
    assert!(!body.contains("shipped with the self-describing lint findings change"));
    // the rendered catalog enumerates every rule id the linter can emit
    // (review EDGE-001b) — loop over the lib's RULE_TABLE directly
    for (name, _) in specodelic::lint::RULE_TABLE {
        let id = format!("linter.{name}");
        assert!(body.contains(&id), "catalog missing rule id {id}");
    }
}

#[test]
fn new_scaffolds_a_spec_file() {
    let dir = tempfile::tempdir().unwrap_p();
    let out = spk()
        .args(["new", "demo.thing", "--file", "demo-thing.md"])
        .current_dir(dir.path())
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0));
    let content = std::fs::read_to_string(dir.path().join("demo-thing.md")).unwrap_p();
    assert!(content.contains("id: demo.thing"));
    // the scaffold carries per-layer guidance comments that teach the
    // format in place (task 4.1); closed sets render from the guide
    // constants
    assert!(content.contains("<!-- Intent layer:"));
    assert!(content.contains("<!-- kind: one of invariant | advisory | effect | extension_point"));
    assert!(content.contains("<!-- kind: one of unit | law"));
    assert!(content.contains("<!-- guard: may cite an invariant Constraint"));
    // the scaffold is lintable shape-wise: model sections present with a
    // placeholder transition, Ubiquitous EARS statement — i.e. linting a
    // valid spec containing the guidance comments yields no findings
    // (task 4.2; the linter never parses prose/comments)
    let lint = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(lint.stdout).unwrap_p();
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap_p();
    assert_eq!(json["data"]["issues"].as_array().unwrap_p().len(), 0);
    assert_eq!(lint.status.code(), Some(0));
}

#[test]
fn new_scaffold_shows_file_qualified_ref_examples() {
    // gh#3: derives_from / guard cells take file-qualified wiki-links,
    // not bare ids — the scaffold's guidance comments must show the
    // concrete self-file form rendered from the new spec's own id.
    let dir = tempfile::tempdir().unwrap_p();
    let out = spk()
        .args(["new", "demo.thing", "--file", "demo-thing.md"])
        .current_dir(dir.path())
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0));
    let content = std::fs::read_to_string(dir.path().join("demo-thing.md")).unwrap_p();
    assert!(
        content.contains("[[demo.thing."),
        "scaffold must render a file-qualified example ref from the spec's own id"
    );
    assert!(
        content.to_lowercase().contains("bare"),
        "scaffold guidance must state that bare ids / bare text do not resolve"
    );
    // Ro5 CORR-002: the placeholder guard cell must not itself demonstrate
    // the bare-id form the guidance just forbid.
    assert!(
        !content.contains("by [[id]]"),
        "scaffold must not show a bare [[id]] ref anywhere"
    );
}

#[test]
fn help_does_not_leak_flattened_struct_docs_and_labels_orchestrate() {
    // gh#6.3: the genesis CliFormat doc comment leaked above Usage.
    // gh#6.4: orchestrate was a stub — the subcommand list said so.
    // specodelic-8kk shipped it: the label must be gone, and the help
    // line must name the pipeline it drives.
    let out = spk().args(["--help"]).output().unwrap_p();
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        !text.contains("Clap-derivable"),
        "help must not leak internal struct docs"
    );
    assert!(text.contains("Specodelic — lint, compile"));
    let orch = text
        .lines()
        .find(|l| l.trim_start().starts_with("orchestrate"))
        .unwrap_p();
    assert!(
        !orch.contains("not yet implemented"),
        "orchestrate is implemented — no stub label: {orch}"
    );
    assert!(orch.contains("pipeline"), "help names the pipeline: {orch}");
}

/// specodelic-xci (RED first): an untouched scaffold (the stub statement,
/// a `scaffold_*` row id, a TODO expr) and a `true` predicate are content
/// advisories — the JSON envelope's
/// `warnings` channel names both rules and the offending rows,
/// `data.issues` stays empty, and the command exits 0. A filled-in
/// spec emits neither advisory.
#[test]
fn lint_warns_on_scaffold_placeholder_and_tautology_but_exits_zero() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("demo-thing.md"),
        "---\nid: demo.thing\nkind: intent\nstatement: \"THE system SHALL …\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| scaffold_c1 | invariant | `TODO — what must always hold` | [[demo.thing]] |\n\n## Model\n\n### States\n\n- s1\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[demo.thing.scaffold_c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p1 | unit | [[demo.thing.scaffold_c1]] | `g()` | `true` |\n",
    )
    .unwrap_p();
    // A filled-in spec beside the scaffold: it must warn about nothing.
    std::fs::write(
        dir.path().join("clean.md"),
        "---\nid: clean\nkind: intent\nstatement: \"THE clean SHALL hold\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c | invariant | `x` | [[clean]] |\n\n## Model\n\n### States\n\n- s1\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s1 | [[clean.c]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[clean.c]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args(["lint", dir.path().to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(0), "advisories never gate");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_p();
    let issues = json["data"]["issues"].as_array().unwrap_p();
    assert!(
        issues.is_empty(),
        "advisories must never ride the issues channel: {issues:?}"
    );
    let warnings: Vec<String> = json["warnings"]
        .as_array()
        .unwrap_p()
        .iter()
        .map(|w| w["message"].as_str().unwrap_or_default().to_string())
        .collect();
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("linter.placeholder_content") && w.contains("scaffold_c1")),
        "the scaffold row warns on the warnings channel: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("linter.placeholder_content")
                && (w.contains("demo.thing") || w.contains("THE system SHALL …"))),
        "the stub statement is a placeholder too: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("linter.tautological_predicate") && w.contains("p1")),
        "the true predicate warns on the warnings channel: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .all(|w| !w.contains("clean.md") || w.contains("scenario_binding_table_absent")),
        "a filled-in spec emits neither advisory (pxjn rollout hints exempt): {warnings:?}"
    );
}

// ---- specodelic-f4sx: corpus-wide resolution for a subset invocation ----

/// A lint-clean capability file. `property_from` names the constraint its
/// property derives from — the cross-file link the corpus test exercises.
fn write_capability_spec(cap: &std::path::Path, id: &str, name: &str, property_from: &str) {
    std::fs::create_dir_all(cap).unwrap_p();
    let constraint = format!("{id}.c1");
    std::fs::write(
        cap.join("spec.md"),
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"WHEN the {id} capability is linted THE {id} system SHALL resolve its references.\"\n---\n\
             \n# {id} Specification\n\
             \n## Purpose\n{name} fixture.\n\
             \n## Constraints\n\
             \n| id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `x == x` | [[{id}]] |\n\
             \n## Model\n\
             \n### States\n\
             \n- idle\n\
             \n### Transitions\n\
             \n| id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | t1 | idle | idle | [[{constraint}]] |\n\
             \n## Properties\n\
             \n| id | kind | predicate | derives_from |\n\
             |----|------|-----------|--------------|\n\
             | p1 | unit | `x == x` | [[{constraint}]] |\n\
             | p2 | unit | `x == x` | [[{property_from}]] |\n"
        ),
    )
    .unwrap_p();
}

/// Linting one capability file inside a `specs` tree resolves its
/// cross-file references against the tree — ah sync's per-capability gate
/// can pass (specodelic-f4sx; it used to report 7 total_refs findings for
/// any cross-file corpus).
#[test]
fn single_file_lint_inside_specs_tree_resolves_cross_file_refs() {
    let dir = tempfile::tempdir().unwrap_p();
    let specs = dir.path().join("corpus").join("specs");
    write_capability_spec(&specs.join("a"), "a", "Alpha", "b.c1");
    write_capability_spec(&specs.join("b"), "b", "Beta", "b.c1");
    let target = specs.join("a").join("spec.md");
    let out = spk()
        .args(["lint", target.to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    assert_eq!(
        out.status.code(),
        Some(0),
        "cross-file refs resolve against the containing corpus: {json}"
    );
    assert_eq!(json["data"]["files_linted"], 1, "findings stay scoped");
    assert_eq!(
        json["data"]["issues"].as_array().unwrap_p().len(),
        0,
        "no dangling findings inside a resolvable corpus: {json}"
    );
    let warnings = json["warnings"].to_string();
    assert!(
        warnings.contains("resolved corpus-wide"),
        "the resolution scope is named, never implicit: {warnings}"
    );
}

/// The same shape outside any `specs` tree keeps the old semantics: the
/// reference dangles because the caller never named the corpus, and the
/// hint says how to fix it (specodelic-f4sx, clarity half).
#[test]
fn single_file_lint_outside_a_specs_tree_keeps_dangling_and_names_the_scope() {
    let dir = tempfile::tempdir().unwrap_p();
    let cap = dir.path().join("a");
    write_capability_spec(&cap, "a", "Alpha", "b.c1");
    let target = cap.join("spec.md");
    let out = spk()
        .args(["lint", target.to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    assert_eq!(out.status.code(), Some(1), "a genuinely dangling ref fails");
    assert!(
        json["hints"]
            .to_string()
            .contains("lint the containing corpus tree"),
        "the scope hint names the fix: {json}"
    );
}

/// Corpus-wide expansion must never turn a real dangling reference into a
/// pass: a target defined nowhere in the tree still fails, and the
/// finding stays anchored to the requested file.
#[test]
fn single_file_lint_inside_specs_tree_still_fails_for_a_ghost_target() {
    let dir = tempfile::tempdir().unwrap_p();
    let specs = dir.path().join("specs");
    write_capability_spec(&specs.join("a"), "a", "Alpha", "a.ghost");
    let target = specs.join("a").join("spec.md");
    let out = spk()
        .args(["lint", target.to_str().unwrap_p(), "--json"])
        .output()
        .unwrap_p();
    let json: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap_p()).unwrap_p();
    assert_eq!(out.status.code(), Some(1), "a ghost target still fails");
    let issues = json["data"]["issues"].as_array().unwrap_p();
    assert!(
        issues.iter().any(|i| i["rule_id"] == "linter.total_refs"
            && i["message"].as_str().unwrap_or("").contains("ghost")),
        "the ghost is named: {json}"
    );
    assert!(
        issues
            .iter()
            .all(|i| i["file"].as_str().unwrap_or("").contains("a")),
        "findings stay scoped to the requested file: {json}"
    );
}

#[test]
fn conform_records_malformed_jsonl_refuses_before_linting() {
    // specodelic-vkxv: a --conform-records file that fails conform's
    // parse_corpus (here: a malformed JSONL line) is a labeled refusal
    // naming the records file, exit 2, BEFORE any spec is linted.
    let dir = tempfile::tempdir().unwrap_p();
    let spec = dir.path().join("spec.md");
    write_parse_fixture(&spec, "records");
    let records = dir.path().join("bad.jsonl");
    std::fs::write(&records, "{not json}\n").unwrap_p();
    let out = spk()
        .args([
            "lint",
            spec.to_str().unwrap_p(),
            "--conform-records",
            records.to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    assert_eq!(
        out.status.code(),
        Some(2),
        "the records refusal exits 2 before linting"
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("bad.jsonl"), "names the records file: {text}");
}

// ---- specodelic-hcud: the growth check (`spk lint --base`) — promised
// rows are immutable under the same ID; removal needs zero remaining
// links; growth passes ----

/// A baseline tree and a current tree, each seeded with the lint-clean
/// model-check fixture under id `f`.
fn growth_trees(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let base = dir.join("base");
    let cur = dir.join("cur");
    std::fs::create_dir_all(&base).unwrap_p();
    std::fs::create_dir_all(&cur).unwrap_p();
    write_model_check_spec(&base.join("f.md"), "f");
    write_model_check_spec(&cur.join("f.md"), "f");
    (base, cur)
}

#[test]
fn lint_base_fails_on_promised_rewording_under_the_same_id() {
    let dir = tempfile::tempdir().unwrap_p();
    let (base, cur) = growth_trees(dir.path());
    // Reword the promised constraint's expr — same id `f.c1`, new text.
    let text = std::fs::read_to_string(cur.join("f.md")).unwrap_p();
    std::fs::write(
        &cur.join("f.md"),
        text.replace("`holds` | [[f]]", "`reversed` | [[f]]"),
    )
    .unwrap_p();
    let out = spk()
        .args([
            "lint",
            cur.to_str().unwrap_p(),
            "--base",
            base.to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(stdout.contains("promised_text_immutable"), "{stdout}");
    assert!(
        stdout.contains("f.c1") && stdout.contains("f.md"),
        "both the id and the files are named: {stdout}"
    );
    assert_eq!(out.status.code(), Some(1), "rewording fails the lint");
}

#[test]
fn lint_base_fails_on_promised_removal_with_remaining_links() {
    let dir = tempfile::tempdir().unwrap_p();
    let (base, cur) = growth_trees(dir.path());
    // The baseline promises `f.gone`; the current corpus removes it but
    // another file still links [[f.gone]].
    let text = std::fs::read_to_string(base.join("f.md")).unwrap_p();
    std::fs::write(
        &base.join("f.md"),
        text.replace(
            "`holds` | [[f]] |\n",
            "`holds` | [[f]] |\n| gone | invariant | `was` | [[f]] |\n",
        ),
    )
    .unwrap_p();
    std::fs::write(
        &cur.join("g.md"),
        "---\nid: g\nkind: intent\nstatement: \"THE g SHALL depend on [[f.gone]]\"\n---\n\n\
         ## Constraints\n\n\
         | id | kind | expr | traces_to |\n\
         |----|------|------|-----------|\n\
         | c1 | invariant | `holds` | [[f.gone]] |\n\
         \n## Model\n\n\
         ### States\n\n- s1\n- s2\n\n\
         ### Transitions\n\n\
         | id | from | to | guard |\n\
         |----|------|----|-------|\n\
         | t | s1 | s2 | [[g.c1]] |\n\
         \n## Properties\n\n\
         | id | kind | derives_from | generator | predicate |\n\
         |----|------|--------------|-----------|------------|\n\
         | p | unit | [[g.c1]] | `g()` | `x` |\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "lint",
            cur.to_str().unwrap_p(),
            "--base",
            base.to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(stdout.contains("promised_removal_zero_links"), "{stdout}");
    assert!(
        stdout.contains("f.gone"),
        "the removed promise is named: {stdout}"
    );
    assert_eq!(out.status.code(), Some(1), "the removal fails the lint");
}

#[test]
fn lint_base_passes_growth_only_edits() {
    let dir = tempfile::tempdir().unwrap_p();
    let (base, cur) = growth_trees(dir.path());
    // Growth: a new file on the current side and prose added under the
    // tables — no promised id changes text and no promised id is
    // removed.
    let text = std::fs::read_to_string(cur.join("f.md")).unwrap_p();
    std::fs::write(
        &cur.join("f.md"),
        format!("{text}\nA harmless narrative sentence.\n"),
    )
    .unwrap_p();
    write_model_check_spec(&cur.join("new.md"), "new");
    let out = spk()
        .args([
            "lint",
            cur.to_str().unwrap_p(),
            "--base",
            base.to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        !stdout.contains("promised_"),
        "growth-only edits flag nothing: {stdout}"
    );
    assert_eq!(out.status.code(), Some(0), "{stdout}");
}

// ---- specodelic-uwwh: prose-only reliance warns (exit 0), structured
// links never warn ----

#[test]
fn prose_only_reliance_warns_without_failing() {
    let dir = tempfile::tempdir().unwrap_p();
    write_model_check_spec(&dir.path().join("order-cancel.md"), "order.cancel");
    write_model_check_spec(&dir.path().join("g.md"), "g");
    let readme = dir.path().join("README.md");
    std::fs::write(
        &readme,
        "# Demo\n\nThe demo depends on order.cancel for its refund promise.\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "lint",
            dir.path().to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(stdout.contains("prose_only_reliance"), "{stdout}");
    assert!(
        stdout.contains("README.md") && stdout.contains("order.cancel"),
        "both the prose location and the promise are named: {stdout}"
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "a prose-only reliance is a warning, never a failure: {stdout}"
    );
}

#[test]
fn structured_link_never_produces_the_prose_warning() {
    let dir = tempfile::tempdir().unwrap_p();
    write_model_check_spec(&dir.path().join("order-cancel.md"), "order.cancel");
    // A spec whose structured cells link [[order.cancel]] AND whose
    // narrative mentions it — the structured reliance covers the prose.
    std::fs::write(
        &dir.path().join("g.md"),
        "---\nid: g\nkind: intent\nstatement: \"THE g SHALL hold\"\n---\n\n\
         ## Constraints\n\n\
         | id | kind | expr | traces_to |\n\
         |----|------|------|-----------|\n\
         | c1 | invariant | `holds` | [[g]] and [[order.cancel]] |\n\
         \n## Model\n\n\
         ### States\n\n- s1\n- s2\n\n\
         ### Transitions\n\n\
         | id | from | to | guard |\n\
         |----|------|----|-------|\n\
         | t | s1 | s2 | [[g.c1]] |\n\
         \n## Properties\n\n\
         | id | kind | derives_from | generator | predicate |\n\
         |----|------|--------------|-----------|------------|\n\
         | p | unit | [[g.c1]] | `g()` | `x` |\n\
         \nNarrative mentions order.cancel too.\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "lint",
            dir.path().to_str().unwrap_p(),
            "--json",
        ])
        .output()
        .unwrap_p();
    let stdout = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        !stdout.contains("prose_only_reliance"),
        "a structured link silences the advisory: {stdout}"
    );
    assert_eq!(out.status.code(), Some(0), "{stdout}");
}
