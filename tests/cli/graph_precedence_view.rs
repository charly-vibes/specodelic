//! Cross-machine precedence view (`spk graph --view precedence`) —
//! add-precedence-view D1–D5.
//!
//! Purpose: pin that the view renders cross-file State guards as
//! precedence arrows between machine lifelines (direction flipped,
//! phrase-template labels, auditable against the edge list),
//! Constraint guards as precondition frames (never arrows — a
//! Constraint citation has no position in time), dangling guards as
//! red-dashed elements (specodelic-szen class), and a guard-free corpus
//! as the labeled `no_precedence` note.
//!
//! Rationale: the v1 surface is exactly 3 State-guard arrows on the
//! live corpus (measured 2026-11-30: 313 guard edges, 7 cross-file, 3
//! State-target); the delta's scenarios pin the label phrase template.

use crate::common::UnwrapPanic;
use assert_cmd::Command;

fn spk() -> Command {
    Command::cargo_bin("specodelic").unwrap_p()
}

/// Core fixture: specodelic carries `parsed`; graph guards `extract` on
/// it (State guard); refactor guards `analyze` on `graph.queryable`
/// (State guard, second hop); rename guards `accept` on a foreign
/// Constraint (frame, not arrow).
fn precedence_corpus(dir: &tempfile::TempDir) {
    std::fs::write(
        dir.path().join("core.md"),
        "---\nid: core\nkind: intent\nstatement: \"THE core machine SHALL reach parsed under its invariants.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|--------------------|\n| c1 | invariant | `core invariants hold` | [[core]] |\n| c2 | invariant | `core stays consistent` | [[core]] |\n\n## Model\n\n### States\n- `reading`\n- `parsed`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| t1 | reading | parsed |  |\n",
    )
    .unwrap_p();
    std::fs::write(
        dir.path().join("graph.md"),
        "---\nid: graph\nkind: intent\nstatement: \"THE graph machine SHALL reach queryable.\"\n---\n\n## Model\n\n### States\n- `unindexed`\n- `extracting`\n- `queryable`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| extract | unindexed | extracting | [[core.parsed]] |\n| publish | extracting | queryable |  |\n",
    )
    .unwrap_p();
    std::fs::write(
        dir.path().join("refactor.md"),
        "---\nid: refactor\nkind: intent\nstatement: \"THE refactor machine SHALL analyze only when queryable.\"\n---\n\n## Model\n\n### States\n- `idle`\n- `analyzing`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| analyze | idle | analyzing | [[graph.queryable]] |\n",
    )
    .unwrap_p();
    std::fs::write(
        dir.path().join("rename.md"),
        "---\nid: rename\nkind: intent\nstatement: \"THE rename machine SHALL accept only when the checker invariants hold.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|--------------------|\n| c1 | invariant | `renames stay acyclic` | [[rename]] |\n\n## Model\n\n### States\n- `pending`\n- `accepted`\n- `rejected`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| accept | pending | accepted | [[core.c1]] |\n| reject | pending | rejected | [[core.c2]] |\n",
    )
    .unwrap_p();
}

/// The 2 State guards render as precedence arrows with phrase-template
/// labels; rename's Constraint guard renders as a frame, never an arrow.
#[test]
fn precedence_view_renders_arrows_and_frames() {
    let dir = tempfile::tempdir().unwrap_p();
    precedence_corpus(&dir);
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "precedence",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success(), "in-scope corpus exits 0");
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(text.contains("sequenceDiagram"), "mermaid form:\n{text}");
    assert!(
        text.contains("reaches parsed — graph.extract may fire"),
        "phrase-template label names state and transition:\n{text}"
    );
    assert!(
        text.contains("reaches queryable — refactor.analyze may fire"),
        "second-hop arrow:\n{text}"
    );
    assert!(
        !text.contains("reaches c1"),
        "a Constraint guard never renders as an arrow:\n{text}"
    );
    assert!(
        text.contains("core.c1"),
        "the Constraint guard renders as a named precondition frame:\n{text}"
    );
    assert_eq!(
        text.matches("note over rename: precondition:").count(),
        2,
        "frames dedup to one per distinct constraint (2 transitions x 2 \
         targets = 2 frames, not 4):\n{text}"
    );
}

/// A slice render where a guard's target file is absent annotates the
/// dangling reference and draws no arrow (D3, specodelic-szen class).
#[test]
fn precedence_view_annotates_dangling_guards() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("refactor.md"),
        "---\nid: refactor\nkind: intent\nstatement: \"THE refactor machine SHALL analyze only when queryable.\"\n---\n\n## Model\n\n### States\n- `idle`\n- `analyzing`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| analyze | idle | analyzing | [[graph.queryable]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "precedence",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("dangling") && text.contains("graph.queryable"),
        "dangling guard annotated, never silently clean:\n{text}"
    );
    assert!(
        !text.contains("->>"),
        "no precedence arrow for an unresolvable guard:\n{text}"
    );
}

/// A corpus whose guard edges are all same-file renders the labeled
/// `no_precedence` element, exit 0 (D5).
#[test]
fn precedence_view_without_cross_file_guards_is_labeled() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL stay self-contained.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|--------------------|\n| c1 | invariant | `holds` | [[f1]] |\n\n## Model\n\n### States\n- `s1`\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| t1 | s1 | s2 | [[f1.c1]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "precedence",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("no_precedence"),
        "labeled note, never a silent empty diagram:\n{text}"
    );
}

/// Two runs over an unchanged corpus are byte-identical (D5), and the
/// live corpus renders exactly the 3 State-guard arrows.
#[test]
fn precedence_view_is_deterministic_with_three_live_arrows() {
    let run = || {
        let out = spk()
            .args([
                "graph",
                "openspec/specs",
                "--view",
                "precedence",
                "--format",
                "mermaid",
            ])
            .output()
            .unwrap_p();
        String::from_utf8(out.stdout).unwrap_p()
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "byte-identical re-runs");
    assert_eq!(a.matches("reaches ").count(), 3, "exactly 3 arrows:\n{a}");
}
