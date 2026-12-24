//! Tests for scripts/guards/sibling-blockers.sh — the hook-enforced guard for
//! the AGENTS.md sibling-tool constraints (AGENTS.md: "Sibling-tool
//! constraints (hard blockers)").
//!
//! The script takes an optional repo directory argument (defaults to `.`) so
//! tests can exercise it against throwaway fixture repos. Exit 0 = compliant,
//! exit 1 = violation (stderr carries a remediation hint).
//!
//! Unix-only: the script is a bash program; on Windows the `bash` on PATH is
//! WSL's stub (no installed distro), not a usable shell — the script's
//! contract is exercised on the ubuntu CI leg, where `just ci` runs it.
#![cfg(unix)]

#[path = "common/mod.rs"]
mod common;
use common::UnwrapPanic;
use std::fs;
use std::path::Path;
use std::process::Command;

fn script_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/guards/sibling-blockers.sh")
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-C", dir.to_str().unwrap_p()])
        .args(args)
        .output()
        .unwrap_p();
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

fn run_guard(dir: &Path) -> (bool, String) {
    // (passed, output)
    // Hermetic against the host machine: global/system git config may
    // carry its own core.hooksPath (e.g. ~/.git-hooks), which would leak
    // into every fixture — null both so fixtures see only their own config.
    let out = Command::new("bash")
        .arg(script_path())
        .arg(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap_p();
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), combined)
}

fn fixture_repo(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir_in(std::env::temp_dir()).unwrap_p();
    let repo = dir.path().join(name);
    fs::create_dir_all(&repo).unwrap_p();
    let repo = repo.canonicalize().unwrap_p();
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "test"]);
    // Keep the TempDir alive alongside the repo path so the fixture survives.
    (dir, repo)
}

/// A fully compliant repo: beads owns core.hooksPath, .git/hooks is pristine
/// (only .sample files), workflows have no espectacular/vampiro references.
fn make_compliant(repo: &Path) {
    git(repo, &["config", "core.hooksPath", ".beads/hooks"]);
    fs::create_dir_all(repo.join(".git/hooks")).unwrap_p();
    fs::write(repo.join(".git/hooks/pre-commit.sample"), "# sample").unwrap_p();
    fs::create_dir_all(repo.join(".github/workflows")).unwrap_p();
    fs::write(
        repo.join(".github/workflows/ci.yml"),
        "name: CI\njobs:\n  ci:\n",
    )
    .unwrap_p();
}

#[test]
fn compliant_repo_passes() {
    let (_dir, repo) = fixture_repo("compliant");
    make_compliant(&repo);
    let (ok, out) = run_guard(&repo);
    assert!(ok, "compliant repo should pass, got: {out}");
}

/// Relocated repo (store tracked in .ddl/beads): beads owns .ddl/beads/hooks
/// (specodelic-t61f — the guard hardcoding .beads/hooks failed every
/// relocated repo).
#[test]
fn relocated_store_hookspath_passes() {
    let (_dir, repo) = fixture_repo("relocated");
    make_compliant(&repo);
    fs::create_dir_all(repo.join(".ddl/beads")).unwrap_p();
    fs::write(repo.join(".ddl/beads/issues.jsonl"), "").unwrap_p();
    git(&repo, &["config", "core.hooksPath", ".ddl/beads/hooks"]);
    let (ok, out) = run_guard(&repo);
    assert!(ok, "relocated hooksPath must pass, got: {out}");
}

/// A .ddl/beads/hooks claim WITHOUT the relocated store is still a foreign
/// claim — the store FILE decides which hooks dir beads owns.
#[test]
fn relocated_claim_without_store_fails() {
    let (_dir, repo) = fixture_repo("relocated_no_store");
    make_compliant(&repo);
    git(&repo, &["config", "core.hooksPath", ".ddl/beads/hooks"]);
    let (ok, out) = run_guard(&repo);
    assert!(!ok, ".ddl claim without the relocated store must fail");
    assert!(
        out.contains("core.hooksPath"),
        "remediation hint should name core.hooksPath, got: {out}"
    );
}

#[test]
fn claimed_hookspath_fails() {
    let (_dir, repo) = fixture_repo("claimed");
    make_compliant(&repo);
    // pretender claiming core.hooksPath — the hard blocker
    git(&repo, &["config", "core.hooksPath", ".githooks"]);
    let (ok, out) = run_guard(&repo);
    assert!(!ok, "claimed core.hooksPath must fail");
    assert!(
        out.contains("core.hooksPath"),
        "remediation hint should name core.hooksPath, got: {out}"
    );
}

#[test]
fn unguarded_git_hooks_write_fails() {
    let (_dir, repo) = fixture_repo("unguarded");
    make_compliant(&repo);
    fs::write(repo.join(".git/hooks/pre-commit"), "#!/bin/sh\n").unwrap_p();
    let (ok, out) = run_guard(&repo);
    assert!(!ok, "non-.sample file in .git/hooks must fail");
    assert!(
        out.contains(".git/hooks"),
        "hint should name .git/hooks, got: {out}"
    );
}

// specodelic-tlv: the 2026-10-01 espectacular deferral was overturned (owner
// instruction 2026-10-03) — espectacular CI wiring is now ALLOWED. The
// read-only-over-openspec constraint is enforced elsewhere, not here.
#[test]
fn espectacular_in_ci_allowed() {
    let (_dir, repo) = fixture_repo("espectacular_ci");
    make_compliant(&repo);
    fs::write(
        repo.join(".github/workflows/ci.yml"),
        "jobs:\n  scenario-conformance:\n    run: espectacular check\n",
    )
    .unwrap_p();
    let (ok, out) = run_guard(&repo);
    assert!(
        ok,
        "espectacular wired into CI must be allowed since specodelic-tlv; got: {out}"
    );
}

#[test]
fn vampiro_in_ci_fails() {
    let (_dir, repo) = fixture_repo("vampiro_ci");
    make_compliant(&repo);
    fs::write(
        repo.join(".github/workflows/ci.yml"),
        "jobs:\n  seam-checks:\n    run: vampiro check src\n",
    )
    .unwrap_p();
    let (ok, out) = run_guard(&repo);
    assert!(!ok, "vampiro wired into CI must fail");
    assert!(
        out.contains("vampiro"),
        "hint should name the tool, got: {out}"
    );
}

#[test]
fn comment_mention_in_ci_passes() {
    // Prose references in YAML comments are not wiring — must NOT fail
    // (regression: publish.yml mentions the tools in a comment).
    let (_dir, repo) = fixture_repo("ci_comment");
    make_compliant(&repo);
    fs::write(
        repo.join(".github/workflows/publish.yml"),
        "# follow-up — see the pretender/espectacular notes\njobs:\n  publish:\n    run: cargo publish\n",
    )
    .unwrap_p();
    let (ok, out) = run_guard(&repo);
    assert!(ok, "comment-only mention must pass, got: {out}");
}

#[test]
fn unset_hookspath_passes_with_note() {
    let (_dir, repo) = fixture_repo("no_hookspath");
    make_compliant(&repo);
    git(&repo, &["config", "--unset", "core.hooksPath"]);
    let (ok, out) = run_guard(&repo);
    assert!(
        ok,
        "unset core.hooksPath is not a sibling-tool claim — must pass, got: {out}"
    );
    assert!(
        out.contains("core.hooksPath"),
        "an informational note should still point at bd hooks install, got: {out}"
    );
}
