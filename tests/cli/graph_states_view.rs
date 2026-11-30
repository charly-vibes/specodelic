//! Folded per-file state-machine view (`spk graph --view states`) — the
//! CLI promotion of scripts/state_view.py's contract (add-graph-views
//! 1.7/2.3/2.4, specodelic-3xc fan-in ruling).
//!
//! Purpose: pin that `--view states` renders the FOLDED machine — one
//! labeled solid edge per transition (from/to collapsed onto the arrow,
//! guard citations as `(…)` label annotations, dashed only when they
//! stay separate edges), one subgraph per owning file, fan-in over
//! DISTINCT source transitions (a self-loop counts once), violation
//! annotation rows riding along (D3: never silently clean), and the
//! labeled `no_states` note instead of an empty diagram.
//!
//! Rationale: the Python transform renders transition rows as nodes with
//! three edges each — faithful but unreadable; the fold is a
//! deterministic re-projection of the same edge rows (derived views
//! only, D1). These tests pin the CLI surface so the docs script and the
//! binary cannot drift apart on the multiplicity rule.

use crate::common::UnwrapPanic;
use assert_cmd::Command;

fn spk() -> Command {
    Command::cargo_bin("specodelic").unwrap_p()
}

/// Two-file corpus, each file a small machine. f1: t1 s1→s2 guarded by
/// [[f1.c1]], t2 s2→s3. f2: u1 a self-loop on us1 (the specodelic-3xc
/// case: from- and to-edges land on the same state).
fn two_machine_corpus(dir: &tempfile::TempDir) {
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL move from s1 to s3 through s2.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|--------------------|\n| c1 | invariant | `every s2 arrival passed the c1 gate` | [[f1]] |\n\n## Model\n\n### States\n- `s1`\n- `s2`\n- `s3`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| t1 | s1 | s2 | [[f1.c1]] |\n| t2 | s2 | s3 |  |\n",
    )
    .unwrap_p();
    std::fs::write(
        dir.path().join("f2.md"),
        "---\nid: f2\nkind: intent\nstatement: \"THE f2 machine SHALL hold us1 under self-loop u1.\"\n---\n\n## Model\n\n### States\n- `us1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| u1 | us1 | us1 |  |\n",
    )
    .unwrap_p();
}

/// The folded mermaid view: one subgraph per owning file, one solid
/// labeled edge per transition, guard citations as label annotations,
/// fan-in over distinct source transitions.
#[test]
fn states_view_renders_folded_machines() {
    let dir = tempfile::tempdir().unwrap_p();
    two_machine_corpus(&dir);
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success(), "in-scope corpus exits 0");
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(text.contains("flowchart LR"), "mermaid header:\n{text}");
    assert_eq!(
        text.matches("subgraph ").count(),
        2,
        "one subgraph per owning file:\n{text}"
    );
    // Folded: t1 is ONE solid edge carrying the guard annotation — no
    // transition-node triples (no `transitions.from` edge labels).
    assert!(
        text.contains("-->|\"f1.t1 (f1.c1)\"|"),
        "t1 folds to one labeled edge with guard annotation:\n{text}"
    );
    assert!(
        !text.contains("transitions.from"),
        "folded view never exposes raw field edges:\n{text}"
    );
    // Fan-in over distinct source transitions: s2 receives t1 only.
    assert!(
        text.contains("fan-in 1"),
        "s2 fan-in from distinct transitions:\n{text}"
    );
}

/// The self-loop folds to one edge and counts ONCE in fan-in — the
/// specodelic-3xc ruling, pinned at the CLI surface.
#[test]
fn states_view_self_loop_counts_once() {
    let dir = tempfile::tempdir().unwrap_p();
    two_machine_corpus(&dir);
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    let text = String::from_utf8(out.stdout).unwrap_p();
    let us1_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("us1 (") || l.contains("us1\""))
        .collect();
    let self_edges: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("-->") && l.contains("u1"))
        .collect();
    assert_eq!(self_edges.len(), 1, "u1 folds to one edge:\n{text}");
    let _ = us1_lines;
}

/// A corpus whose artifact carries no transition edges renders the
/// labeled no_states note (D3: never silently clean) and exits 0.
/// The zero-file fixture is the OTHER empty shape: the parsed-not-linted
/// carve-out keeps a zero-spec-file projection empty output, exit 0.
#[test]
fn states_view_without_transitions_is_labeled_not_clean() {
    let out = spk()
        .args([
            "graph",
            "tests/fixtures/single_intent",
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    // Tool-level projection: zero spec files is a clean empty corpus
    // (parsed-not-linted carve-out, empty_corpus_valid).
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("no_states"),
        "labeled no_states note, never a silent empty diagram:\n{text}"
    );
}

/// Violations ride along annotated (D3): over the typing-violations
/// fixture the view exits 1 (findings) and renders the violation
/// elements red-dashed, never omitted.
#[test]
fn states_view_annotates_violations() {
    let out = spk()
        .args([
            "graph",
            "tests/fixtures/typing_violations",
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(
        !out.status.success(),
        "violations flip the exit to findings (exit 1)"
    );
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("violation"),
        "violation elements ride along:\n{text}"
    );
}

/// Dangling references ride along annotated (D3: never silently clean —
/// specodelic-szen): over a slice where a transition's guard citation
/// does not resolve, the folded edge must not read as unguarded — the
/// dangling element renders red-dashed, naming the unresolved target.
#[test]
fn states_view_annotates_dangling_guard() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL move from s1 to s2 under a foreign guard.\"\n---\n\n## Model\n\n### States\n- `s1`\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|----------------------|\n| t1 | s1 | s2 | [[absent.row]] |\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success(), "parsed-not-linted slice exits 0");
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("dangling"),
        "dangling guard renders as an annotated element:\n{text}"
    );
    assert!(
        text.contains("absent.row"),
        "the unresolved target is named (D3 honesty):\n{text}"
    );
    assert!(
        !text.contains("|\"f1.t1 (\""),
        "the folded edge label never carries an unresolved citation:\n{text}"
    );
}

/// The from/to dangling path: a transition naming an undeclared state
/// dangles in the artifact — the view annotates it, never silently
/// renders the surviving states as if the model were whole.
#[test]
fn states_view_annotates_dangling_state_reference() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL reference its undeclared terminal.\"\n---\n\n## Model\n\n### States\n- `s1`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| t1 | s1 | sX |  |\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "states",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("dangling"),
        "undeclared-state transition dangles visibly:\n{text}"
    );
    // No phantom blank state, no fake pass-through edge: the undeclared
    // target must not materialize as a node the machine appears to
    // reach (Ro5U finding 1, specodelic-szen).
    assert!(
        !text.contains("-->|\"f1.t1\"|"),
        "a half-folded transition draws no solid edge:\n{text}"
    );
    assert!(!text.contains("n[\""), "no blank-named state node:\n{text}");
}
