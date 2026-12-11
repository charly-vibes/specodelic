//! Graph-shape beat of the linter (split from mod.rs — specodelic-g17
//! file_lines ratchet): edge resolution, no_self_ref, acyclic, and the
//! tiered single_root_reachable reachability, plus the shared Index.

use std::collections::{BTreeMap, BTreeSet};

use super::super::acset::schema::{self, Endpoint};
use super::super::graph::NodeKind;
use super::super::spec::Spec;
use super::{Issue, Report};

pub(crate) fn resolves_row(index: &Index, target: &str) -> bool {
    for split in [target.rsplit_once('.'), target.split_once('.')] {
        let Some((file_id, rest)) = split else {
            continue;
        };
        if rest == "model.state" || rest == "model.transition" {
            continue;
        }
        if let Some(rows) = index.files.get(file_id) {
            if rows.contains(rest) {
                return true;
            }
            // member of a row: file_id.row.member
            if let Some((row_id, _)) = rest.split_once('.')
                && rows.contains(row_id)
            {
                return true;
            }
        }
    }
    false
}

/// External completeness (openspec/specs/linter-external_completeness/spec.md): diff
/// each declared `*.checklist.md` against the corpus. Optional and
/// non-gating — it runs only for repos that declare a checklist, never
/// touches any file's `linted` state, and its findings never block a
/// lifecycle stage (an orchestrator may choose to require the pass, a
/// policy layered on top, not a lifecycle fact). Findings are issues:
/// the checker's model ends in `failed`, not a warning.
pub(crate) fn lint_graph_shape(specs: &[Spec], report: &mut Report) {
    let g = graph_edges(specs);
    self_ref_findings(&g.edges, report);
    cycle_findings(&g.edges, report);
    reachability_findings(specs, &g, report);
}

/// The resolved edge material for the graph-shape checks: typed links
/// (source, target, field, column), structural transition→state edges
/// (connectivity only), and the intent-node set.
pub(crate) struct GraphEdges {
    edges: Vec<(String, String, String, String)>,
    conn_edges: Vec<(String, String)>,
    intent_nodes: BTreeSet<String>,
}

/// Resolve every spec's links against the corpus index into graph edges.
/// Skips metasyntactic targets and dangling refs (total_refs's beat), and
/// resolves bare-local rows in id:spec files (specodelic-15g Option A).
pub(crate) fn graph_edges(specs: &[Spec]) -> GraphEdges {
    let full = Index::build(specs);
    // (source node, target node, field, column) per resolved link.
    let (edges, intent_nodes) = typed_edges_of(specs, &full);
    // transition → state edges (structural: from/to are plain row ids,
    // not [[wiki-links]]) for the connectivity graph only.
    let conn_edges = conn_edges_of(specs);
    GraphEdges {
        edges,
        conn_edges,
        intent_nodes,
    }
}

/// The typed edges — (source, target, field, column) per resolved
/// link — plus the intent-node set. Functional over `specs`: no
/// mutable accumulators (mut_ratio ratchet, pretender).
/// A typed link edge: (source node, target node, field, column).
pub(crate) type TypedEdge = (String, String, String, String);

fn typed_edges_of(specs: &[Spec], full: &Index) -> (Vec<TypedEdge>, BTreeSet<String>) {
    let intent_nodes = specs
        .iter()
        .map(|s| s.intent.id.clone())
        .collect::<BTreeSet<_>>();
    let edges = specs
        .iter()
        .flat_map(|spec| {
            let file_id = spec.intent.id.clone();
            spec.links.iter().filter_map(move |link| {
                // Same skip rules as total_refs (Revision 18: dotless
                // targets are metasyntactic in every file).
                if is_metasyntactic(&link.target, full) {
                    return None;
                }
                let target = resolve_node(full, &file_id, &link.target)?;
                // Frontmatter links anchor on the intent (no row source);
                // they join the connectivity graph but never the typed
                // acyclic edge set.
                let source = if link.source == file_id {
                    file_id.clone()
                } else {
                    format!("{file_id}.{}", link.source)
                };
                Some((
                    source,
                    target,
                    link.field.to_string(),
                    link.column.to_string(),
                ))
            })
        })
        .collect();
    (edges, intent_nodes)
}

/// The connectivity-graph transition → state edges (structural:
/// from/to are plain row ids, not [[wiki-links]]). Functional over
/// `specs`: no mutable accumulators (mut_ratio ratchet, pretender).
fn conn_edges_of(specs: &[Spec]) -> Vec<(String, String)> {
    specs
        .iter()
        .flat_map(|spec| {
            let file_id = spec.intent.id.clone();
            let states: BTreeSet<&str> = state_ids(spec).collect();
            spec.transitions.iter().flat_map(move |t| {
                let file_id = file_id.clone();
                let states = states.clone();
                let t_node = format!("{file_id}.{}", t.id);
                // from/to resolve within the file's own states (validated
                // separately by every_transition_valid — a ghost endpoint
                // creates no edge here).
                let endpoints = [t.from.clone(), t.to.clone()];
                let edges: Vec<(String, String)> = endpoints
                    .iter()
                    .filter_map(move |endpoint| {
                        if states.contains(endpoint.as_str()) {
                            Some((t_node.clone(), format!("{file_id}.{endpoint}")))
                        } else {
                            None
                        }
                    })
                    .collect();
                edges
            })
        })
        .collect()
}

/// no_self_ref — a row referencing itself via traces_to or
/// derives_from traces to nothing that owns it
/// (openspec/specs/linter-graph_shape/spec.md no_self_ref).
pub(crate) fn self_ref_findings(edges: &[(String, String, String, String)], report: &mut Report) {
    for (source, target, field, column) in edges {
        if ((*field == "constraints" && *column == "traces_to")
            || (*field == "properties" && *column == "derives_from"))
            && source == target
        {
            report.issues.push(Issue::new(
                "no_self_ref",
                source.clone(),
                format!(
                    "row `{source}` references itself via {column} — a self-tracing row has no owning purpose"
                ),
            ));
        }
    }
}

/// acyclic — the directed graph formed by traces_to ∪ derives_from ∪
/// guard-as-edge has no cycle (openspec/specs/linter-graph_shape/spec.md). Self-loops
/// are `no_self_ref`'s beat and excluded here.
pub(crate) fn cycle_findings(edges: &[(String, String, String, String)], report: &mut Report) {
    let ref_edges: BTreeSet<(String, String)> = edges
        .iter()
        .filter(|(source, _t, field, column)| {
            matches!(
                (field.as_str(), column.as_str()),
                ("constraints", "traces_to")
                    | ("properties", "derives_from")
                    | ("transitions", "guard")
            ) && source != _t
        })
        .map(|(source, target, _, _)| (source.clone(), target.clone()))
        .collect();
    for cycle in find_cycles(&ref_edges) {
        // Close the walk for display: the last element steps back to the first.
        let display: Vec<String> = cycle
            .clone()
            .into_iter()
            .chain(cycle.first().cloned())
            .collect();
        let path = display.join(" → ");
        report.issues.push(Issue::new(
            "acyclic",
            cycle[0].clone(),
            format!(
                "reference cycle: {path} (the traces_to/derives_from/guard graph must stay a DAG)"
            ),
        ));
    }
}

/// single_root_reachable — tiered own-file reachability
/// (specodelic.md Revision 10, HITL mp1 row 8): every row reaches the
/// file's OWN intent through own-file primary linkage — the edge set
/// is the file's own-file resolved references (traces_to,
/// derives_from, guard, satisfies, observes, emits, frontmatter) plus
/// the model's from/to edges, connectivity not outbound-only (an
/// outbound-only reading would flag every non-emitting state, which
/// no corpus satisfies). Cross-file typed edges (guard citations of
/// foreign constraints, satisfies, observes) are outbound leaves,
/// NEVER reachability paths — they cannot carry a row to an intent.
/// Tiered enforcement: a row with no own-file path whose component in
/// the FULL graph still contains some intent row is advisory (warnings
/// channel, exit 0 — its only ties are cross-file, possibly a
/// cross-feature reference filed under the wrong id); a row with no
/// path to ANY intent at all is an orphaned island and hard-fails.
pub(crate) fn reachability_findings(specs: &[Spec], g: &GraphEdges, report: &mut Report) {
    // node → owning file id, so own-file vs cross-file edges split
    // without re-parsing node names (intent nodes are bare file ids).
    let node_file = node_ownership(specs);
    let file_of = |node: &str| -> Option<String> { node_file.get(node).cloned() };
    // Own-file adjacency: both endpoints in the same file. The full
    // adjacency (any file) is kept for the advisory tier's "still
    // connected to SOME intent" escape hatch.
    let mut own_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut link = |own: bool, a: String, b: String| {
        if a == b {
            return;
        }
        adj.entry(a.clone()).or_default().insert(b.clone());
        adj.entry(b.clone()).or_default().insert(a.clone());
        if own {
            own_adj.entry(a.clone()).or_default().insert(b.clone());
            own_adj.entry(b.clone()).or_default().insert(a.clone());
        }
    };
    for (source, target, field, _) in &g.edges {
        if *field == "scenario_bindings" {
            // D4 (add-scenario-bindings): binding cells join no
            // reachability path — a binding row is a claim ABOUT the
            // machine, never a bridge inside it (the columns confer no
            // single_root_reachable linkage).
            continue;
        }
        let own = file_of(source) == file_of(target) && file_of(source).is_some();
        link(own, source.clone(), target.clone());
    }
    for (a, b) in &g.conn_edges {
        // from/to are structural and always own-file by construction.
        link(true, a.clone(), b.clone());
    }
    let component_has_intent = |start: &str| -> bool {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut stack = vec![start.to_string()];
        seen.insert(start.to_string());
        while let Some(n) = stack.pop() {
            if g.intent_nodes.contains(&n) {
                return true;
            }
            for m in adj.get(&n).into_iter().flatten() {
                if seen.insert(m.clone()) {
                    stack.push(m.clone());
                }
            }
        }
        false
    };
    let mut advisory: Vec<(String, Vec<String>)> = vec![];
    let mut islands: Vec<(String, Vec<String>)> = vec![];
    for spec in specs {
        let file_id = spec.intent.id.clone();
        // BFS from the file's own intent over own-file edges only; any
        // row left unvisited has no own-file primary linkage.
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut stack = vec![file_id.clone()];
        seen.insert(file_id.clone());
        while let Some(n) = stack.pop() {
            for m in own_adj.get(&n).into_iter().flatten() {
                if seen.insert(m.clone()) {
                    stack.push(m.clone());
                }
            }
        }
        // This spec's rows only — never another same-id (id:spec)
        // file's rows (the file-scope self-containment law). Binding
        // rows are excluded: D4 (add-scenario-bindings) keeps
        // single_root_reachable's scope at the four classic row kinds —
        // a binding row is a claim about the machine, not a node in it
        // (an all-empty draft row is legal, never an orphaned island).
        let mut unanchored: Vec<String> = rows(spec)
            .iter()
            .filter(|(table, _)| *table != "scenario_bindings")
            .map(|(_, r)| format!("{file_id}.{}", r.id))
            .chain(
                spec.transitions
                    .iter()
                    .map(|t| format!("{file_id}.{}", t.id)),
            )
            .filter(|r| !seen.contains(r.as_str()))
            .collect();
        if unanchored.is_empty() {
            continue;
        }
        unanchored.sort();
        // Per-row tier (Revision 10): a row still connected to SOME
        // intent through the full graph (its only ties are cross-file)
        // is advisory; a row connected to no intent at all hard-fails.
        let (adv, hard): (Vec<_>, Vec<_>) = unanchored
            .into_iter()
            .partition(|r| component_has_intent(r));
        if !adv.is_empty() {
            advisory.push((file_id.clone(), adv));
        }
        if !hard.is_empty() {
            islands.push((file_id, hard));
        }
    }
    emit_reachability(advisory, islands, report);
}

/// node → owning file id for every node in the reachability graph
/// (intent nodes are bare file ids; rows and transitions are
/// `file.row`-qualified).
pub(crate) fn node_ownership(specs: &[Spec]) -> BTreeMap<String, String> {
    let pairs = specs.iter().flat_map(|spec| {
        let file_id = spec.intent.id.clone();
        let file_id_rows = file_id.clone();
        let file_id_tx = file_id.clone();
        let intent = (file_id.clone(), file_id.clone());
        let rows_owned = rows(spec)
            .into_iter()
            .map(move |(_, r)| (format!("{file_id_rows}.{}", r.id), file_id_rows.clone()));
        let transitions = spec
            .transitions
            .iter()
            .map(move |t| (format!("{file_id_tx}.{}", t.id), file_id_tx.clone()));
        std::iter::once(intent).chain(rows_owned).chain(transitions)
    });
    pairs.collect()
}

/// Emit the reachability tiers: cross-file-only rows are advisory
/// (warnings channel, never gating); rows with no path to ANY intent
/// hard-fail as orphaned islands.
pub(crate) fn emit_reachability(
    advisory: Vec<(String, Vec<String>)>,
    islands: Vec<(String, Vec<String>)>,
    report: &mut Report,
) {
    for (file, rows) in advisory {
        let shown = shown_rows(&rows);
        report.warnings.push(Issue::new(
            "single_root_reachable",
            file,
            format!(
                "{} row(s) have no own-file path to this file's intent row — their only ties are cross-file references (guard/satisfies/observes are outbound leaves, never reachability paths): {shown} — advisory: anchor them to this file's intent, or they may be filed under the wrong id",
                rows.len()
            ),
        ));
    }
    for (file, rows) in islands {
        let shown = shown_rows(&rows);
        report.issues.push(Issue::new(
            "single_root_reachable",
            file,
            format!(
                "{} row(s) unreachable from any intent row — an orphaned island (traces_to/derives_from/guard/from-to/emits): {shown}",
                rows.len()
            ),
        ));
    }
}

/// The first five rows of a reachability finding's row list, with an
/// "(and N more)" suffix when truncated.
pub(crate) fn shown_rows(rows: &[String]) -> String {
    let shown: Vec<String> = rows.iter().take(5).cloned().collect();
    let more = if rows.len() > shown.len() {
        format!(" (and {} more)", rows.len() - shown.len())
    } else {
        String::new()
    };
    let shown = shown.join(", ");
    format!("{shown}{more}")
}

/// Observability pass (openspec/specs/linter-observability/spec.md): every effect
/// Constraint in the invocation's file set must be the target of ≥1
/// `observes` edge sourced at a *different* row — a row does not observe
/// itself. The finding is advisory: it lands in [`Report::warnings`]
/// (rendered onto the success envelope's warnings channel, exit 0),
/// never in `issues` — the Issue model carries no severity, and
/// [`Report::failures`] counts issues, so an issues-channel finding
/// would gate the run, exactly what the check's `advisory_severity`
/// forbids. Dangling `observes` targets resolve to no effect row and
/// stay `total_refs`' beat, so the two checks compose without
/// double-reporting the same row.
pub(crate) fn resolve_node(index: &Index, source_file: &str, target: &str) -> Option<String> {
    // Section anchors name no row — no edge.
    if target == "model.state" || target == "model.transition" {
        return None;
    }
    if index.files.contains_key(target) {
        return Some(target.to_string());
    }
    if !target.contains('.')
        && index
            .files
            .get(source_file)
            .is_some_and(|rows| rows.contains(target))
    {
        return Some(format!("{source_file}.{target}"));
    }
    // Every split point, last dot first (algorithm: specodelic-njh).
    // Section anchors name no row at ANY split point — no edge.
    let dots = target.match_indices('.').map(|(i, _)| i);
    for i in dots.rev() {
        let (file_id, rest) = (&target[..i], &target[i + 1..]);
        if rest == "model.state" || rest == "model.transition" {
            continue;
        }
        if let Some(rows) = index.files.get(file_id) {
            if rows.contains(rest) {
                return Some(target.to_string());
            }
            if let Some((row_id, _member)) = rest.split_once('.')
                && rows.contains(row_id)
            {
                return Some(format!("{file_id}.{row_id}"));
            }
        }
    }
    None
}

/// Rotation-normalized directed cycles over an edge set: each distinct
/// cycle is reported once, starting at its smallest node (the same
/// approach as the supersedes cycle finder in `crate::graph`).
pub(crate) fn find_cycles(edges: &BTreeSet<(String, String)>) -> Vec<Vec<String>> {
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, b) in edges {
        adj.entry(a.as_str()).or_default().push(b.as_str());
    }
    let mut found: Vec<Vec<String>> = vec![];
    let mut seen: BTreeSet<Vec<String>> = BTreeSet::new();
    let starts: Vec<&str> = adj.keys().copied().collect();
    for start in starts {
        let mut path: Vec<String> = vec![start.to_string()];
        let mut on_path: BTreeSet<String> = BTreeSet::from([start.to_string()]);
        dfs_cycles(
            start,
            start,
            &adj,
            &mut path,
            &mut on_path,
            &mut found,
            &mut seen,
        );
    }
    found
}

/// The ONE canonical walk over a spec's declared model rows — the
/// shared declared-ids index (add-evidence-audit 3.3): the graph
/// projections ([`rows`]), the connectivity state-id membership
/// ([`state_ids`]), and audit's citation-target set
/// (`audit::declared_model_ids`, composed with [`transition_ids`])
/// all derive from this single implementation instead of parallel
/// per-consumer walks. The walk order is the projection contract:
/// constraints, properties, states, scenario_bindings (Revision 23 —
/// but reachability scans neither bindings nor their edges, D4:
/// a binding row is a claim about the machine, not a node in it).
/// Transitions are a separate typed
/// table (from/to/guard, not a Row) and are exposed as their own
/// [`transition_ids`] piece — never yielded here, so this walk IS the
/// graph projection. The intent row is the file's own id, not a
/// declared model row, and is never yielded (audit's semantic: a
/// fragment citing only the intent id binds nothing).
pub(crate) fn declared_rows(
    spec: &Spec,
) -> impl Iterator<Item = (&'static str, &crate::spec::Row)> {
    let constraints = spec.constraints.iter().map(|r| ("constraints", r));
    let properties = spec.properties.iter().map(|r| ("properties", r));
    let states = spec.states.iter().map(|r| ("states", r));
    // Revision 23 binding rows are rows too — unique_id's same-file
    // uniqueness, the scaffold scan and the projection see them; the
    // walk is lazy by construction (a table-less file contributes
    // none).
    let bindings = spec
        .scenario
        .bindings
        .iter()
        .map(|r| ("scenario_bindings", r));
    constraints.chain(properties).chain(states).chain(bindings)
}

/// The graph-projection rows (constraints, properties, states,
/// scenario_bindings — never transitions: transitions anchor the
/// connectivity graph, they are not projected rows) in canonical
/// [`declared_rows`] order.
pub(crate) fn rows(spec: &Spec) -> Vec<(&'static str, &crate::spec::Row)> {
    declared_rows(spec).collect()
}

/// The transition-id piece of the shared index: the declared
/// transition table is typed apart from the Row walk, and audit's
/// citation-target set composes it with [`declared_rows`] (states,
/// constraints, and properties are Rows; transitions are not).
pub(crate) fn transition_ids<'a>(spec: &'a Spec) -> impl Iterator<Item = &'a str> + 'a {
    spec.transitions.iter().map(|t| t.id.as_str())
}

/// The state-id membership piece of the shared walk: the only rows a
/// transition's from/to may resolve against for the connectivity
/// graph (every_transition_valid validates endpoints separately — a
/// ghost endpoint creates no edge here).
pub(crate) fn state_ids<'a>(spec: &'a Spec) -> impl Iterator<Item = &'a str> + 'a {
    declared_rows(spec)
        .filter(|(table, _)| *table == "states")
        .map(|(_, r)| r.id.as_str())
}

/// Corpus-wide id index for reference resolution.
pub(crate) struct Index {
    /// file id -> set of local row ids
    pub(crate) files: BTreeMap<String, BTreeSet<String>>,
}

impl Index {
    /// Aggregate row sets per file id: several files may legally share an
    /// id (openspec naming law forces every dual-format file to be
    /// `spec.md` → `id: spec`), so same-id row sets merge instead of
    /// overwriting (the #37 bug). How the merged set is USED depends on
    /// the caller: `lint_references` resolves non-`spec` ids corpus-wide
    /// but scopes `id: spec` files to their own rows (self-contained
    /// deltas — #42).
    pub(crate) fn build(specs: &[Spec]) -> Index {
        let files: BTreeMap<String, BTreeSet<String>> =
            specs.iter().fold(BTreeMap::new(), |mut files, spec| {
                files
                    .entry(spec.intent.id.clone())
                    .or_default()
                    .extend(spec.defined_ids());
                files
            });
        Index { files }
    }

    /// Resolve a link target: a file id, `file_id.row_id`, a
    /// `model.state`/`model.transition` section anchor (bare or
    /// `file_id.model.…`), or a member of a row (`file_id.row.member`).
    /// `source_file` enables the bare-local row arm (specodelic-15g,
    /// Option A): the source file's own rows resolve in bare spelling —
    /// only id:spec files reach this arm bare (the metasyntactic skip
    /// masks bare targets elsewhere); the scoped index makes it the
    /// file's own rows.
    ///
    /// Algorithm (specodelic-njh, gh#1): try every split point from the
    /// LAST dot to the FIRST; at each, `file_id` must be a known file and
    /// the remainder must be a row, a section anchor, or
    /// `row_id.member` (row = first segment of the remainder, so dotted
    /// row ids work). Last-dot wins: a dotted file id is the common case.
    pub(crate) fn resolves(&self, source_file: &str, target: &str) -> bool {
        // Bare section anchors.
        if target == "model.state" || target == "model.transition" {
            return true;
        }
        // Exact file id.
        if self.files.contains_key(target) {
            return true;
        }
        // Bare-local row: the source file's own rows in bare spelling
        // (canonical `file_id.row_id` is the dotted form's job below).
        if !target.contains('.')
            && self
                .files
                .get(source_file)
                .is_some_and(|rows| rows.contains(target))
        {
            return true;
        }
        // Every split point, last dot first: dotted file ids are the
        // common case, dotted row ids still resolve via the member arm.
        let dots = target.match_indices('.').map(|(i, _)| i);
        for i in dots.rev() {
            let (file_id, rest) = (&target[..i], &target[i + 1..]);
            if let Some(rows) = self.files.get(file_id) {
                if rows.contains(rest) || rest == "model.state" || rest == "model.transition" {
                    return true;
                }
                // member of a row: file_id.row.member (row = first
                // segment of rest, so dotted row ids resolve too).
                if let Some((row_id, _member)) = rest.split_once('.')
                    && rows.contains(row_id)
                {
                    return true;
                }
            }
        }
        false
    }
}

/// Public resolver entry point for `spk provenance` (add-requirement-
/// provenance task 2.2, design D3): resolves a reference target the same
/// way the linter's total_refs rule does — one definition, no divergence.
/// `source_file` enables the bare-local row arm exactly as
/// [`Index::resolves`] does.
pub fn reference_resolves(specs: &[Spec], source_file: &str, target: &str) -> bool {
    Index::build(specs).resolves(source_file, target)
}

/// Metasyntactic link targets — format documentation inside expr cells
/// (`∀ ref ∈ file: resolves(ref) — no dangling [[...]]`, `[[old_id]]`,
/// `[[x]]`). Real cross-file references are file ids (single segment, must
/// resolve) or row references (always dotted). A single-segment target that
/// is not a file id is therefore metasyntactic, and so is pure ellipsis.
pub(crate) fn is_metasyntactic(target: &str, index: &Index) -> bool {
    if target == "..." || target == "…" {
        return true;
    }
    !target.contains('.') && !index.files.contains_key(target)
}

/// total_refs — every structured-field `[[link]]` resolves somewhere in the
/// corpus.
pub(crate) fn lint_references(specs: &[Spec], report: &mut Report) {
    let full = Index::build(specs);
    for spec in specs {
        // Revision 18 (specodelic-mcy): the dual-format self-containment
        // law retired with `id: spec` — every file resolves corpus-wide
        // against the same index. Real-id dual-format files name their
        // own rows file-qualified, so a ref that collides with a row in
        // another dual-format file is no longer silently false-resolved
        // (the ids differ per capability directory).
        let index = &full;
        let file = spec
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| format!("<{}>", spec.intent.id));
        for link in &spec.links {
            // Dotless unknown targets skip as metasyntactic (e.g. `[[id]]`
            // used as format documentation).
            if is_metasyntactic(&link.target, index) {
                continue;
            }
            if !index.resolves(&spec.intent.id, &link.target) {
                let column_suffix = if link.column.is_empty() {
                    String::new()
                } else {
                    format!(".{}", link.column)
                };
                // gh#5: when the unresolved target names a row that lives
                // in this very file, the fix is local — say so and show
                // the file-qualified form instead of sending the author
                // corpus-hunting.
                let local_hint = index
                    .files
                    .get(&spec.intent.id)
                    .filter(|rows| rows.contains(&link.target))
                    .map(|_| {
                        format!(
                            " — hint: row `{}` is defined in this file; refs must be file-qualified: `[[{}.{}]]`",
                            link.target, spec.intent.id, link.target
                        )
                    })
                    .unwrap_or_default();
                let msg = format!(
                    "dangling reference `[[{}]]` from {}{} — target not defined in any spec file{}",
                    link.target, link.field, column_suffix, local_hint
                );
                report
                    .issues
                    .push(Issue::new("total_refs", file.clone(), msg));
            }
        }
    }
}

/// ref_kind_compatible — the Reference Typing table read as a gate
/// (specodelic-d8c). Every resolved `[[link]]` in a schema-typed column
/// must target a kind-compatible row; the decision is the Schema's
/// (`typing_table_is_data`), so this rule and `spk graph` cannot disagree
/// about what the table means. Skips mirror `lint_references`:
/// metasyntactic targets, section anchors, and unresolved targets (the
/// `total_refs` beat — typing never double-reports a dangling target).
/// `from`/`to` are not link columns here: their State typing stays
/// `every_transition_valid`'s beat. Member-arm targets (`file.row.member`)
/// canonicalize to the row and are typed as the row — the stricter of the
/// graph and oracle derivations.
pub(crate) fn lint_ref_kinds(specs: &[Spec], report: &mut Report) {
    let schema = schema::canonical();
    let index = Index::build(specs);
    let endpoints = TypedEndpoints::build(specs);
    // The typed reference columns: the schema's morphism columns, derived
    // once — a new Reference Typing row needs no change here.
    let typed_columns: BTreeSet<&str> = schema.morphisms.iter().map(|m| m.column).collect();
    for spec in specs {
        let file = spec
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| format!("<{}>", spec.intent.id));
        for link in &spec.links {
            // A column with no schema rows is not a typed reference field
            // (frontmatter, expr/predicate/generator cells — format prose).
            if !typed_columns.contains(link.column.as_str()) {
                continue;
            }
            // Metasyntactic examples (`[[id]]`, `[[...]]`) are documentation.
            if is_metasyntactic(&link.target, &index) {
                continue;
            }
            // Unresolved targets are `total_refs`' beat — one finding per
            // dangling target, never a duplicate typing finding.
            let Some(target) = endpoints.resolve(&index, &spec.intent.id, &link.target) else {
                continue;
            };
            // The row carrying the reference (the Appears-on side).
            let source = endpoints
                .rows
                .get(&format!("{}.{}", spec.intent.id, link.source));
            if let Some(reason) =
                schema::typing_violation(&schema, &link.column, source.cloned(), target.clone())
            {
                let msg = format!(
                    "typed reference `[[{}]]` from {}.{} ({}) violates Reference Typing: {reason} — retarget the reference or fix the row's kind (see the Reference Typing table: spk explain references)",
                    link.target, spec.intent.id, link.source, link.column
                );
                report
                    .issues
                    .push(Issue::new("ref_kind_compatible", file.clone(), msg));
            }
        }
    }
}

/// The endpoint index for [`lint_ref_kinds`]: what each resolvable id
/// types as. File ids map to their Intent **with the frontmatter kind**
/// (`intent`/`profile` — the schema's `uses` row refines the target with
/// `kind == profile`, which the graph's bare `NodeKind::Intent` mapping
/// loses); `file.row` keys map to the row's layer and kind cell.
struct TypedEndpoints {
    files: BTreeMap<String, Endpoint>,
    rows: BTreeMap<String, Endpoint>,
}

impl TypedEndpoints {
    fn build(specs: &[Spec]) -> TypedEndpoints {
        let mut files = BTreeMap::new();
        let mut rows = BTreeMap::new();
        for spec in specs {
            files.insert(
                spec.intent.id.clone(),
                Endpoint {
                    object: "Intent".into(),
                    kind: spec.intent.kind.clone(),
                    describe: NodeKind::Intent.describe(),
                },
            );
            let file = &spec.intent.id;
            for r in &spec.constraints {
                rows.insert(
                    format!("{file}.{}", r.id),
                    row_endpoint(NodeKind::Constraint(r.kind.clone().unwrap_or_default())),
                );
            }
            for r in &spec.properties {
                rows.insert(
                    format!("{file}.{}", r.id),
                    row_endpoint(NodeKind::Property(r.kind.clone().unwrap_or_default())),
                );
            }
            for r in &spec.states {
                rows.insert(format!("{file}.{}", r.id), row_endpoint(NodeKind::State));
            }
            for t in &spec.transitions {
                rows.insert(
                    format!("{file}.{}", t.id),
                    row_endpoint(NodeKind::Transition),
                );
            }
            for r in &spec.scenario.bindings {
                rows.insert(
                    format!("{file}.{}", r.id),
                    row_endpoint(NodeKind::ScenarioBinding),
                );
            }
        }
        TypedEndpoints { files, rows }
    }

    /// Resolve one link target to its endpoint — the `Index::resolves`
    /// order: exact file id wins, then every dot split last to first with
    /// the member arm canonicalizing to its row. Section anchors
    /// (`model.state`/`model.transition`) name no row: `None` (the graph
    /// types them as unresolvable-to-a-kind too).
    fn resolve<'a>(
        &'a self,
        index: &Index,
        source_file: &str,
        target: &str,
    ) -> Option<&'a Endpoint> {
        if let Some(e) = self.files.get(target) {
            return Some(e);
        }
        if !target.contains('.') {
            // Dotless non-file targets were metasyntactic-skipped; the
            // bare-local arm stays as the safety net (specodelic-15g).
            return self.rows.get(&format!("{source_file}.{target}"));
        }
        let dots: Vec<usize> = target.match_indices('.').map(|(i, _)| i).collect();
        for i in dots.into_iter().rev() {
            let (file_id, rest) = (&target[..i], &target[i + 1..]);
            let Some(rows) = index.files.get(file_id) else {
                continue;
            };
            if rows.contains(rest) {
                return self.rows.get(&format!("{file_id}.{rest}"));
            }
            if rest == "model.state" || rest == "model.transition" {
                return None;
            }
            if let Some((row_id, _member)) = rest.split_once('.')
                && rows.contains(row_id)
            {
                return self.rows.get(&format!("{file_id}.{row_id}"));
            }
        }
        None
    }
}

/// The Endpoint vocabulary for one row node — byte-identical reasons with
/// the graph report (`describe()` interpolation comes from the same
/// `NodeKind` source).
fn row_endpoint(kind: NodeKind) -> Endpoint {
    Endpoint {
        object: kind.object().to_string(),
        kind: kind.kind_cell().to_string(),
        describe: kind.describe(),
    }
}

/// coverage — every constraint has a deriving property.
/// The row kind a resolved derives_from target landed on (rk3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowKind {
    Constraint,
    Property,
    LawProperty,
}

pub(crate) fn dfs_cycles(
    start: &str,
    current: &str,
    adj: &BTreeMap<&str, Vec<&str>>,
    path: &mut Vec<String>,
    on_path: &mut BTreeSet<String>,
    found: &mut Vec<Vec<String>>,
    seen: &mut BTreeSet<Vec<String>>,
) {
    let Some(nexts) = adj.get(current) else {
        return;
    };
    for &next in nexts {
        if next == start {
            // Canonicalize: rotate so the smallest member leads — the
            // same cycle is discovered from each of its members
            // (graph.rs rotation pattern). The walk holds distinct
            // nodes; the closing step back to `start` is implied. The
            // live DFS path is left untouched.
            let mut cycle = path.clone();
            let anchor = cycle.iter().min().cloned().unwrap_or_default();
            if let Some(pos) = cycle.iter().position(|p| *p == anchor) {
                cycle.rotate_left(pos);
            }
            if seen.insert(cycle.clone()) {
                found.push(cycle);
            }
            continue;
        }
        if on_path.contains(next) {
            continue; // an inner cycle is found from its own smallest node
        }
        path.push(next.to_string());
        on_path.insert(next.to_string());
        dfs_cycles(start, next, adj, path, on_path, found, seen);
        path.pop();
        on_path.remove(next);
    }
}

#[cfg(test)]
mod declared_ids_pins {
    use super::{Spec, conn_edges_of, rows};

    /// Fixture covering every declared row collection (constraint,
    /// property, states, transitions) plus a transition with one
    /// declared and one ghost endpoint — the exact shape the
    /// declared-ids pins need.
    const PIN_SPEC: &str = r#"---
id: demo.pins
kind: intent
statement: "THE system SHALL keep the ledger consistent"
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|------------|
| locked | invariant | `**rust:** status != "open"` | [[demo.pins]] |

## Model

### States

- held
- confirmed

### Transitions

| id | from | to | guard |
|----|------|----|--------|
| confirm | held | confirmed | [[demo.pins.locked]] |
| ghost | held | nowhere | [[demo.pins.locked]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| p | unit | [[demo.pins.locked]] | `g()` | `x` |
"#;

    fn spec(text: &str) -> Spec {
        crate::spec::parse_str(text).expect("fixture spec parses")
    }

    /// The graph-projection contract over the declared-ids walk
    /// (add-evidence-audit 3.3 pin, written before the extraction):
    /// `rows` projects EXACTLY the constraints → properties → states
    /// triple in canonical walk order — transitions anchor the
    /// connectivity graph but are never projected rows.
    #[test]
    fn rows_projects_constraints_properties_states_never_transitions() {
        let spec = spec(PIN_SPEC);
        let projected: Vec<(&str, &str)> = rows(&spec)
            .iter()
            .map(|(table, r)| (*table, r.id.as_str()))
            .collect();
        assert_eq!(
            projected,
            vec![
                ("constraints", "locked"),
                ("properties", "p"),
                ("states", "held"),
                ("states", "confirmed"),
            ],
            "the projection triple in canonical order — no transition rows"
        );
    }

    /// The connectivity-edge contract over the state-id piece
    /// (add-evidence-audit 3.3 pin, written before the extraction):
    /// per transition, the [from, to] endpoints resolve ONLY against
    /// the file's declared state ids — a ghost endpoint creates no
    /// edge (every_transition_valid's beat, never this walk's).
    #[test]
    fn conn_edges_resolve_only_declared_state_endpoints() {
        let spec = spec(PIN_SPEC);
        let edges = conn_edges_of(std::slice::from_ref(&spec));
        assert_eq!(
            edges,
            vec![
                (
                    "demo.pins.confirm".to_string(),
                    "demo.pins.held".to_string()
                ),
                (
                    "demo.pins.confirm".to_string(),
                    "demo.pins.confirmed".to_string()
                ),
                ("demo.pins.ghost".to_string(), "demo.pins.held".to_string()),
            ],
            "declared endpoints edge in [from, to] order; the ghost `nowhere` creates none"
        );
    }
}
