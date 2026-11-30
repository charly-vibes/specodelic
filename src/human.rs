//! Human-readable renderings of command reports.
//!
//! Purpose: `--human` must read like a report, not a Rust `{:?}` Debug
//! dump (specodelic-7rr item 3). Responsibilities: one text formatter
//! per report verb (lint, graph, compile, model-check, verify, doctor),
//! rendered from the same report values the JSON envelope carries.
//! Rationale: both renderings derive from one source of truth — the
//! human story and the JSON story cannot drift, and Debug stays internal.

use crate::graph::GraphReport;
use crate::lint::Report as LintReport;
use crate::rename::RenameOutcome;

/// `spk rename` — what moved, and which files now carry the new id.
pub fn rename(outcome: &RenameOutcome) -> String {
    let mut out = format!(
        "rename: {} → {} across {} file(s)",
        outcome.old_id,
        outcome.new_id,
        outcome.writes.len()
    );
    for (path, _) in &outcome.writes {
        out.push_str(&format!("\n  rewritten: {}", path.display()));
    }
    if let Some(old) = &outcome.remove {
        out.push_str(&format!("\n  moved: {} → (new name above)", old.display()));
    }
    out
}

/// `spk lint` — one summary line, then one line per finding carrying the
/// self-describing rule id (`linter.<name>`, the agent-facing anchor).
pub fn lint(report: &LintReport) -> String {
    let mut out = format!(
        "lint: {} file(s) linted, {} finding(s), {} advisory warning(s)",
        report.files_linted,
        report.failures(),
        report.warnings.len()
    );
    for issue in &report.issues {
        out.push_str(&format!(
            "\n  {} [{}] {}",
            issue.file, issue.rule_id, issue.message
        ));
    }
    for w in &report.warnings {
        out.push_str(&format!(
            "\n  advisory {} [{}] {}",
            w.file, w.rule_id, w.message
        ));
    }
    out
}

/// `spk graph` — one summary line; dangling references, typing violations
/// and supersedes cycles are listed below it.
pub fn refactor(report: &crate::refactor::RefactorReport) -> String {
    let mut out = format!(
        "refactor: {} file(s), {} split candidate(s) — advisory only, never gating",
        report.files,
        report.findings.len()
    );
    for f in &report.findings {
        out.push_str(&format!(
            "\n  split candidate: {} — {} dependent(s), {} unrelated namespace(s)",
            f.node_id, f.dependent_count, f.unrelated_namespace_count
        ));
    }
    out
}

/// `spk parse` — one-line IR summary + the lint-chain hint. The full
/// structured layer is the JSON envelope's job; human output names what
/// was parsed and where to go next.
pub fn parse(spec: &crate::spec::Spec) -> String {
    format!(
        "parse: {} — {} constraint(s), {} state(s), {} transition(s), {} propert{} — syntax ok (lint not run; run: spk lint <file>)",
        spec.intent.id,
        spec.constraints.len(),
        spec.states.len(),
        spec.transitions.len(),
        spec.properties.len(),
        if spec.properties.len() == 1 {
            "y"
        } else {
            "ies"
        },
    )
}

pub fn graph(report: &GraphReport) -> String {
    let mut out = format!(
        "graph: {} file(s), {} node(s), {} edge(s), {} dangling, {} typing violation(s), {} supersedes cycle(s), {} external boundary(ies)",
        report.files,
        report.nodes,
        report.edges.len(),
        report.dangling.len(),
        report.violations.len(),
        report.supersedes_cycles.len(),
        report.external_boundaries.len()
    );
    for d in &report.dangling {
        out.push_str(&format!("\n  dangling: {d}"));
    }
    for v in &report.violations {
        out.push_str(&format!(
            "\n  typing violation: {} -[[{}]]→ {} ({})",
            v.from, v.edge_kind, v.to, v.reason
        ));
    }
    for c in &report.supersedes_cycles {
        out.push_str(&format!("\n  supersedes cycle: {c}"));
    }
    for b in &report.external_boundaries {
        out.push_str(&format!("\n  external boundary: {b}"));
    }
    out
}

/// `spk compile` — per-file: written artifact paths, or the labeled
/// failure stage. `payload` is the same value the JSON envelope carries.
pub fn compile(payload: &serde_json::Value) -> String {
    let mut out = format!(
        "compile: {} compiled, {} failed",
        payload["files_compiled"], payload["files_failed"]
    );
    if let Some(list) = payload["compiled"].as_array() {
        for c in list {
            let written = c["written"]
                .as_array()
                .map(|ws| {
                    ws.iter()
                        .filter_map(|w| w.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            out.push_str(&format!(
                "\n  {} [{}] → {}",
                c["file"].as_str().unwrap_or("?"),
                c["id"].as_str().unwrap_or("?"),
                written
            ));
        }
    }
    if let Some(list) = payload["failed"].as_array() {
        for f in list {
            out.push_str(&format!(
                "\n  {} [{}] FAILED at {}: {}",
                f["file"].as_str().unwrap_or("?"),
                f["id"].as_str().unwrap_or("?"),
                f["stage"].as_str().unwrap_or("?"),
                f["message"].as_str().unwrap_or("?")
            ));
        }
    }
    out
}

/// `spk model-check` — per-file: outcome, states explored, report path.
pub fn model_check(payload: &serde_json::Value) -> String {
    let mut out = format!(
        "model-check: {} checked, {} failed",
        payload["files_checked"], payload["files_failed"]
    );
    if let Some(list) = payload["checked"].as_array() {
        for c in list {
            out.push_str(&format!(
                "\n  {} [{}]: {} ({} states explored) → {}",
                c["file"].as_str().unwrap_or("?"),
                c["id"].as_str().unwrap_or("?"),
                c["outcome"].as_str().unwrap_or("?"),
                c["states_explored"],
                c["written"].as_str().unwrap_or("?")
            ));
            out.push_str(&claims_lines(c));
            out.push_str(&trust_base_lines(c));
        }
    }
    if let Some(list) = payload["failed"].as_array() {
        for f in list {
            out.push_str(&format!(
                "\n  {} [{}] FAILED at {}: {}",
                f["file"].as_str().unwrap_or("?"),
                f["id"].as_str().unwrap_or("?"),
                f["stage"].as_str().unwrap_or("?"),
                f["message"].as_str().unwrap_or("?")
            ));
        }
    }
    out
}

/// `spk verify` — per-file verdict; blocked files carry the blocking
/// stage message.
/// The claim view lines for one checked entry (qualified records plus
/// the unchecked set) or one verify model gate (blocking/unchecked ids)
/// — D5 visible_scope: every human view names the same blockers and
/// unchecked claims the JSON and persisted report do. Renders nothing
/// when the entry carries no claim fields.
fn claims_lines(entry: &serde_json::Value) -> String {
    let claims = entry["claims"].as_array();
    let blocking: Vec<&serde_json::Value> = if let Some(claims) = claims {
        claims
            .iter()
            .filter(|c| c["status"].as_str() != Some("verified"))
            .collect()
    } else {
        entry["blocking_claims"]
            .as_array()
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    };
    let unchecked = entry["unchecked_claim_ids"].as_array();
    if claims.is_none() && blocking.is_empty() && unchecked.is_none_or(|u| u.is_empty()) {
        return String::new();
    }
    let mut out = String::new();
    if let Some(claims) = &claims {
        out.push_str(&format!(
            "\n    claims: {} evaluated, {} unchecked, {} blocking",
            claims.len(),
            unchecked.map_or(0, |u| u.len()),
            blocking.len()
        ));
    }
    for b in &blocking {
        if let Some(id) = b["id"].as_str() {
            out.push_str(&format!(
                "\n      blocking: {} ({}, {}{})",
                id,
                b["evaluator"].as_str().unwrap_or("?"),
                b["status"].as_str().unwrap_or("?"),
                b["reason"]
                    .as_str()
                    .map(|r| format!(" — {r}"))
                    .unwrap_or_default()
            ));
        } else if let Some(id) = b.as_str() {
            out.push_str(&format!("\n      blocking: {id}"));
        }
    }
    if let Some(ids) = unchecked
        .map(|u| u.iter().filter_map(|v| v.as_str()).collect::<Vec<&str>>())
        .filter(|ids| !ids.is_empty())
    {
        out.push_str(&format!("\n      unchecked: {}", ids.join(", ")));
    }
    out
}

/// The trust-base lines for one entry (add-verification-trust-ledger,
/// trust_base_views_agree + the stated truncation rule): the member
/// count per kind and the first ten members in the ledger's
/// deterministic order, with truncation stated when more than ten —
/// the JSON keeps every member. Payload-driven: kinds and counts are
/// read from the envelope value, never a per-view kind list. Renders
/// nothing when the entry carries no trust base.
fn trust_base_lines(entry: &serde_json::Value) -> String {
    const HUMAN_MEMBER_CAP: usize = 10;
    let Some(tb) = entry.get("trust_base").filter(|tb| tb.is_object()) else {
        return String::new();
    };
    let unverified = tb["unverified_claims"].as_array().map_or(&[][..], |a| a);
    let assumed = tb["assumed"].as_array().map_or(&[][..], |a| a);
    let members: Vec<&serde_json::Value> = unverified.iter().chain(assumed.iter()).collect();
    if members.is_empty() {
        return "\n    trust base: 0 unverified claim(s), 0 assumed — the checked scope declares no unchecked claim and no machine-uninterpreted guard".to_string();
    }
    let mut out = format!(
        "\n    trust base: {} unverified claim(s), {} assumed",
        unverified.len(),
        assumed.len()
    );
    // The per-kind counts, in the ledger's kind order (the members are
    // already kind-sorted, so first-seen order is the deterministic one).
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for m in &members {
        let kind = m["kind"].as_str().unwrap_or("?");
        match counts.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, n)) => *n += 1,
            None => counts.push((kind, 1)),
        }
    }
    let kinds: Vec<String> = counts.iter().map(|(k, n)| format!("{k}: {n}")).collect();
    out.push_str(&format!(" — {}", kinds.join(", ")));
    for m in members.iter().take(HUMAN_MEMBER_CAP) {
        out.push_str(&format!(
            "\n      {}: {} ({})",
            m["kind"].as_str().unwrap_or("?"),
            m["id"].as_str().unwrap_or("?"),
            m["source"].as_str().unwrap_or("?")
        ));
    }
    if members.len() > HUMAN_MEMBER_CAP {
        out.push_str(&format!(
            "\n      … {} more member(s) truncated — the JSON and the persisted report keep every member",
            members.len() - HUMAN_MEMBER_CAP
        ));
    }
    out
}

/// `spk verify` — per-file verdict; blocked files carry the blocking
/// stage message.
pub fn merge(report: &crate::merge::MergeReport) -> String {
    let mut out = format!("merge: {}", report.verdict);
    for f in &report.findings {
        out.push_str(&format!("\n  [{}] {}", f.kind, f.message));
    }
    if report.findings.is_empty() {
        out.push_str(" — no findings");
    }
    out
}

pub fn verify(payload: &serde_json::Value) -> String {
    let mut out = format!(
        "verify: {} verified, {} blocked",
        payload["files_verified"], payload["files_blocked"]
    );
    let render = |out: &mut String, entries: &Vec<serde_json::Value>, blocked: bool| {
        for e in entries {
            let line = format!(
                "\n  {} [{}]: {}",
                e["file"].as_str().unwrap_or("?"),
                e["id"].as_str().unwrap_or("?"),
                e["status"].as_str().unwrap_or("?")
            );
            out.push_str(&line);
            if blocked && let Some(m) = e["message"].as_str() {
                out.push_str(&format!(" — {m}"));
            }
            if blocked {
                // The model gate's claim view (D5 visible_scope): the
                // same blocking/unchecked ids the model-check views name.
                out.push_str(&claims_lines(&e["model"]));
            }
            // The ledger rides every entry, verified or blocked
            // (trust_base_views_agree): the same members the JSON and
            // the persisted report name.
            out.push_str(&trust_base_lines(e));
        }
    };
    if let Some(list) = payload["verified"].as_array() {
        render(&mut out, list, false);
    }
    if let Some(list) = payload["blocked"].as_array() {
        render(&mut out, list, true);
    }
    out
}

/// `spk orchestrate` — the pipeline as one line per stage.
pub fn orchestrate(payload: &serde_json::Value) -> String {
    let mut out = format!(
        "orchestrate: {}",
        payload["overall"].as_str().unwrap_or("?")
    );
    if let Some(stages) = payload["stages"].as_array() {
        for s in stages {
            let stage = s["stage"].as_str().unwrap_or("?");
            let status = s["status"].as_str().unwrap_or("?");
            out.push_str(&format!("\n  {stage}: {status}"));
            if let Some(reason) = s["reason"].as_str() {
                out.push_str(&format!(" ({reason})"));
            }
            // First-line findings for failed stages — the detail a
            // human needs before reaching for --json.
            if status == "failed" {
                out.push_str(&failed_stage_detail(s));
            }
        }
    }
    out
}

/// First-line findings for a failed stage: up to three issues/failures
/// per checker bucket, rendered as indented lines.
fn failed_stage_detail(stage: &serde_json::Value) -> String {
    let Some(detail) = stage.get("detail") else {
        return String::new();
    };
    let mut out = String::new();
    if let Some(checkers) = detail["checkers"].as_array() {
        for c in checkers {
            if c["status"] == "failed"
                && let Some(issues) = c["issues"].as_array()
            {
                out.push_str(&findings_lines(issues, |i| {
                    format!(
                        "{} [{}] {}",
                        i["file"].as_str().unwrap_or("?"),
                        i["rule_id"].as_str().unwrap_or("?"),
                        i["message"].as_str().unwrap_or("?")
                    )
                }));
            }
        }
    }
    if let Some(failed) = detail["failed"].as_array() {
        out.push_str(&findings_lines(failed, |f| {
            format!(
                "{} [{}]: {}",
                f["file"].as_str().unwrap_or("?"),
                f["stage"].as_str().unwrap_or("?"),
                f["message"].as_str().unwrap_or("?")
            )
        }));
    }
    if let Some(issues) = detail["issues"].as_array() {
        out.push_str(&findings_lines(issues, |i| {
            format!(
                "{} [{}] {}",
                i["file"].as_str().unwrap_or("?"),
                i["rule_id"].as_str().unwrap_or("?"),
                i["message"].as_str().unwrap_or("?")
            )
        }));
    }
    out
}

/// Up to three findings as indented detail lines, via a per-item renderer.
fn findings_lines(
    items: &[serde_json::Value],
    render: impl Fn(&serde_json::Value) -> String,
) -> String {
    items
        .iter()
        .take(3)
        .map(|i| format!("\n    {}", render(i)))
        .collect()
}

/// `spk doctor` — checks rendered as `name: detail` lines.
pub fn doctor(payload: &serde_json::Value) -> String {
    let mut out = format!(
        "doctor: mode {} (format {})",
        payload["mode"].as_str().unwrap_or("?"),
        payload["format_revision"].as_str().unwrap_or("?")
    );
    if let Some(checks) = payload["checks"].as_array() {
        for check in checks {
            // Vec<(String, String)> serializes as a two-element array.
            let name = check[0].as_str().unwrap_or("?");
            let detail = check[1].as_str().unwrap_or("?");
            out.push_str(&format!("\n  {name}: {detail}"));
        }
    }
    out
}

/// `spk explain` topic list — one `id — title` line per topic.
pub fn explain_topics(payload: &serde_json::Value) -> String {
    let mut out = String::from("explain topics:");
    if let Some(topics) = payload["topics"].as_array() {
        for t in topics {
            out.push_str(&format!(
                "\n  {} — {}",
                t["id"].as_str().unwrap_or("?"),
                t["title"].as_str().unwrap_or("?")
            ));
        }
    }
    out
}

/// `spk init` — the managed-block outcome as one line.
pub fn init(payload: &serde_json::Value) -> String {
    format!(
        "{}: block {} — format {}",
        payload["file"].as_str().unwrap_or("?"),
        payload["block"].as_str().unwrap_or("?"),
        payload["format_revision"].as_str().unwrap_or("?")
    )
}

/// `spk hooks install|uninstall` — outcome, gate dry-run verdict.
pub fn hooks(payload: &serde_json::Value) -> String {
    let outcome = payload["outcome"].as_str().unwrap_or("?");
    match outcome {
        "wired" | "already_wired" => {
            let gate = &payload["gate_dry_run"];
            let gate_line = format!(
                "  gate dry-run: {} — {}",
                if gate["passed"].as_bool().unwrap_or(false) {
                    "passed"
                } else {
                    "FAILED"
                },
                gate["summary"].as_str().unwrap_or("?")
            );
            format!(
                "hooks: {} — {} (stage {})\n{}",
                outcome,
                payload["command"].as_str().unwrap_or("?"),
                payload["stage"].as_str().unwrap_or("?"),
                gate_line
            )
        }
        _ => format!("hooks: {outcome}"),
    }
}

/// Human summary for `spk skill install` (add-skill-pack §4): target,
/// written paths, and the pack hash the doctor staleness check
/// recomputes.
pub fn skill_install(payload: &serde_json::Value) -> String {
    let target = payload["target"].as_str().unwrap_or("?");
    let paths: Vec<&str> = payload["paths"]
        .as_array()
        .map(|a| a.iter().filter_map(|p| p.as_str()).collect())
        .unwrap_or_default();
    format!(
        "skill: installed {} file(s) to {} (pack hash {})",
        paths.len(),
        target,
        payload["pack_content_hash"].as_str().unwrap_or("?")
    )
}

/// Human summary for `spk archive-companion` (dual-format layer
/// preserved through the archive round-trip).
pub fn archive_companion(payload: &serde_json::Value) -> String {
    let change_id = payload["change_id"].as_str().unwrap_or("?");
    let restored = payload["restored"].as_array().cloned().unwrap_or_default();
    let verb = if payload["dry_run"].as_bool().unwrap_or(false) {
        "would restore"
    } else {
        "restored"
    };
    let ran = if payload["openspec_ran"].as_bool().unwrap_or(false) {
        "openspec archive ran"
    } else {
        "openspec archive skipped (already archived or dry-run)"
    };
    let paths: Vec<String> = restored
        .iter()
        .filter_map(|p| p.as_str().map(str::to_string))
        .collect();
    let sidecars = payload["sidecars"].as_array().cloned().unwrap_or_default();
    let sidecar_note = if sidecars.is_empty() {
        String::new()
    } else {
        format!("; {} layer.md sidecar(s) consumed", sidecars.len())
    };
    if paths.is_empty() {
        format!(
            "archive-companion: {change_id} — {ran}, {verb}: nothing (no spec deltas){sidecar_note}"
        )
    } else {
        format!(
            "archive-companion: {change_id} — {ran}, {verb} {} file(s):\n{}{sidecar_note}",
            paths.len(),
            paths
                .iter()
                .map(|p| format!("  {p}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::DanglingRef;
    use serde_json::json;

    #[test]
    fn archive_companion_human_summary() {
        let payload = json!({
            "change_id": "add-x",
            "openspec_ran": true,
            "archive_dir": "openspec/changes/archive/2026-10-01-add-x",
            "restored": ["openspec/specs/c/spec.md"],
            "dry_run": false,
        });
        let text = archive_companion(&payload);
        assert!(text.contains("add-x"));
        assert!(text.contains("restored 1 file(s)"));
        assert!(text.contains("openspec/specs/c/spec.md"));
    }

    #[test]
    fn lint_text_carries_rule_ids_and_counts() {
        let report = LintReport {
            files_linted: 2,
            issues: vec![crate::lint::Issue::new(
                "ears_syntax",
                "specs/x.md",
                "statement must be an EARS pattern",
            )],
            warnings: vec![],
            checklists_declared: 0,
            packs: vec![],
        };
        let text = lint(&report);
        assert!(
            text.starts_with("lint: 2 file(s) linted, 1 finding(s)"),
            "{text}"
        );
        assert!(text.contains("specs/x.md [linter.ears_syntax]"), "{text}");
        assert!(text.contains("statement must be an EARS pattern"), "{text}");
    }

    #[test]
    fn graph_text_names_dangling_refs() {
        let report = GraphReport {
            files: 1,
            nodes: 3,
            edges: vec![],
            dangling: vec!["nowhere.void".to_string()],
            dangling_refs: vec![DanglingRef {
                file: "nowhere".into(),
                anchor: "nowhere.void".into(),
                column: "constraints.traces_to".into(),
                target: "nowhere.void".into(),
            }],
            violations: vec![],
            supersedes_cycles: vec![],
            fan_in: Default::default(),
            fan_out: Default::default(),
            external_boundaries: vec![],
            intents: vec![],
        };
        let text = graph(&report);
        assert!(text.contains("1 dangling"), "{text}");
        assert!(text.contains("dangling: nowhere.void"), "{text}");
    }

    #[test]
    fn payload_formatters_render_from_envelope_values() {
        let compile_payload = json!({
            "files_compiled": 1,
            "files_failed": 1,
            "compiled": [{"file": "a.md", "id": "a.x", "written": ["a.toml"]}],
            "failed": [{"file": "b.md", "id": "b.y", "stage": "model_to_tla", "message": "boom"}],
        });
        let text = compile(&compile_payload);
        assert!(text.contains("compile: 1 compiled, 1 failed"), "{text}");
        assert!(text.contains("a.md [a.x] → a.toml"), "{text}");
        assert!(text.contains("FAILED at model_to_tla: boom"), "{text}");

        let mc_payload = json!({
            "files_checked": 1,
            "files_failed": 0,
            "checked": [{"file": "a.md", "id": "a.x", "outcome": "exploration_only", "states_explored": 7, "written": "a.check.json"}],
        });
        let text = model_check(&mc_payload);
        assert!(text.contains("exploration_only"), "{text}");
        assert!(text.contains("7 states explored"), "{text}");

        let v_payload = json!({
            "files_verified": 1,
            "files_blocked": 1,
            "verified": [{"file": "a.md", "id": "a.x", "status": "verified"}],
            "blocked": [{"file": "b.md", "id": "b.y", "status": "properties_failed", "message": "prop boom"}],
        });
        let text = verify(&v_payload);
        assert!(text.contains("a.md [a.x]: verified"), "{text}");
        assert!(text.contains("properties_failed — prop boom"), "{text}");

        let d_payload = json!({
            "mode": "self_hosting",
            "format_revision": "specodelic.md Revision 8",
            "checks": [["mode", "self_hosting"], ["specs/ directory", "ok"]],
        });
        let text = doctor(&d_payload);
        assert!(text.contains("doctor: mode self_hosting"), "{text}");
        assert!(text.contains("\n  specs/ directory: ok"), "{text}");
    }

    #[test]
    fn trust_base_lines_count_per_kind_and_truncate() {
        // 4.6: per-kind counts, the first ten members in the ledger's
        // deterministic order, truncation stated; the JSON keeps every
        // member and the renderer only ever reads the envelope value.
        let mut members = vec![];
        for i in 1..=11 {
            members.push(
                json!({"id": format!("adv{i:02}"), "kind": "advisory_constraint", "source": "tlt"}),
            );
        }
        members.push(json!({"id": "t", "kind": "prose_only_guard", "source": "tlt"}));
        let payload = json!({
            "files_checked": 1,
            "files_failed": 0,
            "checked": [{
                "file": "a.md", "id": "a.x", "outcome": "exploration_only",
                "states_explored": 1, "written": "a.check.json",
                "trust_base": {"trust_base_schema_version": 1, "unverified_claims": members, "assumed": []},
            }],
        });
        let text = model_check(&payload);
        assert!(text.contains("advisory_constraint: 11"), "{text}");
        assert!(text.contains("prose_only_guard: 1"), "{text}");
        assert!(text.contains("truncated"), "states the truncation: {text}");
        for i in 1..=10 {
            assert!(text.contains(&format!("adv{i:02}")), "adv{i:02}: {text}");
        }
        assert!(
            !text.contains("adv11"),
            "only the first ten members render: {text}"
        );
    }

    #[test]
    fn trust_base_lines_render_the_empty_ledger_and_small_lists() {
        // 4.8/4.5: an empty ledger still renders (never omitted), and a
        // small mixed ledger is not truncated — verify's entry view
        // renders the same way.
        let empty = json!({
            "files_checked": 1, "files_failed": 0,
            "checked": [{"file": "a.md", "id": "a.x", "outcome": "no_counterexample", "states_explored": 1, "written": "a.check.json",
                "trust_base": {"trust_base_schema_version": 1, "unverified_claims": [], "assumed": []}}],
        });
        let text = model_check(&empty);
        assert!(text.contains("trust base"), "{text}");
        assert!(
            !text.contains("truncated"),
            "no truncation under the cap: {text}"
        );

        let small = json!({
            "files_checked": 1, "files_failed": 0,
            "checked": [{"file": "a.md", "id": "a.x", "outcome": "no_counterexample", "states_explored": 1, "written": "a.check.json",
                "trust_base": {"trust_base_schema_version": 1,
                    "unverified_claims": [{"id": "kp", "kind": "prose_only_invariant", "source": "tlv"}],
                    "assumed": [{"id": "t", "kind": "prose_only_guard", "source": "tlv"}]}}],
        });
        let text = model_check(&small);
        assert!(text.contains("prose_only_invariant: kp"), "{text}");
        assert!(text.contains("prose_only_guard: t"), "{text}");
        assert!(!text.contains("truncated"), "{text}");

        let v_payload = json!({
            "files_verified": 0, "files_blocked": 1,
            "verified": [],
            "blocked": [{"file": "a.md", "id": "a.x", "status": "model_not_clean", "message": "m",
                "trust_base": {"trust_base_schema_version": 1,
                    "unverified_claims": [{"id": "kp", "kind": "prose_only_invariant", "source": "tlv"}],
                    "assumed": []}}],
        });
        let v_text = verify(&v_payload);
        assert!(
            v_text.contains("prose_only_invariant: kp"),
            "verify's human view names the member: {v_text}"
        );
    }

    #[test]
    fn debug_markers_never_appear() {
        // The whole point (specodelic-7rr item 3): no Rust Debug shapes.
        for text in [
            lint(&LintReport::default()),
            graph(&GraphReport {
                files: 0,
                nodes: 0,
                edges: vec![],
                dangling: vec![],
                dangling_refs: vec![],
                violations: vec![],
                supersedes_cycles: vec![],
                fan_in: Default::default(),
                fan_out: Default::default(),
                external_boundaries: vec![],
                intents: vec![],
            }),
            compile(&json!({"files_compiled": 0, "files_failed": 0})),
            model_check(&json!({"files_checked": 0, "files_failed": 0})),
            verify(&json!({"files_verified": 0, "files_blocked": 0})),
            doctor(&json!({"mode": "consumer", "checks": []})),
        ] {
            for marker in ["Object {", "Report {", "Issue {", "String("] {
                assert!(!text.contains(marker), "Debug marker {marker:?} in: {text}");
            }
        }
    }
}
