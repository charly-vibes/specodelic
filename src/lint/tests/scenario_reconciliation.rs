//! Conform-reconciliation tests (add-conform-reconciliation, ticket
//! specodelic-vkxv): the `linter-scenario_reconciliation` checker's
//! three advisory rules — divergence (evidence ⊄ claim), orphan records
//! (the exact-match join), and missing bindings (evidence without a
//! claim) — fire on their exact breaches, are SKIPPED entirely when the
//! lint run carries no records, and NEVER land in `issues`.

use super::super::conform_records_request;
use super::super::rules::lint_scenario_reconciliation;
use super::*;
use crate::conform::{ScenarioTrace, TraceStep};

const DIVERGENCE: &str = "linter.scenario_reconciliation_divergence";
const ORPHAN: &str = "linter.scenario_reconciliation_orphan_record";
const MISSING: &str = "linter.scenario_reconciliation_missing_binding";

/// A shape-clean corpus skeleton (same scaffold discipline as
/// scenario_coverage's): N constraints (each with its own deriving
/// property), N guarded transitions over two declared states, the named
/// `#### Scenario:` headings, and the optional bindings table. Every
/// non-varied cell is clean, so each warning a case sees comes from the
/// record under test — no accidental scaffold signature.
fn spec_with(
    intent_id: &str,
    constraint_ids: &[&str],
    transition_ids: &[&str],
    scenario_titles: &[&str],
    bindings_table: Option<&str>,
) -> Spec {
    let owner = intent_id.split('.').next_back().unwrap_or(intent_id);
    let mut s = format!(
        "---\nid: {intent_id}\nkind: intent\nstatement: \"WHEN the gate runs, THE {owner} SHALL gate.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n",
    );
    for c in constraint_ids {
        s += &format!("| {c} | invariant | `x holds` | [[{intent_id}]] |\n");
    }
    s += "\n## Model\n\n### States\n\n- s1\n- s2\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n";
    for t in transition_ids {
        s += &format!("| {t} | s1 | s2 | [[{intent_id}.c1]] |\n");
    }
    s += "\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n";
    for c in constraint_ids {
        s += &format!("| p_{c} | unit | [[{intent_id}.{c}]] | `g()` | `x` |\n");
    }
    s += "\n## Requirements\n\n### Requirement: Gate\n\nThe system SHALL gate.\n\n";
    for title in scenario_titles {
        s += &format!("#### Scenario: {title}\n\n- **WHEN** x\n- **THEN** y\n\n");
    }
    if let Some(table) = bindings_table {
        s += "### Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n";
        s += table;
    }
    spec_at(&s, &format!("{}.md", intent_id.replace('.', "-")))
}

/// Every warning of `rule` the report carries, in emission order.
fn warnings_with_rule<'r>(report: &'r Report, rule: &str) -> Vec<&'r Issue> {
    report
        .warnings
        .iter()
        .filter(|w| w.rule_id == rule)
        .collect()
}

/// A minimal conform record: id + the ordered actions, no observations
/// or setup — the fields the reconciliation actually reads.
fn record(id: &str, actions: &[&str]) -> ScenarioTrace {
    ScenarioTrace {
        id: id.to_string(),
        setup: Default::default(),
        trace: actions
            .iter()
            .map(|a| TraceStep {
                action: (*a).to_string(),
                observations: Default::default(),
            })
            .collect(),
        expect: None,
    }
}

/// Drive the reconciliation checker alone (never the whole corpus pass,
/// whose pxjn hints would only add noise to these assertions).
fn reconcile(specs: &[Spec], records: &[ScenarioTrace]) -> Report {
    let mut report = Report::default();
    lint_scenario_reconciliation(specs, records, &mut report);
    report
}

/// A bound scenario: slug `one`, binding row `one` whose on cell cites
/// exactly `t1`, against a model declaring `t1` and `t2`.
fn bound_spec(intent_id: &str) -> Spec {
    spec_with(
        intent_id,
        &["c1", "c2", "c3"],
        &["t1", "t2"],
        &["one"],
        Some(&format!(
            "| one |  | [[{intent_id}.t1]] |  | [[{intent_id}.c1]] |\n"
        )),
    )
}

// ---- divergence (evidence ⊄ claim) ------------------------------------------

/// A record exercising a transition absent from the binding's on-set
/// fires exactly one divergence advisory naming the scenario, the
/// binding row id, AND the conform record.
#[test]
fn trace_touching_a_transition_off_the_on_set_fires_divergence_naming_all_three() {
    let spec = bound_spec("rec.a");
    let report = reconcile(std::slice::from_ref(&spec), &[record("one", &["t1", "t2"])]);
    let hits = warnings_with_rule(&report, DIVERGENCE);
    assert_eq!(
        hits.len(),
        1,
        "exactly one divergence advisory for the uncovered transition: {:?}",
        report.warnings
    );
    let m = &hits[0].message;
    assert!(m.contains("scenario `one`"), "names the scenario: {m}");
    assert!(
        m.contains("binding row `one`"),
        "names the binding row id: {m}"
    );
    assert!(
        m.contains("conform record `one`"),
        "names the conform record: {m}"
    );
    assert!(m.contains("`t2`"), "names the uncovered transition: {m}");
    assert!(
        warnings_with_rule(&report, ORPHAN).is_empty()
            && warnings_with_rule(&report, MISSING).is_empty(),
        "a joined, covered-except-t2 record fires divergence only: {:?}",
        report.warnings
    );
}

/// A slug with no binding row AND no conform record exercising it —
/// only the scenario-bindings family's unbound hint may speak; the
/// reconciliation family stays silent (missing_binding needs a record).
#[test]
fn the_claims_hint_alone_never_fires_it() {
    let spec = spec_with("rec.a", &["c1", "c2", "c3"], &["t1"], &["one"], None);
    let family = reconcile(std::slice::from_ref(&spec), &[]);
    assert!(
        warnings_with_rule(&family, MISSING).is_empty()
            && warnings_with_rule(&family, DIVERGENCE).is_empty()
            && warnings_with_rule(&family, ORPHAN).is_empty(),
        "no record, no reconciliation finding: {:?}",
        family.warnings
    );
    // The full lint run's claims-side hint speaks; it never drags the
    // reconciliation family with it.
    let full = lint_corpus(std::slice::from_ref(&spec));
    assert!(
        !warnings_with_rule(&full, "linter.scenario_binding_table_absent").is_empty(),
        "the claims-side hint does speak: {:?}",
        full.warnings
    );
    assert!(
        warnings_with_rule(&full, MISSING).is_empty(),
        "the hint alone never fires missing_binding: {:?}",
        full.warnings
    );
}

/// Evidence within the on-set — the subset join, or a record whose
/// trace exercises nothing — is the clean reconciliation: no finding.
#[test]
fn evidence_within_the_on_set_is_clean() {
    let spec = bound_spec("rec.a");
    let report = reconcile(std::slice::from_ref(&spec), &[record("one", &["t1"])]);
    assert!(
        report.warnings.is_empty(),
        "evidence ⊆ claim is clean: {:?}",
        report.warnings
    );
    let report = reconcile(std::slice::from_ref(&spec), &[record("one", &[])]);
    assert!(
        report.warnings.is_empty(),
        "an empty trace exercises nothing and is clean: {:?}",
        report.warnings
    );
}

// ---- orphan records (the exact-match join) ----------------------------------

/// A record whose id equals no declared slug is an orphan advisory
/// naming the id — never a divergence or a missing-binding finding.
#[test]
fn record_matching_no_declared_slug_is_an_orphan_naming_the_id() {
    let spec = bound_spec("rec.a");
    let report = reconcile(
        std::slice::from_ref(&spec),
        &[record("ghost-slug", &["t1"])],
    );
    let hits = warnings_with_rule(&report, ORPHAN);
    assert_eq!(
        hits.len(),
        1,
        "exactly one orphan advisory: {:?}",
        report.warnings
    );
    assert!(
        hits[0].message.contains("ghost-slug"),
        "the orphan names the record id: {}",
        hits[0].message
    );
    assert!(
        warnings_with_rule(&report, DIVERGENCE).is_empty()
            && warnings_with_rule(&report, MISSING).is_empty(),
        "an orphan joins nothing, so no other rule may speak for it: {:?}",
        report.warnings
    );
}

/// Exact match is PINNED (spec-audit GAP-1): a prefix, a suffix, and a
/// case off-by-one slug are all orphans — never fuzzy-matched into the
/// declared `one`.
#[test]
fn near_miss_slugs_are_orphans_never_matches() {
    let spec = bound_spec("rec.a");
    let records = vec![
        record("on", &["t1"]),   // prefix
        record("ones", &["t1"]), // suffix
        record("One", &["t1"]),  // case
    ];
    let report = reconcile(std::slice::from_ref(&spec), &records);
    let hits = warnings_with_rule(&report, ORPHAN);
    assert_eq!(
        hits.len(),
        3,
        "every near-miss is an orphan, never a match: {:?}",
        report.warnings
    );
    assert!(
        warnings_with_rule(&report, DIVERGENCE).is_empty()
            && warnings_with_rule(&report, MISSING).is_empty(),
        "near-misses join nothing: {:?}",
        report.warnings
    );
}

/// The join is corpus-wide: a record joins the file that DECLARES its
/// slug, whatever else was linted alongside it.
#[test]
fn a_record_joins_the_file_that_declares_its_slug() {
    let a = bound_spec("rec.a");
    let b = spec_with("rec.b", &["c1", "c2", "c3"], &["t1", "t2"], &["two"], None);
    let report = reconcile(&[a, b], &[record("one", &["t1"])]);
    assert!(
        report.warnings.is_empty(),
        "a record joining another file's slug is not an orphan and its covered trace is clean: {:?}",
        report.warnings
    );
}

// ---- missing bindings (evidence without a claim) ----------------------------

/// A slug with records but no binding row fires the missing-binding
/// advisory attributed to the owning file, naming both ledgers (the
/// record and the file's bindings table).
#[test]
fn evidence_without_a_binding_row_fires_missing_binding_naming_both_ledgers() {
    let a = bound_spec("rec.a");
    let b = spec_with("rec.b", &["c1", "c2", "c3"], &["t1", "t2"], &["two"], None);
    let report = reconcile(&[a, b], &[record("two", &["t1"])]);
    let hits = warnings_with_rule(&report, MISSING);
    assert_eq!(
        hits.len(),
        1,
        "exactly one missing-binding advisory: {:?}",
        report.warnings
    );
    assert!(
        hits[0].file.contains("rec-b.md"),
        "attributed to the file that declares the slug: {}",
        hits[0].file
    );
    let m = &hits[0].message;
    assert!(
        m.contains("conform record `two`"),
        "names the records ledger: {m}"
    );
    assert!(
        m.contains("`### Scenario bindings`"),
        "names the bindings ledger: {m}"
    );
}

// ---- skip-when-absent (pinned acceptance) -----------------------------------

/// No records ⇒ the checker is skipped entirely: zero findings, zero
/// warnings from this rule — never fabricated. The carrier the
/// `--conform-records` CLI arm installs is empty by default, so the
/// plain `lint_corpus` gate never runs the reconciliation, and the
/// records-taking engine skips on `None` while firing on `Some` —
/// absence of records is the ONLY reason for silence.
#[test]
fn no_records_means_the_checker_is_skipped_never_fabricated() {
    assert!(
        conform_records_request().is_none(),
        "the --conform-records carrier defaults to absent"
    );
    // A file whose binding on-set covers nothing: any record would
    // diverge — so zero reconciliation warnings here is the skip, not
    // cleanliness.
    let spec = spec_with(
        "rec.a",
        &["c1", "c2", "c3"],
        &["t1", "t2"],
        &["one"],
        Some("| one |  |  |  | [[rec.a.c1]] |\n"),
    );
    let records = vec![record("one", &["t1", "t2"])];
    let report = lint_corpus(std::slice::from_ref(&spec));
    for rule in [DIVERGENCE, ORPHAN, MISSING] {
        assert!(
            warnings_with_rule(&report, rule).is_empty(),
            "no records ⇒ no {rule} findings: {:?}",
            report.warnings
        );
    }
    let report = super::super::lint_corpus_records(std::slice::from_ref(&spec), None);
    for rule in [DIVERGENCE, ORPHAN, MISSING] {
        assert!(
            warnings_with_rule(&report, rule).is_empty(),
            "records=None skips the checker: {:?}",
            report.warnings
        );
    }
    let report =
        super::super::lint_corpus_records(std::slice::from_ref(&spec), Some(records.as_slice()));
    assert_eq!(
        warnings_with_rule(&report, DIVERGENCE).len(),
        1,
        "the same corpus WITH records fires: {:?}",
        report.warnings
    );
}

// ---- channel (never issues) -------------------------------------------------

/// None of the reconciliation findings EVER lands in `issues` — the
/// advisory contract (warnings channel, exit 0; the lint baseline gate
/// reads `issues` only). The fixture set exercises all three rules on
/// the warnings channel.
#[test]
fn reconciliation_findings_never_land_in_issues() {
    let a = bound_spec("rec.a");
    let b = spec_with("rec.b", &["c1", "c2", "c3"], &["t1", "t2"], &["two"], None);
    let specs = [a, b];
    let records = vec![
        record("one", &["t1", "t2"]),  // divergence: t2 off the on-set
        record("two", &["t1"]),        // missing binding
        record("ghost-slug", &["t1"]), // orphan
    ];
    let report = reconcile(&specs, &records);
    assert!(
        report
            .issues
            .iter()
            .all(|i| !i.rule_id.starts_with("linter.scenario_reconciliation")),
        "no reconciliation finding may ride the issues channel: {:?}",
        report.issues
    );
    assert_eq!(
        report.failures(),
        0,
        "advisory findings never count as failures: {:?}",
        report.issues
    );
    assert_eq!(warnings_with_rule(&report, DIVERGENCE).len(), 1);
    assert_eq!(warnings_with_rule(&report, MISSING).len(), 1);
    assert_eq!(warnings_with_rule(&report, ORPHAN).len(), 1);
}
