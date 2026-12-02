//! Integration tests — run the `specodelic` binary against the repo's own corpus.

use crate::common::UnwrapPanic;
use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;

fn spk() -> Command {
    Command::cargo_bin("specodelic").unwrap_p()
}

fn write_bad_ears_spec(path: &std::path::Path, id: &str) {
    std::fs::write(
        path,
        format!("---\nid: {id}\nkind: intent\nstatement: \"the system should maybe work\"\n---\n"),
    )
    .unwrap_p();
}

/// A lint-clean spec with a two-state model — the model-check fixture.
fn write_model_check_spec(path: &std::path::Path, id: &str) {
    std::fs::write(
        path,
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE system SHALL be a model-check fixture\"\n---\n\
             \n## Constraints\n\
             \n| id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `holds` | [[{id}]] |\n\
             \n## Model\n\
             \n### States\n\
             \n- s1\n\
             - s2\n\
             \n### Transitions\n\
             \n| id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | t | s1 | s2 | [[{id}.c1]] |\n\
             \n## Properties\n\
             \n| id | kind | derives_from | generator | predicate |\n\
             |----|------|--------------|-----------|------------|\n\
             | p | unit | [[{id}.c1]] | `g()` | `x` |\n"
        ),
    )
    .unwrap_p();
}
#[path = "../common/mod.rs"]
mod common;

mod archive_companion;
mod check;
mod citation_resolution;
mod compile;
mod conform;
mod feedback_init;
mod fragment_unescape;
mod graph_precedence_view;
mod graph_projection;
mod graph_scenario_view;
mod graph_states_view;
mod graph_views;
mod hooks_hostile_output;
mod lint;
mod migrate;
mod migrate_upgrade;
mod model_check;
mod orchestrate_verify;
mod pack_discovery;
mod parse_dual;
mod parse_misc;
mod scenario_rollout;
mod skill_install;
mod tlc_observability;
mod trust_base;

fn write_parse_fixture(path: &std::path::Path, id: &str) {
    std::fs::write(
        path,
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE system SHALL parse as structured IR\"\n---\n\
             \n## Constraints\n\
             \n| id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `holds` | [[{id}]] |\n\
             | c2 | invariant | `always` | [[{id}.c1]] |\n\
             \n## Model\n\
             \n### States\n\
             \n- s1\n\
             - s2\n\
             \n### Transitions\n\
             \n| id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | t | s1 | s2 | [[{id}.c1]] |\n\
             \n## Properties\n\
             \n| id | kind | derives_from | generator | predicate |\n\
             |----|------|--------------|-----------|------------|\n\
             | p1 | unit | [[{id}.c1]] | `g()` | `x` |\n\
             | p2 | unit | [[{id}.c2]] | `h()` | `y` |\n\
             | p3 | unit | [[{id}.c1]] | `k()` | `z` |\n"
        ),
    )
    .unwrap_p();
}

fn compile_fixture(td: &tempfile::TempDir, id: &str, body_line: &str) -> (String, String) {
    let spec = td.path().join(format!("{id}.md"));
    write_model_check_spec(&spec, id);
    let out = td.path().join("out");
    spk()
        .args([
            "compile",
            spec.to_str().unwrap_p(),
            "--out-dir",
            out.to_str().unwrap_p(),
        ])
        .assert()
        .success();
    let props = out.join(format!("{id}_props.rs"));
    let src = std::fs::read_to_string(&props).unwrap_p();
    let translated = src
        .lines()
        .map(|l| {
            if l.trim().starts_with("todo_predicate!") {
                body_line.to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&props, translated).unwrap_p();
    (
        spec.to_str().unwrap_p().to_string(),
        out.to_str().unwrap_p().to_string(),
    )
}

fn hooks_fixture(with_config: bool, with_openspec: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap_p();
    if with_config {
        std::fs::write(
            dir.path().join("lefthook.yml"),
            "pre-commit:\n  commands:\n    sibling-blockers:\n      run: scripts/guards/sibling-blockers.sh .\n",
        )
        .unwrap_p();
    }
    if with_openspec {
        std::fs::create_dir_all(dir.path().join("openspec")).unwrap_p();
    }
    dir
}
