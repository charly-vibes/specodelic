//! The scenario card view — one slug's parse-level projection
//! (`spk graph --view scenario <slug>`, add-scenario-card).
//!
//! Purpose: join, for ONE binding row, the four mechanisms it ties
//! together — the owning file's machine (the claim layer), the binding's
//! confidence tier over its status cell and oracle evidence, the contract
//! TOML's archetype and test bindings (the hh64 join), and the conform
//! verdict records — into one deterministic card rendered in the three
//! text formats.
//!
//! Responsibilities: resolve the slug's binding row across the parsed
//! corpus (own-file scope; an ambiguous slug refuses), classify the
//! binding cells' citations into resolved highlights and red-dashed
//! dangling annotations (a dangling citation draws no edge and no node —
//! no phantom elements, the specodelic-szen class), grade the tier, load
//! the contract and oracle layers, and render the card as edges TSV, dot,
//! and mermaid with the exact `no_*` labels pinned in the delta.
//!
//! Rationale: parse-level by construction — the card consumes the parsed
//! [`Spec`]s and the derived graph report alone ("requires parsed, not
//! linted"), so it renders mid-change while lint is red. The view logic
//! lives here: `src/graph.rs` stays the shared projection core the future
//! Turtle emission builds on, and every machine convention (folding,
//! fan-in suffixes, dangling annotations, label text) is reused from the
//! states view's core rather than re-decided. The contract join reuses
//! scripts/binding_topology.py's exact conventions (hh64): every `*.toml`
//! under the contracts dir with ONLY the dir-root `config.toml` excluded,
//! contract `id` == slug, `[[tests.<runner>]]` entries carrying a
//! non-empty `command` or `flags`, active-only contribution, and labeled
//! refusals for malformed artifacts.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use crate::conform;
use crate::graph::{self, DanglingRef, NodeKind, StatesMachine};
use crate::spec::{Row, Spec};

/// The default contracts dir (the hh64 layout): every `*.toml` beneath it
/// is a contract, the dir-root `config.toml` alone excluded.
pub const DEFAULT_CONTRACTS_DIR: &str = ".espectacular";

/// The card's empty-state labels — the annotated element an otherwise
/// absent layer must carry instead of rendering silently clean (D3, the
/// `no_states`/`no_wiring` convention). Exact tokens pinned in the delta.
pub(crate) const NO_PROJECTION_NOTE: &str =
    "no scenario binding row carries this slug — the card projects the binding-layer join key";
pub(crate) const NO_ARCHETYPE_NOTE: &str =
    "no active contract binds this slug with an archetype cell";
pub(crate) const NO_TEST_BINDINGS_NOTE: &str = "no active contract binds tests to this slug";
pub(crate) const NO_CONFORM_RECORDS_NOTE: &str =
    "no oracle verdict records for this slug — pass --oracle to grade attestation";

/// The binding row's four typed reference cells, in the card's pinned
/// projection order (the Reference Typing table's declaration order).
const BINDING_CELLS: [&str; 4] = ["given", "on", "asserts", "verifies"];

/// The edge-kind prefix under which `graph::build` records binding-cell
/// references (`field.column` spelling).
const BINDING_EDGE_PREFIX: &str = "scenario_bindings.";

/// A labeled scenario-view refusal: the machine-readable stage, the
/// message naming the offending artifact, and the remediation hint (the
/// error contract — a refusal never renders as a clean empty view).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioViewError {
    pub stage: &'static str,
    pub message: String,
    pub hint: &'static str,
}

fn out_of_scope(message: String) -> ScenarioViewError {
    ScenarioViewError {
        stage: "contracts_dir",
        message,
        hint: "point --contracts at the contracts dir that holds the contract TOMLs (e.g. .espectacular)",
    }
}

fn contract_invalid(message: String) -> ScenarioViewError {
    ScenarioViewError {
        stage: "contract_invalid",
        message,
        hint: "fix the contract TOML — the card consumes the hh64 contract shape (id, status?, superseded_by?, archetype?, [[tests.<runner>]] entries with a command or flags string)",
    }
}

/// The binding row's confidence tier (pinned vocabulary, add-scenario-card
/// D2): `unconfirmed` (status absent or `draft`) < `confirmed` (status
/// `confirmed`, no oracle evidence) < `attested` (status `confirmed` AND
/// at least one conform verdict record for the slug — the strongest tier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Unconfirmed,
    Confirmed,
    Attested,
}

/// One resolved binding-cell citation: the pinned cell name, the canonical
/// resolved target id (the TSV row's truth), and the drawing's node id —
/// bare state id for given/asserts, qualified transition id for on (the
/// id the folded edges are keyed on; an on-citation highlights its folded
/// edge and draws no claim edge of its own), None for `verifies`, whose
/// citation renders as a precondition frame on the cited constraint
/// (`constraint_guards_are_frames` precedent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Claim {
    pub cell: &'static str,
    pub target: String,
    pub node: Option<String>,
}

/// The projection result one slug's card renders from. Pure data — no
/// I/O, no CLI state — so the three format renderers reuse one join.
#[derive(Debug)]
pub(crate) struct ScenarioCard {
    /// True when no binding row in the corpus carries the slug: every
    /// renderer emits the labeled `no_projection` element, exit 0.
    pub empty: bool,
    /// The binding row's anchor: `<file id>.<slug>`.
    pub anchor: String,
    /// The binding row's owning file id (own-file scope, Revision 23).
    pub file: String,
    /// The confidence tier plus the attested verdict breakdown (verdict
    /// spelling → count, sorted by verdict; empty below `attested`).
    pub tier: Tier,
    pub tier_counts: Vec<(String, usize)>,
    /// The owning file's folded machine (the states view's core), when
    /// the file declares any transition edges.
    pub machine: Option<StatesMachine>,
    /// Resolved citations, pinned cell order, targets sorted per cell.
    pub claims: Vec<Claim>,
    /// Unresolved binding-cell citations: (cell, unresolved target),
    /// sorted. These render red-dashed and draw NO edge and NO node.
    pub claim_dangles: Vec<(&'static str, String)>,
    /// The card file's transition dangles (from/to/guard), for the
    /// states view's dangling annotations over the machine context.
    pub transition_dangles: Vec<DanglingRef>,
    /// Typing violations whose target lands in the card's file, sorted.
    pub violations: Vec<graph::Violation>,
    /// Active matching contracts carrying an archetype cell:
    /// (contract rel path, archetype), sorted by rel path.
    pub archetypes: Vec<(String, String)>,
    /// Active matching contracts' DISTINCT test bindings:
    /// (contract rel path, runner, payload), sorted.
    pub tests: Vec<(String, String, String)>,
    /// Matching contracts that contribute nothing (inactive/superseded —
    /// the hh64 rule), annotated, never silently omitted: (rel, reason).
    pub inactive_contracts: Vec<(String, String)>,
}

impl ScenarioCard {
    fn empty() -> ScenarioCard {
        ScenarioCard {
            empty: true,
            anchor: String::new(),
            file: String::new(),
            tier: Tier::Unconfirmed,
            tier_counts: Vec::new(),
            machine: None,
            claims: Vec::new(),
            claim_dangles: Vec::new(),
            transition_dangles: Vec::new(),
            violations: Vec::new(),
            archetypes: Vec::new(),
            tests: Vec::new(),
            inactive_contracts: Vec::new(),
        }
    }
}

/// The badge the card labels the binding node with (pinned spellings).
pub(crate) fn badge(tier: Tier, counts: &[(String, usize)]) -> String {
    match tier {
        Tier::Unconfirmed => "[unconfirmed]".into(),
        Tier::Confirmed => "[confirmed]".into(),
        Tier::Attested => format!(
            "[attested: {}]",
            counts
                .iter()
                .map(|(v, n)| format!("{v} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The binding row's TSV tier annotation (the same grading, row-spelled).
fn tier_annotation(tier: Tier, counts: &[(String, usize)]) -> String {
    match tier {
        Tier::Unconfirmed => "tier: unconfirmed".into(),
        Tier::Confirmed => "tier: confirmed".into(),
        Tier::Attested => format!(
            "tier: attested ({})",
            counts
                .iter()
                .map(|(v, n)| format!("{v} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The pinned cell name for a binding-cell column, `None` for anything
/// else (a foreign column never joins the projection).
fn pinned_cell(cell: &str) -> Option<&'static str> {
    BINDING_CELLS.iter().copied().find(|c| *c == cell)
}

/// The schema object a citation cell resolves to — the TSV row's kind
/// column (the Reference Typing table's target vocabulary).
fn claim_kind(cell: &str) -> &'static str {
    match cell {
        "on" => "Transition",
        "verifies" => "Constraint",
        _ => "State",
    }
}

/// The drawing's node id for a resolved citation target: the machine
/// render keys its nodes on the QUALIFIED row ids (`f1.s1`, `f1.t1` —
/// the states view's convention, `graph::build` records from/to edges
/// qualified), so every machine-facing citation keeps the resolved
/// qualified id; a `verifies` citation carries no node (its frame is
/// the element).
fn claim_node(cell: &str, target: &str) -> Option<String> {
    match cell {
        "verifies" => None,
        _ => Some(target.to_string()),
    }
}

// ---------------------------------------------------------------------------
// The contract join (hh64 conventions)
// ---------------------------------------------------------------------------

/// One contract TOML as the card consumes it — the hh64 shape.
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct ContractToml {
    id: String,
    status: Option<String>,
    superseded_by: Option<String>,
    archetype: Option<String>,
    tests: BTreeMap<String, Vec<ContractTest>>,
}

/// One `[[tests.<runner>]]` entry: a non-empty `command` or `flags`
/// string (command preferred, the hh64 reading).
#[derive(Debug, Deserialize, Default)]
struct ContractTest {
    command: Option<String>,
    flags: Option<String>,
}

/// One loaded contract: identity, activity, and the two layers the card
/// renders from it.
#[derive(Debug)]
pub(crate) struct Contract {
    pub rel: String,
    pub id: String,
    pub archetype: Option<String>,
    pub tests: Vec<(String, String)>,
    pub active: bool,
    pub inactive_reason: String,
}

/// Every `*.toml` under `root`, depth-first with sorted entries — the
/// hh64 walk (recursive glob, deterministic order). An unreadable
/// directory refuses: a silently skipped subtree would read as absent
/// contracts (D3).
fn collect_tomls(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), ScenarioViewError> {
    let entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| out_of_scope(format!("{}: unreadable contracts dir — {e}", dir.display())))?
        .flatten()
        .map(|e| e.path())
        .collect();
    let mut sorted = entries;
    sorted.sort();
    for p in sorted {
        if p.is_dir() {
            collect_tomls(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "toml") {
            out.push(p);
        }
    }
    Ok(())
}

/// Load every contract under `dir` (the hh64 join's input walk): the
/// dir-root `config.toml` alone excluded, zero contracts refused, each
/// file shape-checked (id required non-empty; scalar cells strings;
/// `[[tests.<runner>]]` entries carrying a non-empty command or flags).
/// Sorted by rel path.
pub(crate) fn load_contracts(dir: &str) -> Result<Vec<Contract>, ScenarioViewError> {
    let root = Path::new(dir);
    if !root.is_dir() {
        return Err(out_of_scope(format!(
            "{dir} is not a directory — the contract join reads the contracts dir alone"
        )));
    }
    let mut paths = Vec::new();
    collect_tomls(root, &mut paths)?;
    let root_config = root.join("config.toml");
    paths.retain(|p| p != &root_config);
    if paths.is_empty() {
        return Err(out_of_scope(format!(
            "no contract files under {dir} — the scenario card needs at least one contract TOML"
        )));
    }
    let mut contracts = Vec::with_capacity(paths.len());
    for path in paths {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        contracts.push(load_contract(&path, &rel)?);
    }
    Ok(contracts)
}

/// Shape-check one contract file (the hh64 `load_contract` reading).
fn load_contract(path: &Path, rel: &str) -> Result<Contract, ScenarioViewError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| contract_invalid(format!("{rel}: unreadable contract TOML — {e}")))?;
    let data: ContractToml = toml::from_str(&text)
        .map_err(|e| contract_invalid(format!("{rel}: malformed contract TOML — {e}")))?;
    if data.id.trim().is_empty() {
        return Err(contract_invalid(format!("{rel}: contract carries no id")));
    }
    let mut tests = Vec::new();
    for (runner, entries) in &data.tests {
        for entry in entries {
            match entry.command.clone().or_else(|| entry.flags.clone()) {
                Some(payload) if !payload.is_empty() => tests.push((runner.clone(), payload)),
                _ => {
                    return Err(contract_invalid(format!(
                        "{rel}: tests.{runner} entry carries neither a command nor a flags string"
                    )));
                }
            }
        }
    }
    let status = data.status.as_deref().map(str::trim);
    let superseded_by = data.superseded_by.as_deref().map(str::trim).unwrap_or("");
    let active = status.unwrap_or("active") == "active" && superseded_by.is_empty();
    let inactive_reason = if superseded_by.is_empty() {
        format!("status: {}", status.unwrap_or("active"))
    } else {
        format!("superseded by {superseded_by}")
    };
    Ok(Contract {
        rel: rel.to_string(),
        id: data.id,
        archetype: data
            .archetype
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty()),
        tests,
        active,
        inactive_reason,
    })
}

/// The card's contract layers from the matching contracts (id == slug,
/// exact — the join key Revision 23 pins): active contracts contribute
/// archetype cells and DISTINCT test bindings; inactive ones annotate.
/// One (contract rel, value) layer cell pair.
type LayerPair = (String, String);
/// One (contract rel, runner, payload) test-binding triple.
type LayerTriple = (String, String, String);

fn contract_layers(
    contracts: &[Contract],
    slug: &str,
) -> (Vec<LayerPair>, Vec<LayerTriple>, Vec<LayerPair>) {
    let mut archetypes: BTreeSet<LayerPair> = BTreeSet::new();
    let mut tests: BTreeSet<LayerTriple> = BTreeSet::new();
    let mut inactive: Vec<LayerPair> = Vec::new();
    for c in contracts.iter().filter(|c| c.id == slug) {
        if !c.active {
            inactive.push((c.rel.clone(), c.inactive_reason.clone()));
            continue;
        }
        if let Some(a) = &c.archetype {
            archetypes.insert((c.rel.clone(), a.clone()));
        }
        for (runner, payload) in &c.tests {
            tests.insert((c.rel.clone(), runner.clone(), payload.clone()));
        }
    }
    (
        archetypes.into_iter().collect(),
        tests.into_iter().collect(),
        inactive,
    )
}

// ---------------------------------------------------------------------------
// The oracle verdict layer (read-only conform consumption)
// ---------------------------------------------------------------------------

/// The slug's verdict breakdown from an oracle JSONL file: parse the
/// corpus, classify it against the binding's own file (parse-level — no
/// lint gate, no compiled artifacts), and count the slug's records by
/// verdict. Sorted by verdict spelling.
pub(crate) fn load_verdicts(
    spec: &Spec,
    slug: &str,
    oracle: &str,
) -> Result<Vec<(String, usize)>, ScenarioViewError> {
    let bytes = std::fs::read(oracle).map_err(|e| ScenarioViewError {
        stage: "oracle",
        message: format!("cannot read the scenario corpus {oracle}: {e}"),
        hint: "pass an existing JSONL scenario corpus file — one {id, setup?, trace} object per line (--oracle)",
    })?;
    let text = String::from_utf8(bytes).map_err(|e| ScenarioViewError {
        stage: "corpus_parse",
        message: format!("the scenario corpus is not UTF-8 — {e}"),
        hint: "fix the scenario record — one JSON object per line: {id, setup?, trace}",
    })?;
    let corpus = conform::parse_corpus(&text).map_err(|e| ScenarioViewError {
        stage: "corpus_parse",
        message: e.message,
        hint: "fix the scenario record — one JSON object per line: {id, setup?, trace}",
    })?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for record in conform::classify_traces(spec, &corpus, false) {
        if record.scenario_id == slug {
            *counts
                .entry(record.verdict.as_str().to_string())
                .or_insert(0) += 1;
        }
    }
    Ok(counts.into_iter().collect())
}

// ---------------------------------------------------------------------------
// The projection core
// ---------------------------------------------------------------------------

/// The pure join: resolve the slug's binding row, lift the owning file's
/// folded machine, classify the binding cells' citations, grade the tier,
/// and load the contract and oracle layers. A slug with zero binding rows
/// returns the labeled-empty card (no contract or oracle input is even
/// read — the join key fires first); a slug bound by more than one row
/// refuses: the card projects exactly one binding row, and a silent
/// first-pick would be a lie about which claim rendered.
pub(crate) fn project(
    specs: &[Spec],
    slug: &str,
    contracts_dir: &str,
    oracle: Option<&str>,
) -> Result<ScenarioCard, ScenarioViewError> {
    let matches: Vec<(&Spec, &Row)> = specs
        .iter()
        .flat_map(|s| s.scenario.bindings.iter().map(move |b| (s, b)))
        .filter(|(_, b)| b.id == slug)
        .collect();
    if matches.is_empty() {
        return Ok(ScenarioCard::empty());
    }
    if matches.len() > 1 {
        let files: Vec<String> = matches.iter().map(|(s, _)| s.intent.id.clone()).collect();
        return Err(ScenarioViewError {
            stage: "ambiguous_slug",
            message: format!(
                "scenario slug {slug:?} binds in {} rows: {}",
                matches.len(),
                files.join(", ")
            ),
            hint: "narrow the corpus with an explicit file path — the card projects exactly one binding row",
        });
    }
    let (spec, binding) = matches[0];
    let file = spec.intent.id.clone();
    let anchor = format!("{file}.{slug}");
    let report = graph::build(specs);
    let kinds = graph::kind_index(specs);
    let machine = graph::states_projection(&report, &kinds)
        .into_iter()
        .find(|m| m.file == file);
    let (claims, claim_dangles) = collect_claims(&report, &kinds, &file, &anchor);
    let transition_dangles: Vec<DanglingRef> = report
        .dangling_refs
        .iter()
        .filter(|d| d.file == file && d.column.starts_with("transitions."))
        .cloned()
        .collect();
    let mut violations: Vec<graph::Violation> = report
        .violations
        .iter()
        .filter(|v| graph::owning_file(&v.to, &kinds) == file)
        .cloned()
        .collect();
    violations
        .sort_by(|a, b| (&a.to, &a.edge_kind, &a.reason).cmp(&(&b.to, &b.edge_kind, &b.reason)));
    let (tier, tier_counts) = {
        let evidence = match oracle {
            Some(path) => load_verdicts(spec, slug, path)?,
            None => Vec::new(),
        };
        grade(binding.cells.get("status").map(String::as_str), &evidence)
    };
    let (archetypes, tests, inactive_contracts) =
        contract_layers(&load_contracts(contracts_dir)?, slug);
    Ok(ScenarioCard {
        empty: false,
        anchor,
        file,
        tier,
        tier_counts,
        machine,
        claims,
        claim_dangles,
        transition_dangles,
        violations,
        archetypes,
        tests,
        inactive_contracts,
    })
}

/// Grade the tier from the binding row's optional `status` cell and the
/// slug's oracle evidence (D2): only the exact `confirmed` spelling
/// leaves the unconfirmed floor; evidence lifts confirmed to attested.
/// The value-set contract (`draft|confirmed`) is the format doc's — the
/// card grades mechanically and never invents a fourth tier.
fn grade(status: Option<&str>, evidence: &[(String, usize)]) -> (Tier, Vec<(String, usize)>) {
    match status.map(str::trim) {
        Some("confirmed") if !evidence.is_empty() => (Tier::Attested, evidence.to_vec()),
        Some("confirmed") => (Tier::Confirmed, Vec::new()),
        _ => (Tier::Unconfirmed, Vec::new()),
    }
}

/// Resolve the binding row's four cells off the graph report: edges whose
/// kind is `scenario_bindings.<cell>` anchored on this row. A citation is
/// the card's claim only when it resolves in the binding row's OWN file —
/// a foreign frame has no lifeline (Revision 23's own-file restriction),
/// so a cross-file-resolving cell rides the dangle list, annotated, never
/// highlighted. A wrong-kind citation is typing's beat — the card renders
/// whatever resolved. Returns (claims, dangles) in pinned cell order.
fn collect_claims(
    report: &graph::GraphReport,
    kinds: &BTreeMap<String, NodeKind>,
    file: &str,
    anchor: &str,
) -> (Vec<Claim>, Vec<(&'static str, String)>) {
    let mut resolved: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    let mut foreign: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for e in &report.edges {
        let Some(cell) = e
            .kind
            .strip_prefix(BINDING_EDGE_PREFIX)
            .and_then(pinned_cell)
        else {
            continue;
        };
        if e.from != anchor {
            continue;
        }
        if graph::owning_file(&e.to, kinds) == file {
            resolved.entry(cell).or_default().insert(e.to.clone());
        } else {
            foreign.entry(cell).or_default().insert(e.to.clone());
        }
    }
    let mut claims = Vec::new();
    let mut dangles = collect_claim_dangles(report, file, anchor);
    for cell in BINDING_CELLS {
        for target in resolved.get(cell).into_iter().flatten() {
            claims.push(Claim {
                cell,
                target: target.clone(),
                node: claim_node(cell, target),
            });
        }
        for target in foreign.get(cell).into_iter().flatten() {
            dangles.push((cell, target.clone()));
        }
    }
    (claims, dangles)
}

/// The unresolved binding-cell citations off the report's structured
/// dangling refs: this file, this row, the four cells — each renders
/// red-dashed and draws no edge and no node (specodelic-szen class).
fn collect_claim_dangles(
    report: &graph::GraphReport,
    file: &str,
    anchor: &str,
) -> Vec<(&'static str, String)> {
    let mut dangles: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for d in &report.dangling_refs {
        if d.file != file || d.anchor != anchor {
            continue;
        }
        let Some(cell) = d
            .column
            .strip_prefix(BINDING_EDGE_PREFIX)
            .and_then(pinned_cell)
        else {
            continue;
        };
        dangles.entry(cell).or_default().insert(d.target.clone());
    }
    let mut out = Vec::new();
    for cell in BINDING_CELLS {
        for target in dangles.get(cell).into_iter().flatten() {
            out.push((cell, target.clone()));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The edges TSV renderer
// ---------------------------------------------------------------------------

/// The card's TSV (`--view scenario <slug> --format edges`): one row per
/// projected fact in pinned layer order — the binding row (tier in the
/// annotation column), the machine's folded transitions (the states view
/// convention), the machine's dangling references, the resolved citation
/// rows, the citation dangling rows, and the contract and verdict layers,
/// each rendered or replaced by its labeled `no_*` element. An unbound
/// slug renders the labeled `no_projection` row alone. Six columns
/// throughout; contract-derived annotation text rides tab-escaped.
pub fn scenario_tsv(
    specs: &[Spec],
    slug: &str,
    contracts_dir: &str,
    oracle: Option<&str>,
) -> Result<String, ScenarioViewError> {
    let card = project(specs, slug, contracts_dir, oracle)?;
    Ok(render_tsv(&card))
}

fn render_tsv(card: &ScenarioCard) -> String {
    if card.empty {
        return format!("\t\tno_projection\t\t\t{NO_PROJECTION_NOTE}\n");
    }
    let mut out = String::new();
    out.push_str(&format!(
        "{}\tscenario_binding\tscenario.binding\t{}\tIntent\t{}\n",
        card.anchor,
        card.file,
        tier_annotation(card.tier, &card.tier_counts)
    ));
    if let Some(m) = &card.machine {
        for t in &m.transitions {
            let guards = if t.guards.is_empty() {
                String::new()
            } else {
                format!("guards: {}", t.guards.join(" "))
            };
            out.push_str(&format!(
                "{}\tTransition\ttransitions.folded\t{}\tState\t{}\n",
                t.id,
                t.to,
                guards.replace('\t', " ")
            ));
        }
    }
    for d in &card.transition_dangles {
        out.push_str(&format!(
            "{}\t\tdangling:{}\t\t\tunresolved target: {}\n",
            d.anchor, d.column, d.target
        ));
    }
    for claim in &card.claims {
        out.push_str(&format!(
            "{}\tscenario_binding\tscenario.{}\t{}\t{}\t\n",
            card.anchor,
            claim.cell,
            claim.target,
            claim_kind(claim.cell)
        ));
    }
    for (cell, target) in &card.claim_dangles {
        out.push_str(&format!(
            "{}\t\tdangling:{BINDING_EDGE_PREFIX}{}\t\t\tunresolved target: {}\n",
            card.anchor, cell, target
        ));
    }
    if card.archetypes.is_empty() {
        out.push_str(&format!("\t\tno_archetype\t\t\t{NO_ARCHETYPE_NOTE}\n"));
    }
    for (rel, archetype) in &card.archetypes {
        out.push_str(&format!(
            "\t\tscenario.archetype\t\t\t{}\n",
            graph::escape_tab_free(&format!("{archetype} — contract {rel}"))
        ));
    }
    for (rel, reason) in &card.inactive_contracts {
        out.push_str(&format!(
            "\t\tscenario.contract_inactive\t\t\t{}\n",
            graph::escape_tab_free(&format!("{rel} ({reason})"))
        ));
    }
    if card.tests.is_empty() {
        out.push_str(&format!(
            "\t\tno_test_bindings\t\t\t{NO_TEST_BINDINGS_NOTE}\n"
        ));
    }
    for (rel, runner, payload) in &card.tests {
        out.push_str(&format!(
            "\t\tscenario.test_binding\t\t\t{}\n",
            graph::escape_tab_free(&format!("{runner}: {payload} — contract {rel}"))
        ));
    }
    if card.tier_counts.is_empty() {
        out.push_str(&format!(
            "\t\tno_conform_records\t\t\t{NO_CONFORM_RECORDS_NOTE}\n"
        ));
    }
    for (verdict, count) in &card.tier_counts {
        out.push_str(&format!("\t\tscenario.verdict\t\t\t{verdict} ×{count}\n"));
    }
    out
}

// ---------------------------------------------------------------------------
// The dot renderer
// ---------------------------------------------------------------------------

/// The card's DOT (`--format dot`): the binding row as a note node
/// carrying its tier badge, the folded machine (states view conventions:
/// fan-in suffixes, solid labeled edges) with claimed elements bold, the
/// given/asserts citations as dotted claim edges (D8: dotted =
/// traceability), the verifies citations as gray note frames attached by
/// a dashed link (`constraint_guards_are_frames` precedent), typing
/// violations and dangling references as red-dashed annotation elements —
/// citation dangles drawing no edge and no node. An unbound slug renders
/// the labeled `no_projection` note node.
pub fn scenario_dot(
    specs: &[Spec],
    slug: &str,
    contracts_dir: &str,
    oracle: Option<&str>,
) -> Result<String, ScenarioViewError> {
    let card = project(specs, slug, contracts_dir, oracle)?;
    Ok(render_dot(&card))
}

fn render_dot(card: &ScenarioCard) -> String {
    let mut out = String::from(
        "digraph scenario {\n  rankdir=LR;\n  node [shape=box, style=rounded, fontsize=11];\n  edge [color=gray30, arrowsize=0.7];\n",
    );
    if card.empty {
        out.push_str(&format!(
            "  \"no_projection\" [shape=box, color=red, style=dashed, label=\"no_projection: {}\"];\n",
            dot_escape(NO_PROJECTION_NOTE)
        ));
        out.push_str("}\n");
        return out;
    }
    let claimed: BTreeSet<&str> = card
        .claims
        .iter()
        .filter(|c| c.cell != "on")
        .filter_map(|c| c.node.as_deref())
        .collect();
    let on_claims: BTreeSet<&str> = card
        .claims
        .iter()
        .filter(|c| c.cell == "on")
        .map(|c| c.target.as_str())
        .collect();
    dot_scenario_node(&mut out, card);
    if let Some(m) = &card.machine {
        for s in &m.states {
            let suffix = graph::states_fan_in_suffix(m, s);
            let highlight = if claimed.contains(s.as_str()) {
                ", style=\"rounded,bold\""
            } else {
                ""
            };
            out.push_str(&format!(
                "    \"{}\" [label=\"{}\"{}];\n",
                dot_escape(s),
                dot_escape(&format!("{s}{suffix}")),
                highlight
            ));
        }
        for t in &m.transitions {
            if t.from.is_empty() || t.to.is_empty() {
                continue; // half-folded: the dangling annotation carries it
            }
            let highlight = if on_claims.contains(t.id.as_str()) {
                ", style=bold"
            } else {
                ""
            };
            out.push_str(&format!(
                "    \"{}\" -> \"{}\" [label=\"{}\"{}];\n",
                dot_escape(&t.from),
                dot_escape(&t.to),
                dot_escape(&graph::states_label(t)),
                highlight
            ));
        }
    }
    // on-citations draw no claim edge: their element IS the folded edge
    // (already bold above) — a claim edge would phantom a transition node.
    for claim in &card.claims {
        if claim.cell == "on" {
            continue;
        }
        let Some(node) = &claim.node else { continue };
        out.push_str(&format!(
            "    \"{}\" -> \"{}\" [label=\"{}\", style=dotted];\n",
            dot_escape(&card.anchor),
            dot_escape(node),
            claim.cell
        ));
    }
    for constraint in card.claims.iter().filter(|c| c.cell == "verifies") {
        let frame = format!("frame_{}", constraint.target);
        out.push_str(&format!(
            "    \"{}\" [shape=note, color=gray30, label=\"verifies: {}\"];\n    \"{}\" -> \"{}\" [style=dashed, color=gray30, label=\"verifies\"];\n",
            dot_escape(&frame),
            dot_escape(&constraint.target),
            dot_escape(&frame),
            dot_escape(&card.anchor)
        ));
    }
    for (i, v) in card.violations.iter().enumerate() {
        out.push_str(&format!(
            "    \"violation_{}\" [shape=box, color=red, style=dashed, label=\"violation: {}: {}\"];\n    \"violation_{}\" -> \"{}\" [style=dashed, color=red, label=\"{}\"];\n",
            i + 1,
            dot_escape(&v.edge_kind),
            dot_escape(&v.reason),
            i + 1,
            dot_escape(&v.to),
            dot_escape(&v.edge_kind)
        ));
    }
    for (i, from_state, column, target) in card.machine_dangle_annotations() {
        out.push_str(&format!(
            "    \"dangling_{}\" [shape=box, color=red, style=dashed, label=\"dangling: {}: {}\"];\n",
            i,
            dot_escape(&column),
            dot_escape(&target)
        ));
        if let Some(state) = from_state {
            out.push_str(&format!(
                "    \"dangling_{}\" -> \"{}\" [style=dashed, color=red, label=\"{}\"];\n",
                i,
                dot_escape(&state),
                dot_escape(&column)
            ));
        }
    }
    let machine_dangles = card.machine_dangle_annotations().len();
    for (offset, (cell, target)) in card.claim_dangles.iter().enumerate() {
        out.push_str(&format!(
            "    \"dangling_{}\" [shape=box, color=red, style=dashed, label=\"dangling: {BINDING_EDGE_PREFIX}{}: {}\"];\n",
            machine_dangles + offset + 1,
            cell,
            dot_escape(target)
        ));
    }
    for (rel, reason) in &card.inactive_contracts {
        out.push_str(&format!(
            "    \"contract_{}\" [shape=box, style=dashed, color=gray30, label=\"contract inactive: {} ({})\"];\n",
            dot_escape(rel),
            dot_escape(rel),
            dot_escape(reason)
        ));
    }
    dot_contract_verdict_layers(&mut out, card);
    out.push_str("}\n");
    out
}

/// The contract and verdict layers in the drawing — the TSV rows rendered
/// as gray note elements, each absent layer its labeled red-dashed
/// `no_*` element (the all-format convention of every view's absences).
fn dot_contract_verdict_layers(out: &mut String, card: &ScenarioCard) {
    if card.archetypes.is_empty() {
        out.push_str(&format!(
            "    \"no_archetype\" [shape=box, color=red, style=dashed, label=\"no_archetype: {}\"];\n",
            dot_escape(NO_ARCHETYPE_NOTE)
        ));
    }
    for (rel, archetype) in &card.archetypes {
        out.push_str(&format!(
            "    \"archetype_{}\" [shape=note, color=gray30, label=\"archetype: {} — contract {}\"];\n",
            dot_escape(rel),
            dot_escape(archetype),
            dot_escape(rel)
        ));
    }
    if card.tests.is_empty() {
        out.push_str(&format!(
            "    \"no_test_bindings\" [shape=box, color=red, style=dashed, label=\"no_test_bindings: {}\"];\n",
            dot_escape(NO_TEST_BINDINGS_NOTE)
        ));
    }
    for (rel, runner, payload) in &card.tests {
        out.push_str(&format!(
            "    \"test_{}_{}\" [shape=note, color=gray30, label=\"test: {} — contract {}\"];\n",
            dot_escape(rel),
            dot_escape(runner),
            dot_escape(&format!("{runner}: {payload}")),
            dot_escape(rel)
        ));
    }
    if card.tier_counts.is_empty() {
        out.push_str(&format!(
            "    \"no_conform_records\" [shape=box, color=red, style=dashed, label=\"no_conform_records: {}\"];\n",
            dot_escape(NO_CONFORM_RECORDS_NOTE)
        ));
    }
    for (verdict, count) in &card.tier_counts {
        out.push_str(&format!(
            "    \"verdict_{}\" [shape=note, color=gray30, label=\"verdict: {} ×{}\"];\n",
            dot_escape(verdict),
            dot_escape(verdict),
            count
        ));
    }
}

fn dot_scenario_node(out: &mut String, card: &ScenarioCard) {
    let badge = badge(card.tier, &card.tier_counts);
    let attrs = match card.tier {
        Tier::Unconfirmed => ", style=dashed, color=gray30",
        Tier::Confirmed => "",
        Tier::Attested => ", style=bold",
    };
    out.push_str(&format!(
        "    \"{}\" [shape=note{}, label=\"{} {}\"];\n",
        dot_escape(&card.anchor),
        attrs,
        dot_escape(&card.anchor),
        dot_escape(&badge)
    ));
}

fn dot_escape(text: &str) -> String {
    graph::dot_escape(text)
}

// ---------------------------------------------------------------------------
// The mermaid renderer
// ---------------------------------------------------------------------------

/// The card's mermaid (`--format mermaid`): the same projection as the
/// dot render — tier-classed binding node (`unconfirmed` hatched, the
/// strongest tier green), claimed machine elements bold, dotted claim
/// edges, verifies frames, red-dashed violations and citation dangles
/// (no edges, no phantom nodes). Class names are this view's own pinned
/// grammar: `claimed` bolds, `unconfirmed` hatches gray, `attested`
/// marks the strongest tier, `violation` stays the corpus-wide red dash,
/// `inactive` grays a non-contributing contract.
pub fn scenario_mermaid(
    specs: &[Spec],
    slug: &str,
    contracts_dir: &str,
    oracle: Option<&str>,
) -> Result<String, ScenarioViewError> {
    let card = project(specs, slug, contracts_dir, oracle)?;
    Ok(render_mermaid(&card))
}

fn render_mermaid(card: &ScenarioCard) -> String {
    let mut out = String::from(
        "%% scenario card — one slug's binding-joined projection: machine, confidence, archetype, test bindings, verdicts (add-scenario-card)\nflowchart LR\n",
    );
    if card.empty {
        out.push_str(&format!(
            "  no_projection[\"no_projection: {}\"]:::violation\n",
            mermaid_escape(NO_PROJECTION_NOTE)
        ));
        out.push_str("  classDef violation stroke:red,stroke-dasharray:5 5\n");
        return out;
    }
    let machine_dangles = card.machine_dangle_annotations();
    let dangle_count = machine_dangles.len() + card.claim_dangles.len();
    let reserved: BTreeSet<String> = (1..=dangle_count)
        .map(|n| format!("dangling_{n}"))
        .chain((1..=card.violations.len()).map(|n| format!("violation_{n}")))
        .collect();
    let (names, frame_names) = mermaid_names(card, &reserved);
    mermaid_node_declarations(&mut out, card, &names, &frame_names);
    let mut styles: Vec<(usize, String)> = Vec::new();
    mermaid_links(&mut out, card, &names, &frame_names, &mut styles);
    for (index, css) in styles {
        out.push_str(&format!("  linkStyle {index} {css}\n"));
    }
    out.push_str("  classDef claimed stroke-width:3px\n");
    out.push_str("  classDef unconfirmed stroke:gray30,stroke-dasharray:6 3\n");
    out.push_str("  classDef attested stroke:darkgreen,stroke-width:3px\n");
    out.push_str("  classDef violation stroke:red,stroke-dasharray:5 5\n");
    out.push_str("  classDef inactive stroke:gray30,stroke-dasharray:5 5\n");
    mermaid_annotations(&mut out, card, &names, &machine_dangles);
    out
}

/// Every node id the card draws plus its sanitized mermaid name: machine
/// states, citation nodes, the binding anchor, violation targets, frame
/// ids, and inactive-contract ids. The frame names come back separately
/// (qualified constraint id → sanitized frame name).
fn mermaid_names(
    card: &ScenarioCard,
    reserved: &BTreeSet<String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut ids: BTreeSet<String> = BTreeSet::from([card.anchor.clone()]);
    if let Some(m) = &card.machine {
        ids.extend(m.states.iter().cloned());
    }
    for claim in &card.claims {
        if claim.cell == "on" {
            continue; // the on-citation's element is its folded edge
        }
        if let Some(node) = &claim.node {
            ids.insert(node.clone());
        }
    }
    for v in &card.violations {
        ids.insert(v.to.clone());
    }
    for claim in card.claims.iter().filter(|c| c.cell == "verifies") {
        ids.insert(format!("frame_{}", claim.target));
    }
    for (rel, _) in &card.inactive_contracts {
        ids.insert(format!("contract_{rel}"));
    }
    ids.extend(card.layer_annotation_ids());
    let names = mermaid_escape_ids(&ids, reserved);
    let frame_ids: BTreeSet<String> = card
        .claims
        .iter()
        .filter(|c| c.cell == "verifies")
        .map(|c| format!("frame_{}", c.target))
        .collect();
    let frame_names = mermaid_escape_ids(&frame_ids, &names.values().cloned().collect());
    (names, frame_names)
}

fn mermaid_escape_ids(
    ids: &BTreeSet<String>,
    reserved: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    graph::mermaid_node_ids(ids, reserved)
}

fn mermaid_node_declarations(
    out: &mut String,
    card: &ScenarioCard,
    names: &BTreeMap<String, String>,
    frame_names: &BTreeMap<String, String>,
) {
    let claimed: BTreeSet<&str> = card
        .claims
        .iter()
        .filter(|c| c.cell != "on")
        .filter_map(|c| c.node.as_deref())
        .collect();
    let badge = badge(card.tier, &card.tier_counts);
    let tier_class = match card.tier {
        Tier::Unconfirmed => ":::unconfirmed",
        Tier::Confirmed => "",
        Tier::Attested => ":::attested",
    };
    out.push_str(&format!(
        "  {}[\"{} {}\"]{}\n",
        names[&card.anchor],
        mermaid_escape(&card.anchor),
        mermaid_escape(&badge),
        tier_class
    ));
    if let Some(m) = &card.machine {
        for s in &m.states {
            let suffix = graph::states_fan_in_suffix(m, s);
            let class = if claimed.contains(s.as_str()) {
                ":::claimed"
            } else {
                ""
            };
            out.push_str(&format!(
                "  {}[\"{}\"]{}\n",
                names[s],
                mermaid_escape(&format!("{s}{suffix}")),
                class
            ));
        }
    }
    for constraint in card.claims.iter().filter(|c| c.cell == "verifies") {
        let frame_id = format!("frame_{}", constraint.target);
        out.push_str(&format!(
            "  {}([\"verifies: {}\"])\n",
            frame_names[&frame_id],
            mermaid_escape(&constraint.target)
        ));
    }
    for (rel, reason) in &card.inactive_contracts {
        let id = format!("contract_{rel}");
        out.push_str(&format!(
            "  {}[\"contract inactive: {}\"]:::inactive\n",
            names[&id],
            mermaid_escape(&format!("{rel} ({reason})"))
        ));
    }
    mermaid_contract_verdict_layers(out, card, names);
}

/// The contract and verdict layers as labeled nodes — the TSV rows
/// rendered, each absent layer its labeled red-dashed `no_*` element
/// (the all-format convention of every view's absences).
fn mermaid_contract_verdict_layers(
    out: &mut String,
    card: &ScenarioCard,
    names: &BTreeMap<String, String>,
) {
    if card.archetypes.is_empty() {
        out.push_str(&format!(
            "  no_archetype[\"no_archetype: {}\"]:::violation\n",
            mermaid_escape(NO_ARCHETYPE_NOTE)
        ));
    }
    for (rel, archetype) in &card.archetypes {
        let id = format!("archetype: {} — contract {}", archetype, rel);
        out.push_str(&format!(
            "  {}[\"{}\"]\n",
            names[&id],
            mermaid_escape(&format!("archetype: {archetype} — contract {rel}"))
        ));
    }
    if card.tests.is_empty() {
        out.push_str(&format!(
            "  no_test_bindings[\"no_test_bindings: {}\"]:::violation\n",
            mermaid_escape(NO_TEST_BINDINGS_NOTE)
        ));
    }
    for (rel, runner, payload) in &card.tests {
        let id = format!("test: {runner}: {payload} — contract {rel}");
        out.push_str(&format!(
            "  {}[\"{}\"]\n",
            names[&id],
            mermaid_escape(&format!("test: {runner}: {payload} — contract {rel}"))
        ));
    }
    if card.tier_counts.is_empty() {
        out.push_str(&format!(
            "  no_conform_records[\"no_conform_records: {}\"]:::violation\n",
            mermaid_escape(NO_CONFORM_RECORDS_NOTE)
        ));
    }
    for (verdict, count) in &card.tier_counts {
        let id = format!("verdict: {verdict} ×{count}");
        out.push_str(&format!(
            "  {}[\"{}\"]\n",
            names[&id],
            mermaid_escape(&format!("verdict: {verdict} ×{count}"))
        ));
    }
}

/// The card's link lines (sorted + deduped, the `render_mermaid`
/// discipline) with the `linkStyle` CSS each grammar role needs: claimed
/// folded edges bold, citation edges dotted, frames and violations dash.
fn mermaid_links(
    out: &mut String,
    card: &ScenarioCard,
    names: &BTreeMap<String, String>,
    frame_names: &BTreeMap<String, String>,
    styles: &mut Vec<(usize, String)>,
) {
    let on_claims: BTreeSet<&str> = card
        .claims
        .iter()
        .filter(|c| c.cell == "on")
        .map(|c| c.target.as_str())
        .collect();
    let mut links: BTreeMap<String, Option<&'static str>> = BTreeMap::new();
    if let Some(m) = &card.machine {
        for t in &m.transitions {
            if t.from.is_empty() || t.to.is_empty() {
                continue; // half-folded: the dangling annotation carries it
            }
            let css = if on_claims.contains(t.id.as_str()) {
                Some("stroke-width:3px")
            } else {
                None
            };
            links.insert(
                format!(
                    "  {} -->|\"{}\"| {}\n",
                    names[&t.from],
                    mermaid_escape(&graph::states_label(t)),
                    names[&t.to]
                ),
                css,
            );
        }
    }
    // on-citations draw no claim edge: their element IS the folded edge
    // (already bold above) — a claim edge would phantom a transition node.
    for claim in &card.claims {
        if claim.cell == "on" {
            continue;
        }
        let Some(node) = &claim.node else { continue };
        links.insert(
            format!(
                "  {} -->|\"{}\"| {}\n",
                names[&card.anchor], claim.cell, names[node]
            ),
            Some("stroke-dasharray:2 2"),
        );
    }
    for constraint in card.claims.iter().filter(|c| c.cell == "verifies") {
        let frame_id = format!("frame_{}", constraint.target);
        links.insert(
            format!(
                "  {} -.->|\"verifies\"| {}\n",
                frame_names[&frame_id], names[&card.anchor]
            ),
            None,
        );
    }
    for (i, v) in card.violations.iter().enumerate() {
        let target = &names[&v.to];
        out.push_str(&format!(
            "  violation_{}([\"violation: {}\"]):::violation\n",
            i + 1,
            mermaid_escape(&format!("{}: {}", v.edge_kind, v.reason))
        ));
        links.insert(
            format!(
                "  violation_{} -.->|\"{}\"| {}\n",
                i + 1,
                mermaid_escape(&v.edge_kind),
                target
            ),
            None,
        );
    }
    for (index, (line, css)) in links.iter().enumerate() {
        out.push_str(line);
        if let Some(c) = css {
            styles.push((index, (*c).to_string()));
        }
    }
}

/// The red-dashed annotation elements: the machine context's dangling
/// references (states view convention, anchored on their from-state when
/// the anchor transition stayed in the fold) and the citation dangles —
/// the latter drawing no edge and no node (specodelic-szen class).
fn mermaid_annotations(
    out: &mut String,
    card: &ScenarioCard,
    names: &BTreeMap<String, String>,
    machine_dangles: &[(usize, Option<String>, String, String)],
) {
    for (i, from_state, column, target) in machine_dangles {
        out.push_str(&format!(
            "  dangling_{}([\"dangling: {}\"]):::violation\n",
            i,
            mermaid_escape(&format!("{column}: {target}"))
        ));
        if let Some(state) = from_state {
            match names.get(state) {
                Some(state_name) => out.push_str(&format!(
                    "  dangling_{} -.->|\"{}\"| {}\n",
                    i,
                    mermaid_escape(column),
                    state_name
                )),
                None => {
                    let declared = mermaid_escape_ids(
                        &BTreeSet::from([state.clone()]),
                        &names.values().cloned().collect(),
                    );
                    out.push_str(&format!(
                        "  {}[\"{}\"]:::violation\n",
                        declared[state],
                        mermaid_escape(state)
                    ));
                    out.push_str(&format!(
                        "  dangling_{} -.->|\"{}\"| {}\n",
                        i,
                        mermaid_escape(column),
                        declared[state]
                    ));
                }
            }
        }
    }
    let machine_dangle_count = machine_dangles.len();
    for (offset, (cell, target)) in card.claim_dangles.iter().enumerate() {
        out.push_str(&format!(
            "  dangling_{}([\"dangling: {BINDING_EDGE_PREFIX}{}: {}\"]):::violation\n",
            machine_dangle_count + offset + 1,
            cell,
            mermaid_escape(target)
        ));
    }
}

fn mermaid_escape(text: &str) -> String {
    graph::mermaid_escape(text)
}

impl ScenarioCard {
    /// The contract/verdict annotation ids the mermaid drawing declares —
    /// the label text itself (sanitize is injective on distinct strings).
    fn layer_annotation_ids(&self) -> BTreeSet<String> {
        let mut ids: BTreeSet<String> = BTreeSet::new();
        if self.archetypes.is_empty() {
            ids.insert("no_archetype".into());
        }
        for (rel, archetype) in &self.archetypes {
            ids.insert(format!("archetype: {archetype} — contract {rel}"));
        }
        if self.tests.is_empty() {
            ids.insert("no_test_bindings".into());
        }
        for (rel, runner, payload) in &self.tests {
            ids.insert(format!("test: {runner}: {payload} — contract {rel}"));
        }
        if self.tier_counts.is_empty() {
            ids.insert("no_conform_records".into());
        }
        for (verdict, count) in &self.tier_counts {
            ids.insert(format!("verdict: {verdict} ×{count}"));
        }
        ids
    }

    /// The machine context's dangling annotations (the states view's
    /// helper over this card's machine and transition dangles only).
    fn machine_dangle_annotations(&self) -> Vec<(usize, Option<String>, String, String)> {
        match &self.machine {
            Some(m) => graph::states_dangling_annotations(
                std::slice::from_ref(m),
                &self.transition_dangles,
            ),
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::parse_str;

    /// The f1 card fixture: one machine, one binding row claiming given +
    /// two exercised transitions + asserts + one verifies constraint.
    const CARD_SPEC: &str = r#"---
id: f1
kind: intent
statement: "THE f1 machine SHALL move from s1 to s3 through s2."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|--------------------|
| c1 | invariant | `every s2 arrival passed the c1 gate` | [[f1]] |

## Model

### States
- `s1`
- `s2`
- `s3`

### Transitions

| id | from | to | guard |
|----|------|-----|--------------------|
| t1 | s1 | s2 | [[f1.c1]] |
| t2 | s2 | s3 |  |
| t3 | s1 | s3 |  |

## Requirements

### Requirement: Card rendering

The card SHALL render the claimed machine elements.

#### Scenario: renders the claimed machine elements

- **WHEN** the card projects the binding
- **THEN** the claimed elements render highlighted

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| renders-card | [[f1.s1]] | [[f1.t1]] [[f1.t2]] | [[f1.s3]] | [[f1.c1]] |
"#;

    fn write_contract(dir: &std::path::Path, name: &str, body: &str) -> String {
        let contracts = dir.join("contracts");
        std::fs::create_dir_all(&contracts).expect("contracts dir");
        std::fs::write(contracts.join(name), body).expect("contract file");
        contracts.to_string_lossy().to_string()
    }

    const ACTIVE_CONTRACT: &str = "id = \"renders-card\"\narchetype = \"PF\"\nstatus = \"active\"\nsuperseded_by = \"\"\n\n[[tests.cargo]]\nflags = \"renders_card_test\"\n";

    /// The spec corpus plus its contracts dir — the tempdir guard comes
    /// back too (dropping it deletes the contracts the card reads).
    fn card_fixture() -> (Vec<Spec>, String, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(dir.path(), "renders-card.toml", ACTIVE_CONTRACT);
        (vec![parse_str(CARD_SPEC).expect("parses")], contracts, dir)
    }

    #[test]
    fn grade_tiers_are_the_pinned_ladder() {
        assert_eq!(grade(None, &[]).0, Tier::Unconfirmed);
        assert_eq!(grade(Some("draft"), &[]).0, Tier::Unconfirmed);
        assert_eq!(grade(Some("confirmed"), &[]).0, Tier::Confirmed);
        assert_eq!(
            grade(Some("confirmed"), &[("permitted".into(), 1)]).0,
            Tier::Attested
        );
    }

    #[test]
    fn badges_and_annotations_carry_the_pinned_spellings() {
        assert_eq!(badge(Tier::Unconfirmed, &[]), "[unconfirmed]");
        assert_eq!(badge(Tier::Confirmed, &[]), "[confirmed]");
        assert_eq!(
            badge(
                Tier::Attested,
                &[("permitted".into(), 2), ("unknown".into(), 1)]
            ),
            "[attested: permitted 2, unknown 1]"
        );
        assert_eq!(tier_annotation(Tier::Unconfirmed, &[]), "tier: unconfirmed");
        assert_eq!(
            tier_annotation(Tier::Attested, &[("permitted".into(), 1)]),
            "tier: attested (permitted 1)"
        );
    }

    #[test]
    fn claim_nodes_keep_the_qualified_row_id() {
        // The machine render keys nodes on qualified row ids (the states
        // view's convention), so citations match them qualified.
        assert_eq!(claim_node("given", "f1.s1"), Some("f1.s1".into()));
        assert_eq!(claim_node("asserts", "f1.s3"), Some("f1.s3".into()));
        assert_eq!(claim_node("on", "f1.t1"), Some("f1.t1".into()));
        assert_eq!(claim_node("verifies", "f1.c1"), None);
    }

    #[test]
    fn project_classifies_resolved_citations_and_dangles() {
        // The same fixture with a phantom `on` citation: the resolved
        // cells keep their targets, the phantom rides the dangle list.
        let phantom = CARD_SPEC.replace(
            "| renders-card | [[f1.s1]] | [[f1.t1]] [[f1.t2]] | [[f1.s3]] | [[f1.c1]] |",
            "| renders-card | [[f1.s1]] | [[f1.t1]] [[f1.ghost]] | [[f1.s3]] | [[f1.c1]] |",
        );
        let specs = vec![parse_str(&phantom).expect("parses")];
        let dir = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(dir.path(), "renders-card.toml", ACTIVE_CONTRACT);
        let card = project(&specs, "renders-card", &contracts, None).expect("projects");
        let on: Vec<_> = card
            .claims
            .iter()
            .filter(|c| c.cell == "on")
            .map(|c| c.target.as_str())
            .collect();
        assert_eq!(on, ["f1.t1"], "only the resolved on-citation claims");
        assert_eq!(
            card.claim_dangles,
            vec![("on", "f1.ghost".to_string())],
            "the phantom on-citation dangles, never claims"
        );
    }

    #[test]
    fn a_foreign_resolving_cell_dangles_instead_of_claiming() {
        let own = r#"---
id: demo.own
kind: intent
statement: "THE own machine SHALL bind its own scenario."
---

## Model

### States
- `s1`
- `s2`

### Transitions

| id | from | to | guard |
|----|------|-----|-------|
| t1 | s1 | s2 |  |

## Requirements

### Requirement: Own binding

The card SHALL bind own-file rows only.

#### Scenario: binds own rows

- **WHEN** the binding cites an own-file row and a foreign row
- **THEN** only the own-file row claims

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| binds-own | [[demo.own.s1]] | [[demo.own.t1]] | [[demo.other.s1]] |  |
"#;
        let other = r#"---
id: demo.other
kind: intent
statement: "THE other machine SHALL hold its own states."
---

## Model

### States
- `s1`
"#;
        let specs = vec![
            parse_str(own).expect("parses"),
            parse_str(other).expect("parses"),
        ];
        let dir = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(dir.path(), "binds-own.toml", ACTIVE_CONTRACT);
        let card = project(&specs, "binds-own", &contracts, None).expect("projects");
        let cells: Vec<&str> = card.claims.iter().map(|c| c.cell).collect();
        assert_eq!(cells, ["given", "on"], "only the own-file citations claim");
        assert_eq!(
            card.claim_dangles,
            vec![("asserts", "demo.other.s1".to_string())],
            "the foreign frame has no lifeline — it dangles, annotated"
        );
    }

    #[test]
    fn project_is_empty_for_an_unbound_slug_before_any_input_load() {
        let specs = vec![parse_str(CARD_SPEC).expect("parses")];
        // A nonexistent contracts dir would refuse a BOUND slug — the
        // join key fires first, so an unbound slug is the labeled empty
        // card regardless.
        let card = project(&specs, "no-such-binding", "/nonexistent/contracts", None)
            .expect("unbound slug is not an error");
        assert!(card.empty);
        assert_eq!(
            render_tsv(&card),
            format!("\t\tno_projection\t\t\t{NO_PROJECTION_NOTE}\n")
        );
    }

    #[test]
    fn project_refuses_an_ambiguous_slug() {
        let specs = vec![
            parse_str(CARD_SPEC).expect("parses"),
            parse_str(CARD_SPEC).expect("parses"),
        ];
        let dir = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(dir.path(), "renders-card.toml", ACTIVE_CONTRACT);
        let err = project(&specs, "renders-card", &contracts, None).expect_err("refuses");
        assert_eq!(err.stage, "ambiguous_slug");
        assert!(
            err.message.contains("f1, f1"),
            "names the binding files: {}",
            err.message
        );
    }

    #[test]
    fn contract_layers_join_by_exact_id_and_respect_activity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(
            dir.path(),
            "mixed.toml",
            "id = \"renders-card\"\narchetype = \"PF\"\nstatus = \"active\"\n\n[[tests.cargo]]\nflags = \"a\"\n\n[[tests.pytest]]\ncommand = \"pytest -k a\"\n",
        );
        let (archetypes, tests, inactive) =
            contract_layers(&load_contracts(&contracts).expect("loads"), "renders-card");
        assert_eq!(archetypes, [("mixed.toml".into(), "PF".into())]);
        assert_eq!(
            tests,
            [
                ("mixed.toml".into(), "cargo".into(), "a".into()),
                ("mixed.toml".into(), "pytest".into(), "pytest -k a".into()),
            ]
        );
        assert!(inactive.is_empty());

        // An inactive contract contributes nothing but annotates (hh64).
        let dir2 = tempfile::tempdir().expect("tempdir");
        let contracts2 = write_contract(
            dir2.path(),
            "retired.toml",
            "id = \"renders-card\"\narchetype = \"CE\"\nstatus = \"retired\"\n",
        );
        let (archetypes, tests, inactive) =
            contract_layers(&load_contracts(&contracts2).expect("loads"), "renders-card");
        assert!(archetypes.is_empty() && tests.is_empty());
        assert_eq!(
            inactive,
            [("retired.toml".into(), "status: retired".into())]
        );
    }

    #[test]
    fn contract_loading_refuses_out_of_scope_and_malformed() {
        // Not a directory.
        let err = load_contracts("/nonexistent/contracts").expect_err("refused");
        assert_eq!(err.stage, "contracts_dir");
        // Empty directory.
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("empty")).expect("dir");
        let err = load_contracts(&dir.path().join("empty").to_string_lossy()).expect_err("refused");
        assert_eq!(err.stage, "contracts_dir");
        assert!(err.message.contains("no contract files under"));
        // Malformed contract: no id.
        let dir2 = tempfile::tempdir().expect("tempdir");
        let contracts = write_contract(dir2.path(), "bad.toml", "description = \"x\"\n");
        let err = load_contracts(&contracts).expect_err("refused");
        assert_eq!(err.stage, "contract_invalid");
        assert!(err.message.contains("carries no id"));
        // Root config.toml alone is excluded; the walk still finds others.
        let dir3 = tempfile::tempdir().expect("tempdir");
        let contracts3 = write_contract(dir3.path(), "real.toml", ACTIVE_CONTRACT);
        std::fs::write(
            dir3.path().join("contracts").join("config.toml"),
            "tool_version = \"9.9\"\n",
        )
        .expect("root config");
        let loaded = load_contracts(&contracts3).expect("loads");
        assert_eq!(loaded.len(), 1, "the dir-root config.toml is excluded");
        assert_eq!(loaded[0].id, "renders-card");
    }

    #[test]
    fn tsv_renders_the_pinned_layer_order() {
        let (specs, contracts, _dir) = card_fixture();
        let card = project(&specs, "renders-card", &contracts, None).expect("projects");
        let tsv = render_tsv(&card);
        let lines: Vec<&str> = tsv.lines().collect();
        assert_eq!(
            lines[0],
            "f1.renders-card\tscenario_binding\tscenario.binding\tf1\tIntent\ttier: unconfirmed",
        );
        // The machine's folded rows (states view convention, sorted by id).
        assert!(
            lines.contains(&"f1.t1\tTransition\ttransitions.folded\tf1.s2\tState\tguards: f1.c1")
        );
        assert!(lines.contains(&"f1.t2\tTransition\ttransitions.folded\tf1.s3\tState\t"));
        // Citation rows in pinned cell order.
        let given = lines
            .iter()
            .position(|l| l.contains("\tscenario.given\t"))
            .expect("given row");
        let on = lines
            .iter()
            .position(|l| l.contains("\tscenario.on\t"))
            .expect("on row");
        let verifies = lines
            .iter()
            .position(|l| l.contains("\tscenario.verifies\t"))
            .expect("verifies row");
        assert!(given < on && on < verifies, "pinned cell order:\n{tsv}");
        assert!(
            lines.contains(&"f1.renders-card\tscenario_binding\tscenario.given\tf1.s1\tState\t")
        );
        assert!(
            lines.contains(&"f1.renders-card\tscenario_binding\tscenario.on\tf1.t2\tTransition\t")
        );
        assert!(lines.contains(
            &"f1.renders-card\tscenario_binding\tscenario.verifies\tf1.c1\tConstraint\t"
        ));
        // The contract layers render; the verdict layer is its labeled element.
        assert!(lines.contains(&"\t\tscenario.archetype\t\t\tPF — contract renders-card.toml"));
        assert!(lines.contains(
            &"\t\tscenario.test_binding\t\t\tcargo: renders_card_test — contract renders-card.toml"
        ));
        assert!(
            lines.contains(
                &format!("\t\tno_conform_records\t\t\t{NO_CONFORM_RECORDS_NOTE}").as_str()
            )
        );
        assert!(!tsv.contains("no_archetype") && !tsv.contains("no_test_bindings"));
    }

    #[test]
    fn oracle_records_lift_confirmed_to_attested() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = parse_str(CARD_SPEC).expect("parses");
        let oracle = dir.path().join("oracle.jsonl");
        std::fs::write(
            &oracle,
            "{\"id\":\"renders-card\",\"setup\":{\"state\":\"s1\"},\"trace\":[{\"action\":\"t1\"}]}\n",
        )
        .expect("oracle file");
        let verdicts = load_verdicts(&spec, "renders-card", oracle.to_str().expect("utf8"))
            .expect("classifies");
        // t1's guard cites the prose-only c1, so the covering claim is
        // rule 4's advisory unknown — a verdict record either way: any
        // record for the slug grades attestation evidence.
        assert_eq!(verdicts, [("unknown".to_string(), 1)]);
        // No records for a different slug.
        let none =
            load_verdicts(&spec, "other-slug", oracle.to_str().expect("utf8")).expect("classifies");
        assert!(none.is_empty());
    }
}
