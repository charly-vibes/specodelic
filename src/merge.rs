//! The pre-merge semantic check (`openspec/specs/merge/spec.md`).
//!
//! Purpose: detect what a textually clean 3-way merge cannot see — id
//! collisions minted independently on two branches, and renames left
//! dangling by references the other branch minted — BEFORE the merge is
//! reported complete. Responsibilities: index the ids each tree defines,
//! flag new-id collisions against the common ancestor
//! (`no_new_id_collision`), record per-branch blast radii as queries over
//! each branch's own [[graph]] artifact (never a local re-walk —
//! `graph_reused_not_rederived`), flag the rename-replay case
//! (`rename_replayed_onto_foreign_edits`, flag only — the replay itself
//! is `rename.md`'s mechanism, `spk rename`), and re-run the linters over
//! the would-be merged tree before any `merged` verdict
//! (`post_merge_relint_required`). The per-branch touched set is
//! ROW-level (specodelic-ruev): an id counts as touched only when its
//! mechanical definition text ([`Spec::definition_texts`]) diverged from
//! the ancestor's — a harmless prose edit to a file containing promises
//! touches nothing, so a finding is shaped only by rows that actually
//! changed. Rationale: the tool never runs git
//! and never writes — the caller supplies base/current/incoming as
//! (relative path, text) sets, so the check is read-only by construction
//! and a flagged merge leaves every tree byte-identical.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Serialize;

use crate::acset;
use crate::lint;
use crate::spec::{Spec, parse_str};

/// One semantic finding the textual merge cannot see.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// `id_collision` | `rename_replay` | `blast_radius_intersection` |
    /// `textual_conflict` | `relint_failure` | `unparsable`
    pub kind: String,
    /// Description naming the ids and files involved.
    pub message: String,
}

/// The merge check's verdict over the two branch tips.
#[derive(Debug, Clone, Serialize)]
pub struct MergeReport {
    /// `merged` (no findings), `needs_review` (blast radii intersected or
    /// a rename replay is owed), or `failed` (collision, textual
    /// conflict, unparsable input, or the merged tree fails the linters).
    pub verdict: String,
    pub findings: Vec<Finding>,
    pub branch_files: usize,
    pub incoming_files: usize,
}

/// One branch tip: parsed specs plus the id index. Paths are relative
/// within the tree so the three trees are comparable.
struct Tip {
    specs: Vec<Spec>,
    /// id (intent id, or `intent.row` for rows) -> (rel path, raw text).
    ids: BTreeMap<String, (String, String)>,
    /// id -> the mechanical definition text ([`Spec::definition_texts`])
    /// — the ROW-level comparison unit (specodelic-ruev). A whole-file
    /// text compare flags every id in a file for a harmless prose edit;
    /// the definition text changes only when the row itself changed.
    defs: BTreeMap<String, String>,
    /// rel path -> raw text (parsed files only participate in edits).
    texts: BTreeMap<String, String>,
    /// rel paths that failed to parse, with the error.
    broken: Vec<(String, String)>,
}

fn load_tip(files: &[(String, String)]) -> Tip {
    let mut tip = Tip {
        specs: vec![],
        ids: BTreeMap::new(),
        defs: BTreeMap::new(),
        texts: BTreeMap::new(),
        broken: vec![],
    };
    for (rel, raw) in files {
        match parse_str(raw) {
            Ok(mut s) => {
                s.path = Some(PathBuf::from(rel));
                for id in s.defined_ids() {
                    let qualified = if id == s.intent.id {
                        id
                    } else {
                        format!("{}.{}", s.intent.id, id)
                    };
                    tip.ids.insert(qualified, (rel.clone(), raw.clone()));
                }
                for (id, text) in s.definition_texts() {
                    tip.defs.insert(id, text);
                }
                tip.specs.push(s);
            }
            Err(e) => tip.broken.push((rel.clone(), e.to_string())),
        }
        tip.texts.insert(rel.clone(), raw.clone());
    }
    tip
}

/// Ids this branch changed relative to the ancestor AT ROW LEVEL — the
/// `touched` set (`blast_radii_recorded_pre_merge` records these per
/// branch). An id is touched when its definition text
/// ([`Spec::definition_texts`]) differs from the ancestor's, or when it
/// is new on this branch; a harmless prose edit to a file containing
/// promises touches nothing, so it can never shape a blast radius
/// (specodelic-ruev: findings name only rows that actually changed).
fn touched_ids(tip: &Tip, base: &Tip) -> Vec<String> {
    let mut touched = vec![];
    for (id, def) in &tip.defs {
        if base.defs.get(id).map(String::as_str) != Some(def.as_str()) {
            touched.push(id.clone());
        }
    }
    // Deletions are touches too: an id the ancestor defined that this
    // branch no longer defines. Its dependents (fan-in) belong in the
    // blast radius exactly as if the definition had been edited.
    for id in base.ids.keys() {
        if !tip.ids.contains_key(id) {
            touched.push(id.clone());
        }
    }
    touched
}

/// The blast radius of touching `touched`: the mixed transitive closure
/// over the branch's OWN graph artifact (`graph::build` — the reachability
/// query is a graph query, never a fresh markdown walk). Task 4.5: the
/// walk IS `acset::query::blast_radius` now — the mixed closure the
/// parity property pinned — and the private adjacency maps are gone
/// (CORR-003 closed, `single_traversal_primitive`). A touched id the
/// branch no longer defines is a deletion touch: it contributes itself
/// (no tip edges reference or leave it — a reference to it dangles and
/// dangles are not edges), so it is seeded directly and excluded from
/// the query's seed set (`seeds_exist`).
fn blast_radius(tip: &Tip, touched: &[String]) -> BTreeSet<String> {
    let instance = acset::instance::Instance::from_specs(&tip.specs);
    let (_deleted, existing): (Vec<&str>, Vec<&str>) = touched
        .iter()
        .map(String::as_str)
        .partition(|id| instance.index_of(id).is_none());
    let mut affected: BTreeSet<String> = touched.iter().cloned().collect();
    let reached = acset::query::blast_radius(&instance, &existing, &instance.morphism_names())
        .expect("touched ids are filtered to instance nodes");
    affected.extend(reached);
    affected
}

/// Run the merge check. `base`, `a` (current), `b` (incoming) are
/// (relative path, text) sets. Read-only: nothing is ever written.
pub fn run(
    base: &[(String, String)],
    a: &[(String, String)],
    b: &[(String, String)],
) -> MergeReport {
    let tip_base = load_tip(base);
    let tip_a = load_tip(a);
    let tip_b = load_tip(b);
    let mut findings: Vec<Finding> = vec![];

    for (label, tip) in [("A", &tip_a), ("B", &tip_b)] {
        for (path, err) in &tip.broken {
            findings.push(Finding {
                kind: "unparsable".into(),
                message: format!("branch {label}: {path} does not parse: {err}"),
            });
        }
    }

    collision_findings(&tip_base, &tip_a, &tip_b, &mut findings);
    let contested = textual_conflict_findings(a, b, &tip_base, &mut findings);
    blast_radius_findings(&tip_a, &tip_b, &tip_base, &mut findings);
    rename_replay_findings(&tip_base, &tip_a, &tip_b, &mut findings);
    let merged = union_tree(a, b, &tip_base, &mut findings);
    relint_findings(&merged, &contested, &mut findings);

    let verdict = if findings.iter().any(|f| {
        matches!(
            f.kind.as_str(),
            "id_collision" | "relint_failure" | "unparsable" | "textual_conflict"
        )
    }) {
        "failed"
    } else if findings.is_empty() {
        "merged"
    } else {
        "needs_review"
    };

    MergeReport {
        verdict: verdict.to_string(),
        findings,
        branch_files: tip_a.specs.len(),
        incoming_files: tip_b.specs.len(),
    }
}

/// no_new_id_collision: an id defined on both tips is a collision
/// unless the common ancestor defined it and at most one branch
/// changed its definition (both-changed-differently is the same
/// independent-mint hazard at the content level).
fn collision_findings(tip_base: &Tip, tip_a: &Tip, tip_b: &Tip, findings: &mut Vec<Finding>) {
    for (id, (a_path, _)) in &tip_a.ids {
        let Some((b_path, _)) = tip_b.ids.get(id) else {
            continue;
        };
        // Row-level, like the touched set (specodelic-ruev): a definition
        // diverged from the ancestor, never a file's prose.
        let base_def = tip_base.defs.get(id);
        let newly_minted = base_def.is_none();
        let both_edited = matches!(
            (base_def, tip_a.defs.get(id), tip_b.defs.get(id)),
            (Some(base), Some(a), Some(b)) if a != base && b != base
        );
        if newly_minted || both_edited {
            let why = if newly_minted {
                "minted independently on both branches"
            } else if tip_a.defs.get(id) == tip_b.defs.get(id) {
                "edited on both branches to identical definitions"
            } else {
                "edited on both branches with different definitions"
            };
            findings.push(Finding {
                kind: "id_collision".into(),
                message: format!(
                    "id {id} is {why} — branch A: {a_path}, branch B: {b_path}; \
                     an id minted (or divergently edited) by both branches is a \
                     collision, not a merge"
                ),
            });
        }
    }
}

/// Textual conflicts: git marks these; surfaced for completeness.
/// Covers both-edited (base present, both tips changed the file away
/// from it) AND add/add (no base entry, both tips created the file)
/// with differing text — computed over the RAW trees, not the parsed
/// tips, so a broken side cannot dodge the flag either. Returns the
/// contested paths: the union tree still picks a side for them, but
/// the pick is unobservable because the relint skips contested paths
/// (specodelic-1izc — otherwise the finding set inherits the pick and
/// flips with the argument order).
fn textual_conflict_findings(
    a: &[(String, String)],
    b: &[(String, String)],
    tip_base: &Tip,
    findings: &mut Vec<Finding>,
) -> BTreeSet<String> {
    let mut contested = BTreeSet::new();
    for (path, a_text) in a {
        let Some((_, b_text)) = b.iter().find(|(p, _)| p == path) else {
            continue;
        };
        if a_text == b_text {
            continue; // agreeing content is not a conflict in any shape
        }
        let base_text = tip_base.texts.get(path.as_str());
        let add_add = base_text.is_none();
        let both_edited = matches!(base_text, Some(base) if base != a_text && base != b_text);
        if (add_add || both_edited) && contested.insert(path.clone()) {
            // insert-then-check: a path repeated within one tree slice
            // (the input contract is a set) still yields one flag —
            // specodelic-1izc fix-review M1.
            let why = if add_add {
                "was created on both branches with different content"
            } else {
                "was edited on both branches"
            };
            findings.push(Finding {
                kind: "textual_conflict".into(),
                message: format!(
                    "{path} {why} — git will mark this conflict; resolve it, \
                     then re-run the check"
                ),
            });
        }
    }
    contested
}

/// blast_radii_recorded_pre_merge + intersection → needs_review.
fn blast_radius_findings(tip_a: &Tip, tip_b: &Tip, tip_base: &Tip, findings: &mut Vec<Finding>) {
    let touched_a = touched_ids(tip_a, tip_base);
    let touched_b = touched_ids(tip_b, tip_base);
    let radius_a = blast_radius(tip_a, &touched_a);
    let radius_b = blast_radius(tip_b, &touched_b);
    let intersect: Vec<String> = radius_a.intersection(&radius_b).cloned().collect();
    if !intersect.is_empty() {
        findings.push(Finding {
            kind: "blast_radius_intersection".into(),
            message: format!(
                "the branches' blast radii intersect at {} — the union needs \
                 human review even where the file diffs don't overlap",
                intersect.join(", ")
            ),
        });
    }
}

/// rename_replayed_onto_foreign_edits (flag only; the replay
/// mechanism is rename.md's own `spk rename`, never a fresh rewrite).
fn rename_replay_findings(tip_base: &Tip, tip_a: &Tip, tip_b: &Tip, findings: &mut Vec<Finding>) {
    for (renamed, other, label) in [(tip_a, tip_b, "A"), (tip_b, tip_a, "B")] {
        // Ids the ancestor defined that this branch renamed away.
        let renamed_away: Vec<&String> = tip_base
            .ids
            .keys()
            .filter(|id| !renamed.ids.contains_key(*id))
            .collect();
        if renamed_away.is_empty() {
            continue;
        }
        for spec in &other.specs {
            for link in &spec.links {
                for old in &renamed_away {
                    let t = &link.target;
                    if t.as_str() == old.as_str() || t.starts_with(&format!("{old}.")) {
                        let file = spec
                            .path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "<unknown>".into());
                        findings.push(Finding {
                            kind: "rename_replay".into(),
                            message: format!(
                                "branch {label} removed {old} (a rename or a deletion), but branch {}'s files still reference [[{t}]] in {file} — if the removal was a rename, replay it onto that reference (specodelic rename); if a deletion, drop the stale reference",
                                if label == "A" { "B" } else { "A" }
                            ),
                        });
                    }
                }
            }
        }
    }
}

/// post_merge_relint_required's union tree: a branch's deletion wins
/// when the other branch left the file untouched; an edit beats an
/// untouched counterpart; edited-on-one-side + deleted-on-the-other is
/// a modify/delete conflict (git marks it too) — the edited version
/// stays in the merged tree for the relint and the conflict is flagged
/// so the verdict can never be a false clean `merged`.
/// For content-contested paths (both-edited or add/add with differing
/// text, flagged by textual_conflict_findings) the positional pick
/// below is deliberately unobservable: the relint skips those paths,
/// so neither order's finding set can inherit the choice.
fn union_tree(
    a: &[(String, String)],
    b: &[(String, String)],
    tip_base: &Tip,
    findings: &mut Vec<Finding>,
) -> BTreeMap<String, String> {
    let mut merged: BTreeMap<String, String> = BTreeMap::new();
    for (rel, text) in a {
        merged.insert(rel.clone(), text.clone());
    }
    for (rel, text) in b {
        match a.iter().find(|(p, _)| p == rel) {
            None => {
                // Not in A: either B-only (take it) or deleted by A (a
                // delete wins unless B changed the file away from base).
                let unchanged_in_b =
                    tip_base.texts.get(rel).map(String::as_str) == Some(text.as_str());
                if !tip_base.texts.contains_key(rel) || !unchanged_in_b {
                    merged.insert(rel.clone(), text.clone());
                }
            }
            Some((_, a_text)) => {
                // A has it: keep A's version only if A actually edited it;
                // if A left it untouched, B's edit (if any) survives.
                let a_untouched =
                    tip_base.texts.get(rel).map(String::as_str) == Some(a_text.as_str());
                if a_untouched {
                    merged.insert(rel.clone(), text.clone());
                }
            }
        }
    }
    // Symmetric deletion handling: every base file missing from one tip
    // is a deletion by that branch. When the other branch edited it, the
    // modify/delete conflict is flagged (the edited version stays so the
    // relint sees the tree the merge would actually produce); when the
    // other branch left it untouched, the deletion wins.
    for rel in tip_base.texts.keys() {
        let in_a = a.iter().any(|(p, _)| p == rel);
        let in_b = b.iter().any(|(p, _)| p == rel);
        if in_a && in_b {
            continue; // present on both sides — no deletion involved
        }
        let (edited_tip, deleted_tip) = if in_a { ("A", "B") } else { ("B", "A") };
        let edited = if edited_tip == "A" {
            a.iter()
                .find(|(p, _)| p == rel)
                .map(|(_, t)| t.as_str())
                .is_some_and(|t| tip_base.texts.get(rel).map(String::as_str) != Some(t))
        } else {
            b.iter().find(|(p, _)| p == rel).is_some_and(|(_, t)| {
                tip_base.texts.get(rel).map(String::as_str) != Some(t.as_str())
            })
        };
        if edited {
            findings.push(Finding {
                kind: "textual_conflict".into(),
                message: format!(
                    "{rel} was edited on branch {edited_tip} but deleted on branch \
                     {deleted_tip} — modify/delete conflict; git will mark it — \
                     resolve it, then re-run the check"
                ),
            });
        } else {
            merged.remove(rel);
        }
    }
    merged
}

/// The merged tree must re-lint clean (linter.referential_integrity via
/// zero dangling + full corpus lint) before merge is reported passed.
fn relint_findings(
    merged: &BTreeMap<String, String>,
    contested: &BTreeSet<String>,
    findings: &mut Vec<Finding>,
) {
    let mut details: Vec<String> = vec![];
    let mut merged_specs: Vec<Spec> = vec![];
    for (rel, text) in merged {
        if contested.contains(rel) {
            // Contested content: neither side's text is the merge
            // outcome, so relinting the picked side would let the
            // union tree's silent choice shape the finding set
            // (specodelic-1izc). The textual_conflict flag already
            // fails the verdict; resolution is human work.
            continue;
        }
        match parse_str(text) {
            Ok(mut s) => {
                s.path = Some(PathBuf::from(rel));
                merged_specs.push(s);
            }
            Err(e) => details.push(format!("{rel}: merged tree does not parse: {e}")),
        }
    }
    if details.is_empty() && !merged_specs.is_empty() {
        let report = lint::lint_corpus(&merged_specs);
        for issue in &report.issues {
            details.push(format!(
                "merged tree fails {}: {}",
                issue.rule_id, issue.message
            ));
        }
        let g = crate::graph::build(&merged_specs);
        for d in &g.dangling {
            details.push(format!("dangling reference in merged tree: {d}"));
        }
    }
    for d in &details {
        findings.push(Finding {
            kind: "relint_failure".into(),
            message: d.clone(),
        });
    }
}

#[cfg(test)]
mod blast_radius_parity {
    //! Parity for the closure migration (tasks 4.3–4.5): the pre-migration
    //! walk here is the authority `acset::query::blast_radius` must match —
    //! the property decides the DEFINITION of blast radius before the walk
    //! is retired (design.md decision 2).

    use std::collections::BTreeMap;

    use crate::acset::instance::Instance;
    use crate::acset::query;
    use crate::spec::parse_str;

    use super::Tip;

    /// Build a tip the way `load_tip` does, without touching the disk.
    fn tip_of(files: &[(&str, &str)]) -> Tip {
        let mut tip = Tip {
            specs: vec![],
            ids: BTreeMap::new(),
            defs: BTreeMap::new(),
            texts: BTreeMap::new(),
            broken: vec![],
        };
        for (rel, raw) in files {
            match parse_str(raw) {
                Ok(mut s) => {
                    s.path = Some(std::path::PathBuf::from(rel));
                    for id in s.defined_ids() {
                        let qualified = if id == s.intent.id {
                            id
                        } else {
                            format!("{}.{}", s.intent.id, id)
                        };
                        tip.ids
                            .insert(qualified, (rel.to_string(), raw.to_string()));
                    }
                    for (id, text) in s.definition_texts() {
                        tip.defs.insert(id, text);
                    }
                    tip.specs.push(s);
                }
                Err(e) => tip.broken.push(((*rel).to_string(), e.to_string())),
            }
            tip.texts.insert((*rel).to_string(), (*raw).to_string());
        }
        tip
    }

    /// A dependent's own forward reach joins the blast radius: touching
    /// the observed effect row `a.x` pulls in `a.r1` (its dependent) AND
    /// `a.r1`'s own traces_to target `b` — reachable only by following a
    /// forward edge FROM a node first reached BACKWARD.
    const OBSERVER_A: &str = r#"---
id: a
kind: intent
statement: "observes the shared effect and traces to b"
---

## Constraints

| id | kind | expr | traces_to | observes |
|----|------|------|-----------|----------|
| r1 | invariant | `true` | [[b]] | [[a.x]] |
| x | effect | `true` |  |  |
"#;

    #[test]
    fn dependents_forward_reach_joins_the_radius() {
        let tip = tip_of(&[
            ("a.md", OBSERVER_A),
            ("b.md", "---\nid: b\nkind: intent\nstatement: \"target\"\n"),
        ]);
        let touched = vec!["a.x".to_string()];
        let expected = super::blast_radius(&tip, &touched);
        let instance = Instance::from_specs(&tip.specs);
        let all = instance.morphism_names();
        let queried = query::blast_radius(&instance, &["a.x"], &all).expect("seed exists");
        assert_eq!(
            queried, expected,
            "the query-derived blast radius must reproduce the pre-migration walk"
        );
    }
}

#[cfg(test)]
mod textual_conflict_dedup {
    //! specodelic-1izc fix-review M1: the raw-tree conflict scan must
    //! flag a contested path exactly once even when a caller's tree
    //! slice repeats the path (the documented input is a SET of
    //! (path, text); the old parsed-tip walk deduped implicitly, the
    //! raw walk must dedup explicitly).

    use crate::merge::run;

    #[test]
    fn duplicate_path_in_tree_flags_textual_conflict_once() {
        let p = "demo-x.md".to_string();
        let x = "branch a text".to_string();
        let y = "branch b text".to_string();
        let rep = run(
            &[],
            &[(p.clone(), x.clone()), (p.clone(), x)],
            &[(p.clone(), y)],
        );
        let flagged = rep
            .findings
            .iter()
            .filter(|f| f.kind == "textual_conflict" && f.message.contains(p.as_str()))
            .count();
        assert_eq!(
            flagged, 1,
            "one contested path, one flag: {:?}",
            rep.findings
        );
    }
}

#[cfg(test)]
mod row_level_diff {
    //! specodelic-ruev: merge diffs ROWS, not files. A whole-file text
    //! compare counts every id in an edited file as touched, so a
    //! harmless prose edit to a file containing promises yielded the
    //! same needs_review flood (or collision flood) as a real break.
    //! The definition text ([`Spec::definition_texts`]) is the
    //! comparison unit: findings may only be shaped by rows that
    //! actually changed.

    use crate::merge::run;

    /// The lint-clean fixture shape (mirrors tests/merge_flow.rs's
    /// `clean_spec`): constraint c1, transition t, property p — the
    /// relint over the merged tree must stay clean so the assertions
    /// see only the finding kinds under test.
    fn spec_text(id: &str, statement: &str, expr: &str) -> String {
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"{statement}\"\n---\n\n\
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
             | p | unit | [[{id}.c1]] | `g()` | `x` |\n"
        )
    }

    /// A spec whose constraint c2 traces to `target`, with its own
    /// deriving property (coverage).
    fn referring_spec(id: &str, target: &str) -> String {
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE {id} SHALL reference [[{target}]]\"\n---\n\n\
             ## Constraints\n\n\
             | id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `holds` | [[{id}]] |\n\
             | c2 | invariant | `reaches` | [[{target}]] |\n\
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
             | p2 | unit | [[{id}.c2]] | `g2()` | `y` |\n"
        )
    }

    /// A harmless prose edit to a file containing promises touches no
    /// row: the branch's touched set is empty, so the other branch's
    /// edits to a file linking that promise produce no finding at all.
    /// (The file-level compare flagged every id in f.md as touched and
    /// intersected with B's new row's blast radius — needs_review for a
    /// prose edit.)
    #[test]
    fn harmless_prose_edit_to_file_with_promises_produces_no_finding() {
        let base = vec![
            (
                "f.md".to_string(),
                spec_text("f", "THE f SHALL hold", "holds"),
            ),
            (
                "g.md".to_string(),
                spec_text("g", "THE g SHALL hold", "holds"),
            ),
        ];
        let a = vec![
            (
                "f.md".to_string(),
                format!(
                    "{}\nA harmless narrative sentence that no row carries.\n",
                    spec_text("f", "THE f SHALL hold", "holds")
                ),
            ),
            (
                "g.md".to_string(),
                spec_text("g", "THE g SHALL hold", "holds"),
            ),
        ];
        let b = vec![
            (
                "f.md".to_string(),
                spec_text("f", "THE f SHALL hold", "holds"),
            ),
            ("g.md".to_string(), referring_spec("g", "f")),
        ];
        let rep = run(&base, &a, &b);
        assert!(
            rep.findings.is_empty(),
            "a harmless prose edit must not flag anything: {:?}",
            rep.findings
        );
        assert_eq!(rep.verdict, "merged", "{:?}", rep.findings);
    }

    /// Prose-only edits on DIFFERENT files touch no rows: both branches'
    /// touched sets are empty, so no blast radius can intersect and no
    /// collision can fire. (The file-level compare flagged every id in
    /// the edited file and, through the blast radius, the ids of every
    /// file the other branch's files referenced.)
    #[test]
    fn prose_only_edits_neither_collide_nor_review() {
        let base = vec![
            (
                "f.md".to_string(),
                spec_text("f", "THE f SHALL hold", "holds"),
            ),
            ("g.md".to_string(), referring_spec("g", "f")),
        ];
        let a = vec![
            (
                "f.md".to_string(),
                format!(
                    "{}\nBranch A's narrative.\n",
                    spec_text("f", "THE f SHALL hold", "holds")
                ),
            ),
            ("g.md".to_string(), referring_spec("g", "f")),
        ];
        let b = vec![
            (
                "f.md".to_string(),
                spec_text("f", "THE f SHALL hold", "holds"),
            ),
            (
                "g.md".to_string(),
                format!(
                    "{}\nBranch B's different narrative.\n",
                    referring_spec("g", "f")
                ),
            ),
        ];
        let rep = run(&base, &a, &b);
        assert!(
            rep.findings.is_empty(),
            "prose-only edits on both branches flag nothing: {:?}",
            rep.findings
        );
        assert_eq!(rep.verdict, "merged");
    }

    /// One branch rewords a row, the other only edits prose in the same
    /// file: the file-level compare flagged every id in the file as a
    /// both-edited collision; the row-level compare flags none. The
    /// both-edited FILE is still a textual conflict (git marks it too —
    /// that check is computed over the raw trees and stays).
    #[test]
    fn one_sided_row_edit_plus_other_branch_prose_edit_is_not_a_collision() {
        let base = vec![(
            "f.md".to_string(),
            spec_text("f", "THE f SHALL hold", "holds"),
        )];
        let a = vec![(
            "f.md".to_string(),
            spec_text("f", "THE f SHALL hold", "reversed"),
        )];
        let b = vec![(
            "f.md".to_string(),
            format!(
                "{}\nBranch B's narrative.\n",
                spec_text("f", "THE f SHALL hold", "holds")
            ),
        )];
        let rep = run(&base, &a, &b);
        assert!(
            !rep.findings.iter().any(|f| f.kind == "id_collision"),
            "a row edit on one side and prose on the other is no collision: {:?}",
            rep.findings
        );
        assert!(
            rep.findings.iter().any(|f| f.kind == "textual_conflict"),
            "a both-edited file is still a textual conflict: {:?}",
            rep.findings
        );
    }

    /// A real both-branches row rewording is still a collision, and the
    /// finding names the changed ROW id only — not the file's other ids.
    #[test]
    fn row_reworded_on_both_branches_names_only_that_row() {
        let base = vec![(
            "f.md".to_string(),
            spec_text("f", "THE f SHALL hold", "holds"),
        )];
        let a = vec![(
            "f.md".to_string(),
            spec_text("f", "THE f SHALL hold", "a's version"),
        )];
        let b = vec![(
            "f.md".to_string(),
            spec_text("f", "THE f SHALL hold", "b's version"),
        )];
        let rep = run(&base, &a, &b);
        let collisions: Vec<&str> = rep
            .findings
            .iter()
            .filter(|f| f.kind == "id_collision")
            .map(|f| f.message.as_str())
            .collect();
        assert_eq!(
            collisions.len(),
            1,
            "only the reworded row collides: {:?}",
            rep.findings
        );
        assert!(
            collisions[0].contains("f.c1"),
            "the finding names the changed row: {:?}",
            collisions
        );
        assert!(
            !collisions[0].contains("f.t") && !collisions[0].contains("f.p"),
            "untouched sibling rows stay out of the finding: {:?}",
            collisions
        );
    }
}
