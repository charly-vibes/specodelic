//! Per-file checker families (split from mod.rs — specodelic-g17
//! file_lines ratchet): frontmatter, referential, model, failure_shape,
//! ears, and schema-shape rules.

use std::collections::{BTreeMap, BTreeSet};

use super::super::spec::Spec;
use super::graph::rows;
use super::{Issue, Report};
use crate::conform::ScenarioTrace;
use crate::ears;
use crate::guide;

pub(crate) fn lint_schema_shape_family(spec: &Spec, corpus: &[Spec], report: &mut Report) {
    let fiber = crate::packs::active_fiber_kinds(spec, corpus);
    let fiber_kinds: Vec<&str> = fiber.iter().map(String::as_str).collect();
    let constraint_closed =
        |k: &str| crate::guide::CONSTRAINT_KINDS.contains(&k) || fiber_kinds.contains(&k);
    let property_closed =
        |k: &str| crate::guide::PROPERTY_KINDS.contains(&k) || fiber_kinds.contains(&k);
    let file_id = &spec.intent.id;
    // row_shape_closed — every row's field set is closed (the kinds.md
    // `*_row_shape` constraints, decided against the Schema-as-data's
    // reference columns).
    super::row_shape::lint_row_shape(spec, corpus, report);
    for c in &spec.constraints {
        if !constraint_closed(c.kind.as_deref().unwrap_or("")) {
            report.issues.push(Issue::new(
                "constraint_kind_closed",
                file_id.clone(),
                format!(
                    "constraint `{}` has kind `{}` — outside the closed set {{{}}} (kinds.md constraint_row_shape)",
                    c.id,
                    c.kind.as_deref().unwrap_or(""),
                    crate::guide::CONSTRAINT_KINDS.join(", ")
                ),
            ));
        }
    }
    for p in &spec.properties {
        if !property_closed(p.kind.as_deref().unwrap_or("")) {
            report.issues.push(Issue::new(
                "property_kind_closed",
                file_id.clone(),
                format!(
                    "property `{}` has kind `{}` — outside the closed set {{{}}} (kinds.md property_row_shape)",
                    p.id,
                    p.kind.as_deref().unwrap_or(""),
                    crate::guide::PROPERTY_KINDS.join(", ")
                ),
            ));
        }
    }
}

/// `linter-coverage.md` — the compile gate ([[specodelic.coverage]]):
/// every constraint needs a deriving property. NOT one of the six
/// Checker Ownership checkers — the orchestrator runs it as compile's
/// gate, never as part of the lint gate.
pub(crate) fn file_label(spec: &Spec) -> String {
    spec.path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| format!("<{}>", spec.intent.id))
}

/// The expected frontmatter id for a file path (Revision 18,
/// specodelic-mcy; Revision 19 sidecar arm, add-delta-layer-sidecar): a
/// file named `spec.md` derives its id from the PARENT DIRECTORY name
/// (`-` maps to `.`, `_` literal) — single-tree spec authoring needs no
/// `id: spec`; a file named `layer.md` derives the parent-directory id
/// plus a `.layer` suffix (the change-delta layer sidecar); any other
/// file derives from its own stem. A bare `spec.md` with no parent
/// directory falls back to the stem (`spec`).
pub(crate) fn expected_id_from_path(path: &std::path::Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if let Some(dir) = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
    {
        if stem == "spec" {
            return dir.replace('-', ".");
        }
        if stem == "layer" {
            return format!("{}.layer", dir.replace('-', "."));
        }
    }
    stem.replace('-', ".")
}

/// Checker-family slice of [`lint_one`]: the file-structure gate
/// (openspec/specs/specodelic/spec.md Checker Ownership, `linter-frontmatter.md`).
/// Attribution note: `dual_format_valid`/`requirement_drift` rode this
/// family until Revision 19 retired them with the mirror they policed
/// (add-delta-layer-sidecar) — the family keeps frontmatter_valid +
/// id_matches_file only.
pub(crate) fn lint_frontmatter_family(spec: &Spec, report: &mut Report) {
    let file = file_label(spec);

    // frontmatter_valid — kind must be in the closed intent-kind set
    // (parse already required the fields).
    if !guide::INTENT_KINDS.contains(&spec.intent.kind.as_str()) {
        report.issues.push(Issue::new(
            "frontmatter_valid",
            file.clone(),
            format!(
                "frontmatter kind is `{}`, must be `intent`",
                spec.intent.kind
            ),
        ));
    }

    // id_matches_file — frontmatter.id == expected_id_from_path(path):
    // stem-derived for ordinary files, parent-dir-derived for spec.md
    // (Revision 18, specodelic-mcy).
    if let Some(path) = &spec.path {
        let expected = expected_id_from_path(path);
        if spec.intent.id != expected {
            report.issues.push(Issue::new("id_matches_file", file.clone(), format!(
                    "frontmatter id `{}` does not match filename (expected `{}` — `-` maps to `.` in id; `_` is literal; a `spec.md` file derives its id from its parent directory)",
                    spec.intent.id, expected
                )));
        }
    }

    // Revision 19 (add-delta-layer-sidecar): the dual-format delta class
    // retired — `dual_format_valid` and `requirement_drift` (this family's
    // former pairing/drift arms) are gone with the `## Requirements`
    // mirror they policed; plain deltas carry the openspec grammar only
    // and the layer rides beside them in a `layer.md` sidecar. The family
    // keeps its file-structure core: frontmatter_valid + id_matches_file
    // (now with the `layer.md` sidecar arm).
}

/// Checker-family slice: `linter-referential_integrity.md`'s per-file
/// rule (`unique_id`; the corpus rules `total_refs`/`no_self_ref` live
/// in [`lint_references`], invoked by the same checker).
pub(crate) fn lint_referential_family(spec: &Spec, report: &mut Report) {
    let file = file_label(spec);

    // unique_id — every row id in the file is unique.
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for (table, row) in rows(spec) {
        if let Some(first_table) = seen.insert(row.id.as_str(), table) {
            report.issues.push(Issue::new(
                "unique_id",
                file.clone(),
                format!("duplicate id `{}` (in {first_table} and {table})", row.id),
            ));
        }
    }
}

/// Checker-family slice: `linter-model_shape.md`'s per-file rules.
pub(crate) fn lint_model_family(spec: &Spec, report: &mut Report) {
    let file = file_label(spec);

    // guard_required — every transition's guard is present.
    for t in &spec.transitions {
        if t.guard.is_none() {
            report.issues.push(Issue::new(
                "guard_required",
                file.clone(),
                format!(
                    "transition `{}` has an empty guard — every guard must be non-null",
                    t.id
                ),
            ));
        }
    }

    // model_present — States list and Transitions table both exist.
    if spec.states.is_empty() || spec.transitions.is_empty() {
        report.issues.push(Issue::new("model_present", file.clone(), format!(
                "Model section incomplete: {} states, {} transitions — both a States list and a Transitions table must exist",
                spec.states.len(),
                spec.transitions.len()
            )));
    }

    // every_state_used — a declared state no transition reaches is
    // machinery the model can never enter or leave (specs/
    // linter-model_shape.md).
    let state_ids: BTreeSet<&str> = spec.states.iter().map(|s| s.id.as_str()).collect();
    let used: BTreeSet<&str> = spec
        .transitions
        .iter()
        .flat_map(|t| [t.from.as_str(), t.to.as_str()])
        .collect();
    for sid in &spec.states {
        if !spec.transitions.is_empty() && !used.contains(sid.id.as_str()) {
            report.issues.push(Issue::new(
                "every_state_used",
                file.clone(),
                format!(
                    "state `{}` is declared but no transition enters or leaves it — every state must appear as from or to in at least one transition",
                    sid.id
                ),
            ));
        }
    }

    // every_transition_valid — from/to must name declared states; a
    // dangling `to` makes the model-checker simulate a different graph
    // than the author wrote.
    for t in &spec.transitions {
        for (label, endpoint) in [("from", &t.from), ("to", &t.to)] {
            if !state_ids.contains(endpoint.as_str()) {
                report.issues.push(Issue::new(
                    "every_transition_valid",
                    file.clone(),
                    format!(
                        "transition `{}` has {label} `{}` — not a declared state (states: {:?})",
                        t.id,
                        endpoint,
                        state_ids.iter().copied().collect::<Vec<_>>()
                    ),
                ));
            }
        }
    }
}

/// The recorded carve-out list (openspec/specs/linter-failure_shape/spec.md Notes):
/// exactly orchestrate.md's stage-fail transitions. That file's Notes
/// decline to restate upstream files' logic as guard-citable rows, so
/// these guards stay prose — membership here is CHECKED data, never an
/// assumption: a zero-citation failure guard anywhere else is a finding.
const GUARD_CARVEOUT_FILE: &str = "orchestrate";
const GUARD_CARVEOUT_TRANSITIONS: &[&str] = &[
    "lint_fail",
    "compile_fail",
    "model_check_fail",
    "verify_fail",
];

/// Checker-family slice: `linter-failure_shape.md`'s three rules
/// (specodelic-ct5) — the tier-2 half of the error contract
/// (`errors.md`'s enforcement_routed row). Everything is graph-decidable
/// per file from the same derivation the
/// `failure_terminals_emit_labeled_errors` fixture pins at corpus
/// altitude (tests/cli.rs); nothing here reads prose.
///
/// v1 scope is failure terminals only — `model_check.md`'s `timed_out`
/// and `exploration_only` are the stated non-goal (the exit-code
/// mapping question is deferred at `errors.md`'s `exit_code_mapping`).
pub(crate) fn lint_failure_shape_family(spec: &Spec, report: &mut Report) {
    let file = file_label(spec);
    let file_id = spec.intent.id.as_str();
    let declared: BTreeSet<&str> = spec.states.iter().map(|s| s.id.as_str()).collect();
    // The failure-state test stays on the STATE segment: a node id is
    // `<file-id>.<state-id>` and a file id may itself contain
    // "failure" (linter.failure_shape) — within a Spec the state ids
    // are already local.
    let is_fail_state = |s: &str| s.contains("fail");

    // A transition's citation set: the sorted, deduped [[link]] targets
    // in its guard cell (the graph's transitions.guard edges).
    let citations = |tid: &str| -> Vec<String> {
        let mut v: Vec<String> = spec
            .links
            .iter()
            .filter(|l| l.field == "transitions" && l.column == "guard" && l.source == tid)
            .map(|l| l.target.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    };
    // A state's emitted labels: the targets of its states.emits edges.
    let emits = |sid: &str| -> Vec<String> {
        spec.links
            .iter()
            .filter(|l| l.field == "states" && l.column == "emits" && l.source == sid)
            .map(|l| l.target.clone())
            .collect()
    };
    // A label is file-owned when it names a Constraint row of THIS file:
    // either the full file-namespaced spelling (`<file-id>.<row-id>`) or
    // the bare row id. Returns the row so kind and id can be checked.
    let owned_error_row = |target: &str| -> Option<&crate::spec::Row> {
        let rest = target
            .strip_prefix(&format!("{file_id}."))
            .unwrap_or(target);
        spec.constraints.iter().find(|c| c.id == rest)
    };

    let inbound: BTreeSet<&str> = spec.transitions.iter().map(|t| t.to.as_str()).collect();
    let outbound: BTreeSet<&str> = spec.transitions.iter().map(|t| t.from.as_str()).collect();

    // terminal_states_emit — every failure terminal (inbound transitions,
    // no outbound transitions, fail-named state) emits exactly one
    // file-owned effect Constraint.
    for st in &spec.states {
        if !inbound.contains(st.id.as_str())
            || outbound.contains(st.id.as_str())
            || !is_fail_state(&st.id)
        {
            continue;
        }
        let targets = emits(&st.id);
        if targets.is_empty() {
            report.issues.push(Issue::new(
                "terminal_states_emit",
                file.clone(),
                format!(
                    "failure terminal `{}` emits nothing — a mute failure terminal is a finding; add an emits edge to a file-owned effect Constraint: `- {} (emits: [[{file_id}.<label>]])`",
                    st.id, st.id
                ),
            ));
            continue;
        }
        if targets.len() > 1 {
            report.issues.push(Issue::new(
                "terminal_states_emit",
                file.clone(),
                format!(
                    "failure terminal `{}` emits {} labels ({:?}) — exactly one labeled error per failure state; split distinct failure classes into their own states",
                    st.id,
                    targets.len(),
                    targets
                ),
            ));
            continue;
        }
        let target = &targets[0];
        let Some(row) = owned_error_row(target) else {
            report.issues.push(Issue::new(
                "terminal_states_emit",
                file.clone(),
                format!(
                    "failure terminal `{}` emits `{target}` — not a file-owned Constraint; error labels name their owning file: `[[{file_id}.<label>]]`",
                    st.id
                ),
            ));
            continue;
        };
        if row.kind.as_deref() != Some("effect") {
            report.issues.push(Issue::new(
                "terminal_states_emit",
                file.clone(),
                format!(
                    "failure terminal `{}` emits `{target}` (kind {:?}) — a failure terminal must emit an effect Constraint (errors.md failure_state_emits)",
                    st.id,
                    row.kind.as_deref().unwrap_or("none")
                ),
            ));
        }
    }

    // error_labels_unique — no two emitted error Constraints share a
    // variant head (the label's last `.` segment). Cross-file collisions
    // are structurally impossible by errors.md's error_expr_shape; this
    // per-file check exists so a future format change cannot silently
    // drop the namespacing law.
    {
        let mut by_head: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for st in &spec.states {
            for target in emits(&st.id) {
                if owned_error_row(&target).is_none() {
                    continue; // terminal_states_emit already owns this finding
                }
                let head = target.rsplit('.').next().unwrap_or(&target).to_string();
                by_head.entry(head).or_default().push(target);
            }
        }
        for (head, labels) in &by_head {
            if labels.len() > 1 {
                report.issues.push(Issue::new(
                    "error_labels_unique",
                    file.clone(),
                    format!(
                        "error labels {labels:?} share variant head `{head}` — labels are file-id-namespaced (errors.md error_expr_shape); rename one row so each head is unique within the file",
                    ),
                ));
            }
        }
    }

    // guard_negation_total — every failure transition (its `to` is a
    // declared fail-named state) either cites exactly the union of its
    // success siblings' citation sets (the negated disjunction), or is on
    // the recorded carve-out list. A zero-citation failure guard off the
    // list is a finding, never a silent pass.
    let to_state: BTreeMap<&str, &str> = spec
        .transitions
        .iter()
        .map(|t| (t.id.as_str(), t.to.as_str()))
        .collect();
    let from_state: BTreeMap<&str, &str> = spec
        .transitions
        .iter()
        .map(|t| (t.id.as_str(), t.from.as_str()))
        .collect();
    for t in &spec.transitions {
        if !declared.contains(t.to.as_str()) || !is_fail_state(&t.to) {
            continue;
        }
        let c = citations(&t.id);
        if c.is_empty() {
            let carved_out = file_id == GUARD_CARVEOUT_FILE
                && GUARD_CARVEOUT_TRANSITIONS.contains(&t.id.as_str());
            if !carved_out {
                report.issues.push(Issue::new(
                    "guard_negation_total",
                    file.clone(),
                    format!(
                        "failure transition `{}` cites nothing and is not on the carve-out list ({}'s stage-fails) — cite the union of its success siblings' citation sets, or record a carve-out in linter-failure_shape.md",
                        t.id, GUARD_CARVEOUT_FILE
                    ),
                ));
            }
            continue;
        }
        let src = from_state.get(t.id.as_str()).copied().unwrap_or(&t.from);
        let siblings: Vec<&&str> = to_state
            .iter()
            .filter(|(id, to)| from_state.get(*id).copied() == Some(src) && !is_fail_state(to))
            .map(|(id, _)| id)
            .collect();
        if siblings.is_empty() {
            report.issues.push(Issue::new(
                "guard_negation_total",
                file.clone(),
                format!(
                    "failure transition `{}` has no success sibling from `{src}` — nothing to negate, so its citations cannot be verified; add the success transition it negates",
                    t.id
                ),
            ));
            continue;
        }
        let mut want: Vec<String> = siblings.iter().flat_map(|s| citations(s)).collect();
        want.sort();
        want.dedup();
        if c != want {
            report.issues.push(Issue::new(
                "guard_negation_total",
                file.clone(),
                format!(
                    "failure transition `{}` cites {:?} but its success siblings cite {:?} — the negated disjunction cites exactly the union of its branches' citation sets (errors.md guard_negation_typed)",
                    t.id, c, want
                ),
            ));
        }
    }
}

/// Checker-family slice: `linter-ears_syntax.md`'s rules (statement
/// pattern plus the id-shape rules `no_conjoined_id`/
/// `no_universal_in_id`).
pub(crate) fn lint_ears_family(spec: &Spec, report: &mut Report) {
    let file = file_label(spec);

    // ears_syntax — the intent statement matches one of the 5 EARS patterns.
    if ears::classify(&spec.intent.statement).is_none() {
        let hint = if !ears::has_shall(&spec.intent.statement) {
            "no imperative `SHALL` found (`has_shall`)"
        } else {
            "does not match any of: Ubiquitous / Event-Driven / State-Driven / Unwanted-Behavior / Optional-Feature"
        };
        report.issues.push(Issue::new(
            "ears_syntax",
            file.clone(),
            format!("intent statement {hint}"),
        ));
    }

    // no_conjoined_id / no_universal_in_id — checked on the id token.
    // Scope: capability ids (the Intent id). The rules' own examples are
    // intent-style ids (`order.cancel_and_refund`, `order.always_validate`);
    // checker row ids like `every_state_used` describe checks, not
    // capabilities, and the corpus relies on that distinction.
    {
        let (label, id) = ("intent", spec.intent.id.as_str());
        let tokens: Vec<String> = id
            .split(['.', '_', '-'])
            .map(|t| t.to_lowercase())
            .collect();
        if tokens.iter().any(|t| t == "and" || t == "or") {
            report.issues.push(Issue::new(
                "no_conjoined_id",
                file.clone(),
                format!("{label} id `{id}` encodes two capabilities joined by and/or"),
            ));
        }
        if tokens
            .iter()
            .any(|t| matches!(t.as_str(), "all" | "every" | "any" | "always" | "never"))
        {
            report.issues.push(Issue::new(
                "no_universal_in_id",
                file.clone(),
                format!(
                    "{label} id `{id}` contains a universal token (all/every/any/always/never)"
                ),
            ));
        }
    }
}

/// specodelic-pxjn's saturation threshold, pinned as ONE named ratio: a
/// binding whose `verifies` cell cites MORE than 40% of the file's
/// Constraint rows is uninformative. The exact integer comparison is
/// `distinct_cited * NUMERATOR > total * DENOMINATOR` — never floats.
/// Small-file behavior follows from the same comparison: a file with
/// 1–2 Constraint rows makes ANY own-constraint citation saturating;
/// from 3 rows on a single citation is clean.
const UNINFORMATIVE_VERIFIES_NUMERATOR: u64 = 5;
const UNINFORMATIVE_VERIFIES_DENOMINATOR: u64 = 2;

/// Does `target` cite the own-file row `id` — bare (`id`),
/// file-qualified (`<intent-id>.id`), or a member of either
/// (`id.member`, `<intent-id>.id.member`)? The ONE join the coverage
/// rule and the saturation guard read their citations through.
fn cites_own_row(spec: &Spec, target: &str, id: &str) -> bool {
    if target == id || target.starts_with(&format!("{id}.")) {
        return true;
    }
    match target.strip_prefix(&format!("{}.", spec.intent.id)) {
        Some(rest) => rest == id || rest.starts_with(&format!("{id}.")),
        None => false,
    }
}

/// The DISTINCT ids of the file's own Constraint rows that one binding
/// row's `column` cell cites — the shared binding walk under the
/// coverage rule and the saturation guard's verifies arm.
fn cited_own_constraints(spec: &Spec, row_id: &str, column: &str) -> BTreeSet<String> {
    spec.links
        .iter()
        .filter(|l| l.field == "scenario_bindings" && l.column == column && l.source == row_id)
        .filter_map(|l| {
            spec.constraints
                .iter()
                .map(|c| c.id.as_str())
                .find(|cid| cites_own_row(spec, &l.target, cid))
                .map(str::to_string)
        })
        .collect()
}

/// The DISTINCT ids of the file's own Transitions that one binding
/// row's `column` cell cites — the saturation guard's on arm.
fn cited_own_transitions(spec: &Spec, row_id: &str, column: &str) -> BTreeSet<String> {
    spec.links
        .iter()
        .filter(|l| l.field == "scenario_bindings" && l.column == column && l.source == row_id)
        .filter_map(|l| {
            spec.transitions
                .iter()
                .map(|t| t.id.as_str())
                .find(|tid| cites_own_row(spec, &l.target, tid))
                .map(str::to_string)
        })
        .collect()
}

/// Checker-family slice: `linter-scenario_bindings.md`'s per-file rules
/// (Revision 23, ticket specodelic-lksd) plus the pxjn coverage gate.
/// The labeled rules walk binding rows only in files carrying the table
/// (lazy adoption: no table, no rows — but exactly ONE file-level hint,
/// the pxjn rollout meter); resolution and target-kind stay
/// `total_refs` / `ref_kind_compatible`'s beat — this family never
/// re-reports them. All pxjn findings are advisory: warnings channel,
/// exit 0, never `issues`.
pub(crate) fn lint_scenario_bindings_family(spec: &Spec, corpus: &[Spec], report: &mut Report) {
    let file = file_label(spec);

    // scenario_binding_table_absent — the rollout meter (pxjn): a file
    // with NO table gets exactly ONE file-level advisory hint. This
    // deliberately ends lksd's zero-findings day 0; the warnings
    // channel keeps exit 0 and the lint baseline gate green.
    if spec.scenario.bindings.is_empty() {
        report.warnings.push(Issue::new(
            "scenario_binding_table_absent",
            file,
            "file declares no `Scenario bindings` table (h3 under `## Requirements` or a trailing h2 — Revision 24 accepts both) — its scenarios are unbound prose; declare the table and bind each `#### Scenario:` heading to the model rows it exercises (advisory rollout hint — the scenario coverage gate, ticket specodelic-pxjn)",
        ));
        return;
    }

    // scenario_binding_targets_declared_scenario — every binding row's
    // id is the slug of exactly one own `#### Scenario:` heading (the
    // slugs the parser recorded under the ONE pinned canonicalization).
    for row in &spec.scenario.bindings {
        let matches: Vec<&String> = spec
            .scenario
            .slugs
            .iter()
            .filter(|s| **s == row.id)
            .collect();
        match matches.len() {
            1 => {}
            0 => report.issues.push(Issue::new(
                "scenario_binding_targets_declared_scenario",
                file.clone(),
                format!(
                    "binding row `{}` matches no `#### Scenario:` heading of this file ({} declared) — a binding that names no declared scenario is a silent no-op (Revision 23)",
                    row.id,
                    spec.scenario.slugs.len()
                ),
            )),
            _ => {
                let named: Vec<&str> = spec
                    .scenario
                    .titles
                    .iter()
                    .zip(spec.scenario.slugs.iter())
                    .filter(|(_, s)| **s == row.id)
                    .map(|(t, _)| t.as_str())
                    .collect();
                report.issues.push(Issue::new(
                    "scenario_binding_targets_declared_scenario",
                    file.clone(),
                    format!(
                        "binding row `{}` matches {} `#### Scenario:` headings sharing the slug — {} — name the headings apart; a silent double-bind is ambiguous (Revision 23)",
                        row.id,
                        matches.len(),
                        named
                            .iter()
                            .map(|t| format!("`{t}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ))
            }
        }
    }

    // scenario_binding_status_closed — the binding row's optional
    // `status` cell is a closed vocabulary {draft, confirmed}
    // (Revision 24, ticket specodelic-ebdg): the absent cell is
    // `draft`, and the scenario card grades this cell into its
    // confidence tiers, so an out-of-vocabulary value cannot record
    // provenance and would silently read as `unconfirmed`. Like the
    // other closed vocabularies (constraint_kind_closed), a
    // misspelling is an Issue, not an advisory.
    for row in &spec.scenario.bindings {
        let Some(status) = row.cells.get("status") else {
            continue;
        };
        let status = status.trim();
        // An empty cell (`|  |`) is the absent cell, not a value —
        // absent is draft by the Revision 24 pin.
        if status.is_empty() || status == "draft" || status == "confirmed" {
            continue;
        }
        report.issues.push(Issue::new(
            "scenario_binding_status_closed",
            file.clone(),
            format!(
                "binding row `{}` carries status `{status}` — the closed vocabulary is {{draft, confirmed}} and the absent cell is draft; the scenario card grades this cell into its confidence tiers, so an out-of-vocabulary value silently reads as unconfirmed (Revision 24; ticket specodelic-ebdg)",
                row.id
            ),
        ));
    }

    // scenario_binding_refs_own_file — every binding-cell link resolves
    // in the binding row's OWN file. A target that resolves nowhere is
    // total_refs' beat (dangling) or metasyntactic; a wrong-kind target
    // is ref_kind_compatible's. One finding per distinct breach.
    let mut reported: BTreeSet<(String, String, String)> = BTreeSet::new();
    for link in &spec.links {
        if link.field != "scenario_bindings" {
            continue;
        }
        if spec.resolves_locally(&link.target) {
            continue;
        }
        let defined_elsewhere = corpus.iter().any(|other| {
            !std::ptr::eq(other, spec)
                && other
                    .defined_ids()
                    .iter()
                    .any(|id| *id == link.target || link.target.starts_with(&format!("{id}.")))
        });
        if !defined_elsewhere {
            continue;
        }
        let key = (
            link.source.clone(),
            link.column.clone(),
            link.target.clone(),
        );
        if !reported.insert(key) {
            continue;
        }
        report.issues.push(Issue::new(
            "scenario_binding_refs_own_file",
            file.clone(),
            format!(
                "binding row `{}` cites `[[{}]]` in its `{}` cell — the target resolves only in another file; binding cells are own-file scoped (Revision 23): cite the file-qualified row of THIS file",
                link.source, link.target, link.column
            ),
        ));
    }

    // ---- specodelic-pxjn advisories (warnings channel, never issues) ----

    // scenario_binding_unbound_scenario — in a file WITH the table,
    // every declared scenario with no binding row gets exactly one
    // advisory hint naming the slug.
    for slug in &spec.scenario.slugs {
        if spec.scenario.bindings.iter().any(|row| row.id == *slug) {
            continue;
        }
        report.warnings.push(Issue::new(
            "scenario_binding_unbound_scenario",
            file.clone(),
            format!(
                "scenario `{slug}` has no binding row in this file's `Scenario bindings` table — the scenario is prose with no model claim (advisory; ticket specodelic-pxjn)"
            ),
        ));
    }

    // scenario_binding_covers_constraint + scenario_binding_uninformative
    // — one shared walk over the binding rows.
    let constraint_count = spec.constraints.len() as u64;
    for row in &spec.scenario.bindings {
        let cited = cited_own_constraints(spec, &row.id, "verifies");

        // Coverage (FILE-SCOPED v1): the verifies ∩ own-file Constraint
        // rows must be non-empty — an empty verifies or a states-only
        // binding leaves the compliance claim unchecked. Anti-goal
        // (pinned): citing an UNRELATED own constraint silences this
        // advisory by construction — file-scope precision is a known
        // accepted v1 weakness; requirement-scoped matching is ticket
        // specodelic-dsyk.
        if cited.is_empty() {
            report.warnings.push(Issue::new(
                "scenario_binding_covers_constraint",
                file.clone(),
                format!(
                    "binding row `{}` cites no Constraint row of this file in its `verifies` cell — the scenario's compliance claim is unchecked (advisory; ticket specodelic-pxjn; requirement-scoped matching is ticket specodelic-dsyk)",
                    row.id
                ),
            ));
        }

        // Saturation guard: MORE than 40% of the file's Constraint rows
        // cited (pinned integer comparison `distinct * 5 > total * 2`),
        // or the on cell citing EVERY declared Transition of the
        // file's Model (a non-empty Model; an empty on cell never
        // fires). One advisory per row, whichever arms fire.
        let verifies_saturated = cited.len() as u64 * UNINFORMATIVE_VERIFIES_NUMERATOR
            > constraint_count * UNINFORMATIVE_VERIFIES_DENOMINATOR;
        let transitions_declared = spec.transitions.len();
        let on_saturated = transitions_declared > 0
            && cited_own_transitions(spec, &row.id, "on").len() == transitions_declared;
        if verifies_saturated || on_saturated {
            let why = if verifies_saturated && on_saturated {
                "its `verifies` cell cites more than 40% of this file's Constraint rows AND its `on` cell cites every declared Transition".to_string()
            } else if verifies_saturated {
                format!(
                    "its `verifies` cell cites {} of this file's {constraint_count} Constraint rows — more than the 40% saturation threshold",
                    cited.len()
                )
            } else {
                "its `on` cell cites every declared Transition of this file's Model".to_string()
            };
            report.warnings.push(Issue::new(
                "scenario_binding_uninformative",
                file.clone(),
                format!(
                    "binding row `{}` is uninformative: {why} — a binding that claims everything checks nothing (advisory; ticket specodelic-pxjn)",
                    row.id
                ),
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// specodelic-vkxv — the conform reconciliation pass
// (`linter-scenario_reconciliation`): the binding's on-set is the CLAIM,
// the external oracle's ScenarioTrace records are the EVIDENCE, and this
// pass reconciles the two LEDGERS. Corpus-level, not per-file: the
// exact-match join is corpus-wide (a record binds the file that declares
// its slug), so one pass over the whole corpus emits each finding once.
// It is skipped ENTIRELY when the lint run carries no records — no
// records ⇒ no findings, never fabricated (pinned acceptance). All
// findings are advisory: warnings channel, exit 0, never `issues`.
// Feedback loop: a trace touching an UNDECLARED transition is already
// conform's indictment — this pass never re-reports conform's verdicts;
// it compares ledgers only. Anti-goal (pinned): NO prose-similarity
// checking between scenario text and binding cells — drift is detected
// via evidence, not NLP.
// ---------------------------------------------------------------------------

/// The findings ledger for records that join nothing (orphans): the
/// records have no owning file, so the label names the ledger itself —
/// the same `<…>` convention as [`file_label`]'s path-less `<id>`.
const RECORDS_LEDGER: &str = "<conform-records>";

/// The DISTINCT trimmed transition ids one conform record's trace
/// exercises — the evidence set joined against the binding's `on` cell.
/// The trim mirrors conform's own action matching
/// (`let action = step.action.trim()`), so the two engines read the
/// same string out of one record.
fn exercised_transitions(record: &ScenarioTrace) -> BTreeSet<&str> {
    record.trace.iter().map(|step| step.action.trim()).collect()
}

/// `linter-scenario_reconciliation.md` — the corpus-level advisory
/// checker reconciling binding on-sets (claim) against external oracle
/// records (evidence). Three rules, all warnings-channel:
/// - `scenario_reconciliation_orphan_record`: a record whose id matches
///   NO declared `#### Scenario:` slug — the join is EXACT string
///   equality (spec-audit GAP-1 is pinned: never fuzzy, prefix,
///   suffix, or case-insensitive), so a near-miss id is named as an
///   orphan, never silently matched (join-by-convention, not silence).
/// - `scenario_reconciliation_missing_binding`: a slug with records but
///   no binding row in its owning file — evidence exists, claim
///   missing; both ledgers are named.
/// - `scenario_reconciliation_divergence`: the record's exercised
///   transitions ⊄ its binding row's `on` set — the trace touches a
///   transition the claim omits; the finding names the scenario, the
///   binding row id, AND the record.
pub(crate) fn lint_scenario_reconciliation(
    specs: &[Spec],
    records: &[ScenarioTrace],
    report: &mut Report,
) {
    for record in records {
        let owners: Vec<&Spec> = specs
            .iter()
            .filter(|s| s.scenario.slugs.contains(&record.id))
            .collect();
        if owners.is_empty() {
            report.warnings.push(Issue::new(
                    "scenario_reconciliation_orphan_record",
                    RECORDS_LEDGER,
                    format!(
                        "conform record `{}` matches no declared `#### Scenario:` slug in the corpus — the join is exact string equality, never a prefix, suffix, or case-insensitive match; rename the record or declare the scenario it probes (advisory; ticket specodelic-vkxv; openspec/specs/linter-scenario_reconciliation/spec.md)",
                        record.id
                    ),
                ));
            continue;
        }
        for owner in owners {
            let Some(row) = owner
                .scenario
                .bindings
                .iter()
                .find(|row| row.id == record.id)
            else {
                report.warnings.push(Issue::new(
                        "scenario_reconciliation_missing_binding",
                        file_label(owner),
                        format!(
                            "conform record `{id}` exercises scenario `{id}` declared in this file, whose `Scenario bindings` table carries no row for it — evidence exists, the model claim is missing; declare the binding row the record already exercises (advisory; ticket specodelic-vkxv; openspec/specs/linter-scenario_reconciliation/spec.md)",
                            id = record.id
                        ),
                    ));
                continue;
            };
            let on_set = cited_own_transitions(owner, &row.id, "on");
            let uncovered: Vec<&str> = exercised_transitions(record)
                .into_iter()
                .filter(|action| !on_set.iter().any(|tid| tid.trim() == *action))
                .collect();
            if uncovered.is_empty() {
                // evidence ⊆ claim — the clean reconciliation. (A clean
                // reconciliation on a status=confirmed binding is the
                // scenario card's top confidence tier — ticket
                // specodelic-a950 computes the tier from the records
                // itself; this checker only enforces, never couples.)
                continue;
            }
            report.warnings.push(Issue::new(
                    "scenario_reconciliation_divergence",
                    file_label(owner),
                    format!(
                        "scenario `{slug}`: conform record `{slug}` exercises transition(s) {list} absent from binding row `{row}`'s `on` cell — the oracle's evidence touches what the binding's claim omits; extend the `on` cell or correct the record (advisory; ticket specodelic-vkxv; openspec/specs/linter-scenario_reconciliation/spec.md)",
                        slug = record.id,
                        list = uncovered
                            .iter()
                            .map(|t| format!("`{t}`"))
                            .collect::<Vec<_>>()
                            .join(", "),
                        row = row.id,
                    ),
                ));
        }
    }
}
