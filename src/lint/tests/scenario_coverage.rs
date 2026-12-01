//! Scenario-coverage gate tests (add-scenario-coverage-gate, ticket
//! specodelic-pxjn): the three advisory rules of the scenario-bindings
//! family that ride the warnings channel — coverage, unbound hints, and
//! the saturation guard — fire on their exact breaches and NEVER land
//! in `issues`.

use super::*;

const COVERS: &str = "linter.scenario_binding_covers_constraint";
const UNBOUND: &str = "linter.scenario_binding_unbound_scenario";
const TABLE_ABSENT: &str = "linter.scenario_binding_table_absent";
const UNINFORMATIVE: &str = "linter.scenario_binding_uninformative";

/// A shape-clean corpus skeleton: N constraints (each with its own
/// deriving property), N guarded transitions over two declared states,
/// the named `#### Scenario:` headings, and the optional bindings
/// table. Every non-varied cell is clean, so each warning a case sees
/// comes from the binding under test — no accidental scaffold
/// signature.
fn spec_with(
    constraint_ids: &[&str],
    transition_ids: &[&str],
    scenario_titles: &[&str],
    bindings_table: Option<&str>,
) -> Spec {
    let mut s = String::from(
        "---\nid: cov.gate\nkind: intent\nstatement: \"WHEN the gate runs, THE cov SHALL gate.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n",
    );
    for c in constraint_ids {
        s += &format!("| {c} | invariant | `x holds` | [[cov.gate]] |\n");
    }
    s += "\n## Model\n\n### States\n\n- s1\n- s2\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n";
    for t in transition_ids {
        s += &format!("| {t} | s1 | s2 | [[cov.gate.c1]] |\n");
    }
    s += "\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n";
    for c in constraint_ids {
        s += &format!("| p_{c} | unit | [[cov.gate.{c}]] | `g()` | `x` |\n");
    }
    s += "\n## Requirements\n\n### Requirement: Gate\n\nThe system SHALL gate.\n\n";
    for title in scenario_titles {
        s += &format!("#### Scenario: {title}\n\n- **WHEN** x\n- **THEN** y\n\n");
    }
    if let Some(table) = bindings_table {
        s += "### Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n";
        s += table;
    }
    spec_at(&s, "cov-gate.md")
}

/// Every warning of `rule` the report carries, in emission order.
fn warnings_with_rule<'r>(report: &'r Report, rule: &str) -> Vec<&'r Issue> {
    report
        .warnings
        .iter()
        .filter(|w| w.rule_id == rule)
        .collect()
}

/// The three-binding fixture set this module reasons about, in one
/// corpus — the channel test's input.
fn all_fixtures() -> Vec<Spec> {
    vec![
        // states-only binding: coverage gap.
        spec_with(
            &["c1"],
            &["t1"],
            &["one"],
            Some("| one | [[cov.gate.s1]] |  | [[cov.gate.s1]] |  |\n"),
        ),
        // verifies cites the own constraint: coverage clean.
        spec_with(
            &["c1"],
            &["t1"],
            &["one"],
            Some("| one |  | [[cov.gate.t1]] |  | [[cov.gate.c1]] |\n"),
        ),
        // one row for two headings: exactly one per-scenario hint.
        spec_with(
            &["c1", "c2", "c3"],
            &["t1", "t2", "t3"],
            &["one", "two"],
            Some("| one |  |  |  | [[cov.gate.c1]] |\n"),
        ),
        // no table at all: exactly one file-level hint.
        spec_with(&["c1"], &["t1"], &["one"], None),
        // saturation: a 1-constraint file makes any verifying citation
        // saturating (>40%).
        spec_with(
            &["c1"],
            &["t1"],
            &["one"],
            Some("| one |  |  |  | [[cov.gate.c1]] |\n"),
        ),
        // saturation on-arm: the on cell cites EVERY declared transition.
        spec_with(
            &["c1", "c2", "c3"],
            &["t1", "t2"],
            &["one"],
            Some("| one |  | [[cov.gate.t1]] [[cov.gate.t2]] |  | [[cov.gate.c1]] |\n"),
        ),
    ]
}

// ---- coverage (specodelic-pxjn rule 1) -------------------------------------

/// A binding with only given/asserts states in a file that carries
/// constraints fires the coverage advisory naming the scenario.
#[test]
fn states_only_binding_fires_coverage_advisory_naming_the_scenario() {
    let spec = spec_with(
        &["c1"],
        &["t1"],
        &["one"],
        Some("| one | [[cov.gate.s1]] |  | [[cov.gate.s1]] |  |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hits = warnings_with_rule(&report, COVERS);
    assert_eq!(
        hits.len(),
        1,
        "exactly one coverage advisory for the states-only binding: {:?}",
        report.warnings
    );
    assert!(
        hits[0].message.contains("one"),
        "the advisory names the scenario slug: {}",
        hits[0].message
    );
}

/// A binding whose verifies cites ≥1 own-file constraint is clean for
/// the coverage rule (the saturation guard may still speak).
#[test]
fn verifies_citing_an_own_constraint_is_coverage_clean() {
    let spec = spec_with(
        &["c1"],
        &["t1"],
        &["one"],
        Some("| one |  | [[cov.gate.t1]] |  | [[cov.gate.c1]] |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    assert!(
        warnings_with_rule(&report, COVERS).is_empty(),
        "a real verifies citation never fires the coverage advisory: {:?}",
        report.warnings
    );
}

// ---- unbound hints (specodelic-pxjn rule 2) --------------------------------

/// A file WITH the table: two headings, one binding row → exactly one
/// per-scenario hint and no file-level hint.
#[test]
fn table_with_one_unbound_scenario_hints_once_per_scenario_never_per_file() {
    let spec = spec_with(
        &["c1", "c2", "c3"],
        &["t1", "t2", "t3"],
        &["one", "two"],
        Some("| one |  |  |  | [[cov.gate.c1]] |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hints = warnings_with_rule(&report, UNBOUND);
    assert_eq!(
        hints.len(),
        1,
        "exactly one per-scenario hint: {:?}",
        report.warnings
    );
    assert!(
        hints[0].message.contains("two"),
        "the hint names the unbound scenario slug: {}",
        hints[0].message
    );
    assert!(
        warnings_with_rule(&report, TABLE_ABSENT).is_empty(),
        "a file carrying the table never gets the file-level hint: {:?}",
        report.warnings
    );
}

/// A table-less file gets exactly ONE file-level hint — the rollout
/// meter that deliberately ends lksd's zero-findings day 0.
#[test]
fn table_less_file_gets_exactly_one_file_level_hint() {
    let spec = spec_with(&["c1"], &["t1"], &["one"], None);
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hints = warnings_with_rule(&report, TABLE_ABSENT);
    assert_eq!(
        hints.len(),
        1,
        "exactly one file-level hint for a table-less file: {:?}",
        report.warnings
    );
    assert!(
        warnings_with_rule(&report, UNBOUND).is_empty(),
        "no per-scenario hints without the table — the single file-level hint is the whole signal: {:?}",
        report.warnings
    );
}

// ---- saturation guard (specodelic-pxjn rule 3) -----------------------------

/// verifies citing MORE than 40% of the file's Constraint rows fires —
/// here a 1-constraint file makes the single citation saturating
/// (`1 * 5 > 1 * 2`).
#[test]
fn verifies_citing_more_than_forty_percent_fires_the_saturation_guard() {
    let spec = spec_with(
        &["c1"],
        &["t1"],
        &["one"],
        Some("| one |  |  |  | [[cov.gate.c1]] |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hits = warnings_with_rule(&report, UNINFORMATIVE);
    assert_eq!(
        hits.len(),
        1,
        "the saturated verifies fires exactly once: {:?}",
        report.warnings
    );
    assert!(
        hits[0].message.contains("one"),
        "the advisory names the scenario: {}",
        hits[0].message
    );
}

/// An on cell citing EVERY declared Transition of the file's Model
/// fires, even when the verifies side is proportionate.
#[test]
fn on_citing_every_transition_fires_the_saturation_guard() {
    let spec = spec_with(
        &["c1", "c2", "c3"],
        &["t1", "t2"],
        &["one"],
        Some("| one |  | [[cov.gate.t1]] [[cov.gate.t2]] |  | [[cov.gate.c1]] |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hits = warnings_with_rule(&report, UNINFORMATIVE);
    assert_eq!(
        hits.len(),
        1,
        "both arms of one row fire ONE advisory naming the scenario: {:?}",
        report.warnings
    );
    assert!(
        hits[0].message.contains("one"),
        "the advisory names the scenario: {}",
        hits[0].message
    );
}

/// 40%-or-below verifies plus a partial on cell is clean: three
/// constraints with one cited (`1 * 5 > 3 * 2` is false) and two
/// transitions with one cited.
#[test]
fn proportionate_binding_is_saturation_clean() {
    let spec = spec_with(
        &["c1", "c2", "c3"],
        &["t1", "t2"],
        &["one"],
        Some("| one |  | [[cov.gate.t1]] |  | [[cov.gate.c1]] |\n"),
    );
    let report = lint_corpus(std::slice::from_ref(&spec));
    assert!(
        warnings_with_rule(&report, UNINFORMATIVE).is_empty(),
        "a proportionate binding never fires the guard: {:?}",
        report.warnings
    );
}

/// RO5U fix test (specodelic-pxjn): the warnings-bearing stage entry
/// surfaces the rollout meter — `referential_findings` (issues-only)
/// keeps advisories out by contract, and `referential_stage` carries
/// them so the envelope path never silently drops the family's
/// warnings.
#[test]
fn referential_stage_surfaces_pxjn_warnings() {
    let spec = spec_with(&["c1"], &["t1"], &["one"], None);
    let report = referential_stage(std::slice::from_ref(&spec));
    assert!(
        report.warnings.iter().any(|w| w.rule_id == TABLE_ABSENT),
        "the stage report carries the file-level hint: {:?}",
        report.warnings
    );
    assert!(
        report
            .issues
            .iter()
            .all(|i| !i.rule_id.starts_with("linter.scenario_binding")),
        "the stage's issues stay free of advisories: {:?}",
        report.issues
    );
    assert_eq!(
        referential_findings(std::slice::from_ref(&spec)).len(),
        report.issues.len(),
        "the issues-only view is the stage report's issues, unchanged"
    );
}

// ---- channel (never issues) ------------------------------------------------

/// None of the new findings EVER lands in `issues` — the advisory
/// contract of the whole scenario-bindings family (warnings channel,
/// exit 0; the lint baseline gate reads `issues` only).
#[test]
fn scenario_coverage_findings_never_land_in_issues() {
    let report = lint_corpus(&all_fixtures());
    assert!(
        report
            .issues
            .iter()
            .all(|i| !i.rule_id.starts_with("linter.scenario_binding")),
        "no scenario-binding finding may ride the issues channel: {:?}",
        report.issues
    );
    assert_eq!(
        report.failures(),
        0,
        "advisory findings never count as failures: {:?}",
        report.issues
    );
    for rule in [COVERS, UNBOUND, TABLE_ABSENT, UNINFORMATIVE] {
        assert!(
            !warnings_with_rule(&report, rule).is_empty(),
            "the fixture set exercises every new rule on the warnings channel: {rule}"
        );
    }
}

/// The exemption list and the rule catalog cannot drift apart: each
/// bare id in `SCENARIO_COVERAGE_HINT_RULES` must resolve in
/// `RULE_TABLE`, or the exemption silently stops matching a renamed
/// rule (RO5U review Low 3, 2026-12-01).
#[test]
fn the_hint_rule_consts_resolve_in_the_rule_table() {
    for bare in SCENARIO_COVERAGE_HINT_RULES {
        assert!(
            rule_semantics(bare).is_some(),
            "hint rule `{bare}` must exist in RULE_TABLE — a rename here silently kills the exemption"
        );
        assert!(
            is_scenario_coverage_hint(&rule_id(bare)),
            "is_scenario_coverage_hint must match its own catalog entry: {bare}"
        );
    }
    assert!(!is_scenario_coverage_hint(
        "linter.scenario_binding_covers_constraint"
    ));
}
