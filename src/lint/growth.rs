//! The growth check (specodelic-hcud) — promised rows are immutable
//! under the same ID.
//!
//! Purpose: mechanize the spec-ulation growth/breakage distinction as a
//! callable seam over a (baseline, current) corpus pair — the same
//! read-only (prior, current) shape the revision-pair seam consumes for
//! one file and merge's check consumes for trees (`spk lint --base
//! <dir>` supplies the baseline). Responsibilities: index the baseline's
//! promised ids, flag any id still defined in the current corpus whose
//! mechanical definition text changed under the same ID (rewording is
//! breakage — a new ID is how text changes), and flag any promised id
//! deleted while a structured reference to it remains in the current
//! corpus (removal strands its consumers). New rows are growth and never
//! flagged; removal with zero remaining links is growth. Rationale: the
//! comparison is byte equality over [`Spec::definition_texts`] — the
//! structured definition, never prose, never a meaning judgement.

use std::collections::BTreeMap;

use super::Issue;
use crate::spec::Spec;

/// The promise ledger of one corpus: qualified id → (mechanical
/// definition text, file that defines it). The file is the display path
/// when the spec was parsed from one, `<unknown>` otherwise.
fn promised_index(specs: &[Spec]) -> BTreeMap<String, (String, String)> {
    let mut index = BTreeMap::new();
    for spec in specs {
        let file = display_path(spec);
        for (id, text) in spec.definition_texts() {
            index.insert(id, (text, file.clone()));
        }
    }
    index
}

/// The display path of a current-corpus spec (the anchor a finding
/// names).
fn display_path(spec: &Spec) -> String {
    spec.path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "<unknown>".into())
}

/// Does a structured link in `spec` still reach `id`? A link targets the
/// id itself or a member of its family (`id.member` — the family dies
/// with the deleted definition, e.g. a row link into a deleted intent's
/// rows).
fn links_to<'a>(spec: &'a Spec, id: &str) -> Vec<&'a str> {
    let family_prefix = format!("{id}.");
    spec.links
        .iter()
        .filter(|l| l.target == id || l.target.starts_with(&family_prefix))
        .map(|l| l.target.as_str())
        .collect()
}

/// The growth check's findings over (baseline, current): lint MUST fail
/// on text-change-under-same-ID for a promised row and on deletion of a
/// promised row while links to its ID remain; growth-only edits pass.
pub fn growth_findings(base: &[Spec], current: &[Spec]) -> Vec<Issue> {
    let promised = promised_index(base);
    let current_defs = promised_index(current);
    let mut findings = Vec::new();

    // (a) A promised id that still exists cannot have changed its text.
    for (id, (base_text, base_file)) in &promised {
        if let Some((cur_text, cur_file)) = current_defs.get(id)
            && cur_text != base_text
        {
            findings.push(Issue::new(
                "promised_text_immutable",
                cur_file.clone(),
                format!(
                    "promised id {id} (defined in {base_file}) changed its definition \
                     text under the same ID in {cur_file} — once a row is promised, \
                     its text cannot change: rewording must mint a new ID (growth \
                     check; mechanical text comparison, no meaning judgement)"
                ),
            ));
        }
    }

    // (b) A promised id removed while references to it remain.
    for (id, (_base_text, base_file)) in &promised {
        if current_defs.contains_key(id) {
            continue; // still defined — rule (a)'s beat
        }
        for spec in current {
            let remaining = links_to(spec, id);
            if remaining.is_empty() {
                continue;
            }
            findings.push(Issue::new(
                "promised_removal_zero_links",
                display_path(spec),
                format!(
                    "promised id {id} (defined in {base_file}) was removed, but {} \
                     reference(s) to it remain in {}: [[{}]] — removal requires zero \
                     remaining links to the ID (growth check)",
                    remaining.len(),
                    display_path(spec),
                    remaining.join("]], [[")
                ),
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use crate::test_panic::UnwrapPanic;

    use super::*;

    /// A lint-clean fixture shape: constraint c1, transition t, property
    /// p. `prose` is appended after the tables (never parsed).
    fn spec_text(id: &str, expr: &str, prose: &str) -> String {
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE {id} SHALL hold\"\n---\n\n\
             ## Constraints\n\n\
             | id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `{expr}` | [[{id}]] |\n\
             \n## Model\n\n\
             ### States\n\n- s1\n- s2\n\n\
             ### Transitions\n\n\
             | id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | t | s1 | s2 | [[{id}.c1]] |\n\
             \n## Properties\n\n\
             | id | kind | derives_from | generator | predicate |\n\
             |----|------|--------------|-----------|------------|\n\
             | p | unit | [[{id}.c1]] | `g()` | `x` |\n\
             {prose}"
        )
    }

    fn parse(path: &str, text: &str) -> Spec {
        let mut spec = crate::spec::parse_str(text).unwrap_p();
        spec.path = Some(std::path::PathBuf::from(path));
        spec
    }

    /// Rule (a): rewording a promised row's text under the same ID fails;
    /// the finding names the id and both files.
    #[test]
    fn rewording_a_promised_row_under_the_same_id_fails() {
        let base = vec![parse("base/f.md", &spec_text("f", "holds", ""))];
        let current = vec![parse("cur/f.md", &spec_text("f", "reversed", ""))];
        let findings = growth_findings(&base, &current);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].rule_id, "linter.promised_text_immutable");
        assert_eq!(findings[0].file, "cur/f.md");
        assert!(
            findings[0].message.contains("f.c1") && findings[0].message.contains("base/f.md"),
            "both sides are named: {}",
            findings[0].message
        );
    }

    /// Rule (a) covers the intent's own promise (statement/kind) too.
    #[test]
    fn reversing_the_intent_statement_under_the_same_id_fails() {
        let base = vec![parse("base/f.md", &spec_text("f", "holds", ""))];
        let current = vec![parse(
            "cur/f.md",
            &spec_text("f", "holds", "").replace(
                "statement: \"THE f SHALL hold\"",
                "statement: \"THE f SHALL never hold\"",
            ),
        )];
        let findings = growth_findings(&base, &current);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].rule_id, "linter.promised_text_immutable");
        assert!(
            findings[0].message.contains("id f ("),
            "the intent id is named: {}",
            findings[0].message
        );
    }

    /// Rule (b): deleting a promised row while a structured link to it
    /// remains fails, naming both sides. The baseline defines `f.gone`
    /// (the promise); the current corpus drops the row while another
    /// file still links [[f.gone]].
    #[test]
    fn deleting_a_promised_row_with_remaining_links_fails() {
        let base_text = format!(
            "{}| gone | invariant | `was` | [[f]] |\n",
            spec_text("f", "holds", "")
        );
        let base = vec![parse("base/f.md", &base_text)];
        let consumer = "---\nid: g\nkind: intent\nstatement: \"THE g SHALL depend on [[f.gone]]\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `holds` | [[f.gone]] |\n\n## Model\n\n### States\n\n- s1\n- s2\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s2 | [[g.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[g.c1]] | `g()` | `x` |\n";
        let current = vec![
            parse("cur/f.md", &spec_text("f", "holds", "")),
            parse("cur/g.md", consumer),
        ];
        let findings = growth_findings(&base, &current);
        assert!(
            findings
                .iter()
                .any(|f| f.rule_id == "linter.promised_removal_zero_links"
                    && f.message.contains("f.gone")
                    && f.message.contains("cur/g.md")
                    && f.message.contains("base/f.md")),
            "deletion with remaining links is named on both sides: {findings:?}"
        );
    }

    /// Growth-only edits pass: prose-only rewording (never a definition)
    /// and a consumer that dropped its link before its promise went away
    /// produce no findings.
    #[test]
    fn growth_only_edits_pass() {
        let base = vec![parse("base/f.md", &spec_text("f", "holds", ""))];
        // New row c2 (growth) + prose rewording (not a definition) + the
        // consumer dropping its link before the promise is removed.
        let consumer = "---\nid: g\nkind: intent\nstatement: \"THE g SHALL stand alone\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `holds` | [[g]] |\n\n## Model\n\n### States\n\n- s1\n- s2\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s2 | [[g.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[g.c1]] | `g()` | `x` |\n";
        let current = vec![
            parse(
                "cur/f.md",
                &spec_text(
                    "f",
                    "holds",
                    "\nProse rewording: the promise reads differently now.\n",
                ),
            ),
            parse("cur/g.md", consumer),
        ];
        let findings = growth_findings(&base, &current);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// Deleting a whole promised file (intent + rows) with zero remaining
    /// links is growth, not breakage.
    #[test]
    fn deletion_with_zero_remaining_links_passes() {
        let base = vec![parse("base/f.md", &spec_text("f", "holds", ""))];
        let current = vec![parse(
            "cur/g.md",
            "---\nid: g\nkind: intent\nstatement: \"THE g SHALL stand alone\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `holds` | [[g]] |\n\n## Model\n\n### States\n\n- s1\n- s2\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|----|-------|\n| t | s1 | s2 | [[g.c1]] |\n\n## Properties\n\n| id | kind | derives_from | generator | predicate |\n|----|------|--------------|-----------|------------|\n| p | unit | [[g.c1]] | `g()` | `x` |\n",
        )];
        let findings = growth_findings(&base, &current);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// A new id on the current side is growth and never flagged, even
    /// when the baseline is empty.
    #[test]
    fn new_rows_are_growth() {
        let findings = growth_findings(&[], &[parse("cur/f.md", &spec_text("f", "holds", ""))]);
        assert!(findings.is_empty(), "{findings:?}");
    }
}
