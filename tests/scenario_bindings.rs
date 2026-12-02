//! Consumer tests for the scenario bindings layer (add-scenario-bindings,
//! ticket specodelic-lksd, specodelic.md Revision 23).
//!
//! Pins, end to end over the public API: the `### Scenario bindings`
//! table parses into binding rows whose `id` cell is the scenario slug
//! (D1), `#### Scenario:` headings record their slugs under the ONE
//! pinned canonicalization (D2 — espectacular's `slugify`, verbatim),
//! the Schema-as-data grows the sixth object and the four morphisms
//! (D6), the format doc and the code cannot drift
//! (`schema_matches_typing_table`), the two new rules fire on their
//! exact breaches and never on a table-less corpus (D5), and resolution +
//! target-kind stay `total_refs`/`ref_kind_compatible`'s beat (D3's
//! composition arm).
//!
//! Asserts that go through `serde_json::Value` for
//! fields the IR grows in this change — the assertions fail at runtime
//! today (the fields do not exist yet), which is the RED evidence, not
//! a compile failure.

#[path = "common/mod.rs"]
mod common;

use common::UnwrapPanic;
use specodelic::acset::doc::{matches_typing_table, parse_typing_table};
use specodelic::acset::schema::canonical;
use specodelic::lint::lint_corpus;
use specodelic::spec::{Spec, parse_str};

/// A minimal four-layer spec plus the Revision 23 bindings table. The
/// scenario heading's title slugifies to `renders-folded-machines`; the
/// binding rows bind it (clean row) and carry a typo'd slug (dirty row).
const WITH_BINDINGS: &str = r#"---
id: demo.view
kind: intent
statement: "WHEN a view is rendered, THE demo SHALL render folded machines."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| artifact_ok | invariant | `the artifact parses` | [[demo.view]] |
| folded_machines | invariant | `states fold to edges` | [[demo.view]] |
| foreign_row | invariant | `a row another file will cite` | [[demo.view]] |

## Model

### States

- `parsed`
- `rendered`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| render | parsed | rendered |  |

## Requirements

### Requirement: View rendering

The view SHALL render folded machines.

#### Scenario: renders folded machines

- **WHEN** the artifact parses
- **THEN** the view renders

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| renders-folded-machines | [[demo.view.parsed]] | [[demo.view.render]] | [[demo.view.rendered]] | [[demo.view.folded_machines]] |
| renders-folded-machines-typo |  | [[demo.view.render]] |  | [[demo.view.artifact_ok]] |
"#;

/// The foreign-citation variant: `verifies` cites a row that only
/// exists in ANOTHER file — the own-file rule's breach.
fn foreign_binding_corpus() -> Vec<Spec> {
    let own = r#"---
id: demo.own
kind: intent
statement: "THE own capability SHALL hold."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| own_row | invariant | `own holds` | [[demo.own]] |

## Requirements

### Requirement: Own behavior

The capability SHALL behave.

#### Scenario: behaves

- **WHEN** it runs
- **THEN** it holds

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| behaves |  |  |  | [[demo.other.foreign_row]] |
"#;
    let other = r#"---
id: demo.other
kind: intent
statement: "THE other capability SHALL hold."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| foreign_row | invariant | `foreign holds` | [[demo.other]] |
"#;
    vec![parse_str(own).unwrap_p(), parse_str(other).unwrap_p()]
}

fn bindings_json(spec: &Spec) -> serde_json::Value {
    serde_json::to_value(spec).unwrap_p()["scenario"]["bindings"].clone()
}

#[test]
fn parses_binding_rows_with_slug_ids_and_cells() {
    let spec = parse_str(WITH_BINDINGS).unwrap_p();
    let rows = bindings_json(&spec);
    assert_eq!(
        rows.as_array().map(Vec::len),
        Some(2),
        "two binding rows parse: {rows}"
    );
    let first = &rows[0];
    assert_eq!(first["id"], "renders-folded-machines");
    assert_eq!(first["cells"]["given"], "[[demo.view.parsed]]");
    assert_eq!(first["cells"]["on"], "[[demo.view.render]]");
    assert_eq!(first["cells"]["asserts"], "[[demo.view.rendered]]");
    assert_eq!(first["cells"]["verifies"], "[[demo.view.folded_machines]]");
}

#[test]
fn binding_links_carry_the_scenario_bindings_field() {
    let spec = parse_str(WITH_BINDINGS).unwrap_p();
    let fields: Vec<&str> = spec
        .links
        .iter()
        .filter(|l| l.source == "renders-folded-machines")
        .map(|l| l.field.as_str())
        .collect();
    assert!(
        fields.iter().all(|f| *f == "scenario_bindings"),
        "binding links ride the scenario_bindings field: {fields:?}"
    );
    assert_eq!(fields.len(), 4, "the clean row carries four links");
}

#[test]
fn scenario_headings_record_their_slugs() {
    let spec = parse_str(WITH_BINDINGS).unwrap_p();
    let slugs = &serde_json::to_value(&spec).unwrap_p()["scenario"]["slugs"];
    assert_eq!(
        slugs,
        &serde_json::json!(["renders-folded-machines"]),
        "the one heading's slug, under the pinned canonicalization"
    );
}

#[test]
fn slug_canonicalization_is_the_pinned_algorithm() {
    // The algorithm the format pins (specodelic.md Revision 23):
    // lowercase alphanumerics; every non-alphanumeric run → one `-`;
    // edge hyphens trimmed. Byte-for-byte espectacular's `slugify`.
    let spec = parse_str(
        "---\nid: demo.slug\nkind: intent\nstatement: \"THE demo SHALL slug.\"\n---\n\n#### Scenario: Renders  Folded---machines (v2)!\n",
    )
    .unwrap_p();
    let slugs = &serde_json::to_value(&spec).unwrap_p()["scenario"]["slugs"];
    assert_eq!(
        slugs,
        &serde_json::json!(["renders-folded-machines-v2"]),
        "runs collapse to one hyphen; punctuation drops; no edge hyphen"
    );
}

#[test]
fn table_less_file_has_no_binding_surface() {
    let spec =
        parse_str("---\nid: demo.plain\nkind: intent\nstatement: \"THE plain SHALL hold.\"\n---\n")
            .unwrap_p();
    let value = serde_json::to_value(&spec).unwrap_p();
    assert_eq!(value["scenario"]["bindings"], serde_json::json!([]));
    assert_eq!(value["scenario"]["slugs"], serde_json::json!([]));
}

#[test]
fn canonical_schema_carries_the_sixth_object_and_four_morphisms() {
    let schema = canonical();
    assert!(
        schema
            .objects
            .contains(&specodelic::acset::schema::ObjectId::new(
                "scenario_binding"
            )),
        "the closed object set grows to six under Revision 23"
    );
    for (column, target) in [
        ("given", "State"),
        ("on", "Transition"),
        ("asserts", "State"),
        ("verifies", "Constraint"),
    ] {
        assert!(
            schema.morphisms.iter().any(|m| m.column == column
                && m.source.0 == "scenario_binding"
                && m.target.0 == target),
            "typing row `{column}`: scenario_binding → {target} must exist"
        );
    }
}

#[test]
fn format_doc_and_schema_stay_in_lockstep() {
    // The RED proof that the doc leads the code: Revision 23's four
    // typing rows are already in the format corpus; canonical() does
    // not know them yet.
    let doc = parse_str(&std::fs::read_to_string("openspec/specs/specodelic/spec.md").unwrap_p())
        .unwrap_p();
    let rows = parse_typing_table(&doc.bodies.reference_typing).unwrap_p();
    match matches_typing_table(&canonical(), &rows) {
        Ok(()) => {}
        Err(errors) => panic!("doc and code drifted: {errors:?}"),
    }
}

#[test]
fn slug_rule_fires_on_a_heading_less_binding() {
    let spec = parse_str(WITH_BINDINGS).unwrap_p();
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    let hits: Vec<&str> = issues
        .iter()
        .filter(|i| i.rule_id == "linter.scenario_binding_targets_declared_scenario")
        .map(|i| i.message.as_str())
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "exactly the typo'd slug fires: {hits:?} — one file, one heading, one clean row"
    );
    assert!(
        hits[0].contains("renders-folded-machines-typo"),
        "the finding names the offending binding row"
    );
}

#[test]
fn slug_rule_fires_once_on_an_ambiguous_slug() {
    let spec = parse_str(
        r#"---
id: demo.amb
kind: intent
statement: "THE amb SHALL bind."
---

## Requirements

### Requirement: First

The system SHALL do first things.

#### Scenario: renders folded machines

- **WHEN** a
- **THEN** b

### Requirement: Second

The system SHALL do second things.

#### Scenario: renders folded machines

- **WHEN** c
- **THEN** d

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| renders-folded-machines |  |  |  |  |
"#,
    )
    .unwrap_p();
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    let hits = issues
        .iter()
        .filter(|i| i.rule_id == "linter.scenario_binding_targets_declared_scenario")
        .count();
    assert_eq!(
        hits, 1,
        "two headings sharing one slug fire ONE finding naming both — never a silent double-bind"
    );
}

#[test]
fn own_file_rule_fires_on_a_foreign_frame() {
    let specs = foreign_binding_corpus();
    let issues = lint_corpus(&specs).issues;
    let own_file: Vec<&str> = issues
        .iter()
        .filter(|i| i.rule_id == "linter.scenario_binding_refs_own_file")
        .map(|i| i.message.as_str())
        .collect();
    assert_eq!(
        own_file.len(),
        1,
        "exactly the foreign citation fires: {own_file:?}"
    );
    assert!(
        own_file[0].contains("demo.other.foreign_row"),
        "the finding names the foreign target"
    );
}

#[test]
fn dangling_and_wrong_kind_stay_the_generic_rules_beat() {
    // D3's composition arm: a binding cell citing an ABSENT row is
    // total_refs' finding and never the own-file rule's (nothing
    // resolved anywhere); a wrong-KIND own row is ref_kind_compatible's.
    let spec = parse_str(
        r#"---
id: demo.comp
kind: intent
statement: "THE comp SHALL compose."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| effect_row | effect | `an output` | [[demo.comp]] |

## Model

### States

- `s1`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| t1 | s1 | s1 |  |

## Requirements

### Requirement: Compose

The system SHALL compose.

#### Scenario: composes

- **WHEN** x
- **THEN** y

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| composes | [[demo.comp.absent_row]] | [[demo.comp.s1]] |  | [[demo.comp.effect_row]] |
"#,
    )
    .unwrap_p();
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    let rule = |name: &str| issues.iter().filter(|i| i.rule_id == name).count();
    assert_eq!(
        rule("linter.total_refs"),
        1,
        "the absent row is total_refs' beat"
    );
    assert_eq!(
        rule("linter.scenario_binding_refs_own_file"),
        0,
        "a target that resolves NOWHERE is never an own-file breach"
    );
    assert_eq!(
        rule("linter.ref_kind_compatible"),
        1,
        "verifies citing an effect Constraint is the typing table's beat"
    );
    assert_eq!(
        rule("linter.scenario_binding_refs_own_file"),
        0,
        "typing never double-reports as a file-scope breach"
    );
}

#[test]
fn an_all_empty_binding_row_is_not_a_reachability_island() {
    // D4 (add-scenario-bindings): binding rows join no reachability
    // path and are never scanned for anchoring — an all-empty row
    // (the legal draft state) must not hard-fail single_root_reachable.
    let spec = parse_str(
        r#"---
id: demo.island
kind: intent
statement: "THE island SHALL bind"
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| c1 | invariant | `x` | [[demo.island]] |

## Model

### States

- `s1`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| t1 | s1 | s1 | [[demo.island.c1]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| p1 | unit | [[demo.island.c1]] | `g()` | `x` |

## Requirements

### Requirement: Draft

The system SHALL draft.

#### Scenario: drafts

- **WHEN** x
- **THEN** y

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| drafts |  |  |  |  |
"#,
    )
    .unwrap_p();
    let report = lint_corpus(std::slice::from_ref(&spec));
    assert!(
        report
            .issues
            .iter()
            .all(|i| i.rule_id != "linter.single_root_reachable"),
        "an all-empty binding row is a draft claim, not an orphaned island: {:?}",
        report.issues
    );
}

#[test]
fn an_ambiguous_slug_finding_names_the_colliding_headings() {
    // The change spec pins "naming the binding row and both headings":
    // the finding must carry the raw heading texts, not just a count.
    let spec = parse_str(
        r#"---
id: demo.ambig
kind: intent
statement: "THE ambig SHALL bind"
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| c1 | invariant | `x` | [[demo.ambig]] |

## Model

### States

- `s1`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| t1 | s1 | s1 | [[demo.ambig.c1]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| p1 | unit | [[demo.ambig.c1]] | `g()` | `x` |

## Requirements

### Requirement: Draft

The system SHALL draft.

#### Scenario: renders folded

- **WHEN** x
- **THEN** y

#### Scenario: renders, folded!

- **WHEN** x
- **THEN** y

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| renders-folded |  |  |  |  |
"#,
    )
    .unwrap_p();
    let report = lint_corpus(std::slice::from_ref(&spec));
    let hits: Vec<_> = report
        .issues
        .iter()
        .filter(|i| i.rule_id == "linter.scenario_binding_targets_declared_scenario")
        .collect();
    assert_eq!(hits.len(), 1, "one finding for the double-bind");
    assert!(
        hits[0].message.contains("renders folded") && hits[0].message.contains("renders, folded!"),
        "the finding must name both colliding headings: {}",
        hits[0].message
    );
}

#[test]
fn row_shape_rule_fires_on_an_undeclared_column() {
    // Revision 24 declared `status` as a binding base field; `kind`
    // stays undeclared (a binding row carries no kind of its own),
    // so it remains the undeclared-column exemplar.
    let spec = parse_str(
        r#"---
id: demo.shape
kind: intent
statement: "THE shape SHALL hold."
---

## Requirements

### Requirement: Shaped

The system SHALL be shaped.

#### Scenario: shaped

- **WHEN** x
- **THEN** y

### Scenario bindings

| id | given | on | asserts | verifies | kind |
|----|-------|----|---------|----------|------|
| shaped |  |  |  |  | draft |
"#,
    )
    .unwrap_p();
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    assert!(
        issues
            .iter()
            .any(|i| i.rule_id == "linter.row_shape_closed" && i.message.contains("`kind`")),
        "an undeclared binding column fires row_shape_closed: {issues:?}"
    );
}

#[test]
fn table_less_corpus_produces_zero_binding_findings() {
    // D5: the labeled binding rules walk lazily — the corpus's
    // table-less files produce zero scenario-binding ISSUES. pxjn adds
    // the rollout meter: exactly ONE file-level advisory hint per
    // table-less file on the warnings channel (never an issue, exit 0).
    let specs = vec![
        parse_str("---\nid: demo.plain1\nkind: intent\nstatement: \"THE p1 SHALL hold.\"\n---\n")
            .unwrap_p(),
        parse_str("---\nid: demo.plain2\nkind: intent\nstatement: \"THE p2 SHALL hold.\"\n---\n")
            .unwrap_p(),
    ];
    let report = lint_corpus(&specs);
    let issues = &report.issues;
    assert!(
        !issues
            .iter()
            .any(|i| i.rule_id.starts_with("linter.scenario_binding")),
        "table-less files produce zero binding issues: {issues:?}"
    );
    let hints: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.rule_id == "linter.scenario_binding_table_absent")
        .collect();
    assert_eq!(
        hints.len(),
        specs.len(),
        "exactly one file-level hint per table-less file: {:?}",
        report.warnings
    );
    assert!(
        report
            .warnings
            .iter()
            .all(|w| w.rule_id == "linter.scenario_binding_table_absent"),
        "no per-scenario or coverage advisories without the table: {:?}",
        report.warnings
    );
}

/// The bindings table is recognized by its own heading, never by its
/// parent — the h2 spelling (a trailing `## Scenario bindings`
/// section) parses the same rows, because an h3 under `##
/// Requirements` collides with openspec's requirement parser
/// (specodelic-wlkt.2).
#[test]
fn an_h2_placed_bindings_table_parses_the_same_rows() {
    let text = "---\nid: demo.h2\nkind: intent\nstatement: \"THE demo SHALL hold.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x holds` | [[demo.h2]] |\n\n## Requirements\n\n#### Scenario: Renders folded machines\n\n- **WHEN** the machine renders\n- **THEN** it folds\n\n## Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n| renders-folded-machines | | | | [[demo.h2.c1]] |\n";
    let spec = parse_str(text).unwrap_p();
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    let rows = serde_json::to_value(&spec).unwrap_p()["scenario"]["bindings"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        rows.len(),
        1,
        "the h2 table parses as binding rows: {rows:?}"
    );
    assert!(
        issues
            .iter()
            .all(|i| i.rule_id != "linter.scenario_binding_targets_declared_scenario"),
        "the slug matches the heading; no slug finding: {issues:?}"
    );
}

/// Revision 24's status-vocabulary corpus: three Constraint rows (a
/// single-citation binding stays proportionate: `1 * 5 > 3 * 2` is
/// false), one declared scenario, and the binding rows passed in —
/// the `status` cell second, per the Revision 24 column order.
fn status_corpus(rows: &str) -> Vec<Spec> {
    let text = format!(
        "---\nid: demo.voc\nkind: intent\nstatement: \"THE demo SHALL hold.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x holds` | [[demo.voc]] |\n| c2 | invariant | `y holds` | [[demo.voc]] |\n| c3 | invariant | `z holds` | [[demo.voc]] |\n\n## Model\n\n### States\n\n- `held`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| hold | held | held | `x` |\n\n## Requirements\n\n### Requirement: Holds\n\nThe system SHALL hold.\n\n#### Scenario: Renders folded machines\n\n- **WHEN** the machine renders\n- **THEN** it folds\n\n#### Scenario: Folds the artifact\n\n- **WHEN** the artifact parses\n- **THEN** it folds\n\n### Scenario bindings\n\n| id | status | given | on | asserts | verifies |\n|----|--------|-------|----|---------|----------|\n{rows}"
    );
    vec![parse_str(&text).unwrap_p()]
}

/// Revision 24 (specodelic-ebdg): `status` is a declared base field
/// of the binding row shape — `id`, `status`, then the four typed
/// reference columns. The cell must land in `Row::cells` (the
/// scenario card's `grade` reads it there), never dropped like the
/// header-less sixth cell the corpus once jammed in.
#[test]
fn a_status_cell_parses_into_the_row_cells() {
    let text = "---\nid: demo.st\nkind: intent\nstatement: \"THE demo SHALL hold.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x holds` | [[demo.st]] |\n\n## Requirements\n\n#### Scenario: Renders folded machines\n\n- **WHEN** the machine renders\n- **THEN** it folds\n\n## Scenario bindings\n\n| id | status | given | on | asserts | verifies |\n|----|--------|-------|----|---------|----------|\n| renders-folded-machines | confirmed | | | | [[demo.st.c1]] |\n";
    let spec = parse_str(text).unwrap_p();
    let rows = serde_json::to_value(&spec).unwrap_p()["scenario"]["bindings"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        rows.len(),
        1,
        "the six-column table parses as a binding row: {rows:?}"
    );
    assert_eq!(
        rows[0]["cells"]["status"], "confirmed",
        "the status cell lands in the row's cells, keyed by header: {rows:?}"
    );
    let issues = lint_corpus(std::slice::from_ref(&spec)).issues;
    assert!(
        issues
            .iter()
            .all(|i| i.rule_id != "linter.row_shape_closed"),
        "the declared status column passes the row shape: {issues:?}"
    );
}

/// A value outside the closed vocabulary {draft, confirmed} is a
/// labeled finding naming the file, the binding row, and the value —
/// a typo'd status would otherwise silently downgrade the scenario
/// card's confidence tier (specodelic-ebdg).
#[test]
fn status_rule_fires_on_a_value_outside_the_vocabulary() {
    let corpus = status_corpus("| renders-folded-machines | confrimed | | | | [[demo.voc.c1]] |\n");
    let report = lint_corpus(&corpus);
    let hits: Vec<_> = report
        .issues
        .iter()
        .filter(|i| i.rule_id == "linter.scenario_binding_status_closed")
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "exactly one labeled finding for the typo'd status: {:?}",
        report.issues
    );
    let message = &hits[0].message;
    assert!(
        message.contains("confrimed"),
        "the finding names the offending value: {message}"
    );
    assert!(
        message.contains("renders-folded-machines"),
        "the finding names the binding row: {message}"
    );
}

/// Both vocabulary values pass — and the declared column produces no
/// `row_shape_closed` finding (the allowed set grew with the format).
#[test]
fn closed_statuses_pass() {
    let corpus = status_corpus(
        "| renders-folded-machines | draft | | | | [[demo.voc.c1]] |\n| folds-the-artifact | confirmed | | | | [[demo.voc.c2]] |\n",
    );
    let report = lint_corpus(&corpus);
    assert!(
        report
            .issues
            .iter()
            .all(|i| i.rule_id != "linter.scenario_binding_status_closed"),
        "draft and confirmed are the closed vocabulary: {:?}",
        report.issues
    );
    assert!(
        report
            .issues
            .iter()
            .all(|i| i.rule_id != "linter.row_shape_closed"),
        "the declared status column passes the row shape: {:?}",
        report.issues
    );
}

/// The absent cell is `draft` — a binding row with no status at all
/// (every Revision 23 table) parses and lints without a status
/// finding.
#[test]
fn an_absent_status_passes_as_draft() {
    let corpus = status_corpus("| renders-folded-machines |  | | | | [[demo.voc.c1]] |\n");
    let report = lint_corpus(&corpus);
    assert!(
        report
            .issues
            .iter()
            .all(|i| i.rule_id != "linter.scenario_binding_status_closed"),
        "absent is draft; no status finding: {:?}",
        report.issues
    );
}
