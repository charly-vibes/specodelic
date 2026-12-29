//! `specodelic` (alias `spk`) — the Specodelic CLI.
//!
//! Purpose: lint, compile, verify, graph, and refactor Specodelic spec
//! files (the four-layer markdown format in `openspec/specs/specodelic/spec.md`).
//! Responsibilities: wire clap verbs to the domain modules, emit every
//! result through genesis's `Output`/envelope so humans and agents get the
//! same story, and keep the command set aligned with the specced tools
//! (`compile.md`, `verify.md`, `graph.md`, `rename.md`, `merge.md`,
//! `orchestrate.md`, ...). Rationale: one file = one spec keeps the format
//! self-hosting; this binary is the machine half of that contract.

use clap::CommandFactory;
use clap::{Args, Parser, Subcommand};
use genesis::cli::generate_completions;
use genesis::envelope::{Envelope, EnvelopeKind};
use genesis::guide::{CliFormat, CliVerbosity, Output, OutputFormat, Verbosity};

use specodelic::spec::Spec;
use specodelic::{acset, audit, checklist, graph, guide, migrate, model_check, spec, verify};

mod commands;

use commands::corpus::{cmd_compile, cmd_graph, cmd_lint, cmd_merge, cmd_parse, cmd_rename};
use commands::manage::{
    cmd_archive_companion, cmd_doctor, cmd_explain, cmd_feedback, cmd_hooks, cmd_init, cmd_migrate,
    cmd_new, cmd_refactor, cmd_skill_install, exit_code_footer,
};
use commands::model_check::{
    CheckTarget, OrchestrateTarget, cmd_model_check, cmd_orchestrate, cmd_verify,
};

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(
    name = "specodelic",
    version = VERSION,
    about = "Specodelic — lint, compile, verify, and refactor the four-layer markdown spec format",
    // Explicit long_about (gh#6.3): the flattened genesis Cli* structs
    // leaked their doc comments into user `--help` before genesis 0.13.2
    // gave them explicit about/long_about — kept as belt-and-braces.
    long_about = "Specodelic — lint, compile, verify, and refactor the four-layer markdown spec format",
    after_help = exit_code_footer(),
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[command(flatten)]
    verbose: CliVerbosity,

    #[command(flatten)]
    format: CliFormat,
}

#[derive(clap::ValueEnum, Clone)]
enum HooksAction {
    /// Wire `spk lint openspec` into the repo's pre-commit chain
    Install,
    /// Remove the specodelic managed block from the hook chain
    Uninstall,
}

/// The model-check backend selection (openspec/specs/model_check/spec.md, Backends).
#[derive(clap::ValueEnum, Clone, PartialEq)]
pub(crate) enum ModelBackend {
    /// Embedded stateright BFS exploration (default — exhaustive runs
    /// report exploration_only, never no_counterexample)
    Stateright,
    /// The TLA+ TLC reference engine — JVM subprocess over the compiled
    /// module; requires --tlc-jar
    Tlc,
}

/// The graph output projection selection (`--format edges|dot|mermaid`,
/// add-graph-views D8).
#[derive(clap::ValueEnum, Clone)]
pub(crate) enum GraphFormat {
    /// Raw six-column TSV edge list (add-graph-views D2/D3)
    Edges,
    /// Graphviz DOT text projection — visual grammar: solid = state
    /// machine, dashed = guards, bold = `emits`, dotted = traceability,
    /// red dashed = dangling/violations (add-graph-views task 1.5, D8)
    Dot,
    /// Mermaid flowchart text projection — same visual grammar via arrow
    /// types and `linkStyle` (add-graph-views task 1.5, D8)
    Mermaid,
}

/// The graph view selection (`--view wiring`/`--view states`,
/// add-graph-views task 1.6, specodelic-5qj; states promotion per the
/// folded per-file machine contract, specodelic-3xc multiplicity). A
/// view selector over the shipped text projections; `--view` carries it
/// as its value string (hand-parsed in [`cmd_graph_projection`], because
/// `--view scenario <slug>` names the card's slug as the option's second
/// value and clap cannot follow a variadic positional with another
/// positional safely).
#[derive(Clone, PartialEq)]
enum GraphView {
    /// File-level producer→consumer projection of `constraints.satisfies`
    /// edges (specodelic-5qj)
    Wiring,
    /// Folded per-file state machines: each transition's from/to/guard
    /// edges collapse onto ONE labeled solid edge (`id (guards)`), one
    /// subgraph per owning file, `(fan-in N)` node suffixes counted over
    /// DISTINCT source transitions (specodelic-3xc — a self-loop counts
    /// once), violations as red-dashed annotated elements, and a labeled
    /// `no_states` note instead of a silent empty diagram
    States,
    /// Cross-machine precedence: each cross-file guard edge lifts to a
    /// happens-between arrow from the target state's machine to the
    /// guarded transition's machine (phrase-template labels, direction
    /// flipped and auditable via the label); Constraint-target guards
    /// render as precondition frames (an invariant has no position in
    /// time); dangling guards render as red-dashed notes
    /// (specodelic-szen class); a guard-free corpus renders the labeled
    /// `no_precedence` note
    Precedence,
    /// The scenario card (`--view scenario <slug>`, add-scenario-card):
    /// ONE parse-level projection joining four mechanisms around one
    /// binding row — the owning file's machine with the binding's
    /// citations highlighted (dangling citations red-dashed, no edges,
    /// no phantom nodes), the confidence tier (unconfirmed hatched <
    /// confirmed < attested over oracle records), the contract TOML's
    /// archetype and test bindings (hh64 join), and the conform verdict
    /// layer; each absent layer renders its labeled `no_*` element, an
    /// unbound slug renders `no_projection` at exit 0
    Scenario,
}

#[derive(Subcommand)]
enum Commands {
    /// Lint spec files against the Specodelic invariants
    Lint {
        /// Files or directories to lint (defaults to ./specs)
        paths: Vec<String>,
        /// Baseline spec tree whose ids are the PROMISED rows (growth
        /// check, specodelic-hcud): a row promised in the baseline
        /// cannot change its definition text under the same ID, and a
        /// promised row may only be removed while zero structured
        /// references to its ID remain — rewording must mint a new ID,
        /// new rows are growth. Mechanical text comparison of the
        /// structured definitions, never a meaning judgement. Violations
        /// are findings (exit 1); growth-only edits pass. Pass the
        /// ancestor/previous tree you promise against, e.g.
        /// `specodelic lint specs --base ../base/specs`.
        #[arg(long, value_name = "DIR")]
        base: Option<String>,
        /// Oracle records (JSONL) to reconcile against the corpus's
        /// scenario bindings — the SAME shape `spk conform --oracle`
        /// eats (one {id, setup?, trace} object per line, parsed through
        /// conform's parse_corpus). Runs the advisory
        /// `linter-scenario_reconciliation` checker: exact-match join of
        /// record id ↔ declared scenario slug, then exercised
        /// transitions ⊆ the binding's `on` set; findings ride the
        /// warnings channel (exit 0), never `issues`. Absent → the
        /// checker is skipped entirely: no records ⇒ no findings, never
        /// fabricated (ticket specodelic-vkxv).
        #[arg(long, value_name = "JSONL")]
        conform_records: Option<String>,
    },
    /// Derive the typed reference graph from all spec files
    Graph {
        /// Files or directories (defaults to ./specs)
        paths: Vec<String>,
        /// Output projection instead of the JSON envelope: `edges` writes
        /// a sorted six-column TSV to stdout — columns: source_id,
        /// source_kind, field, target_id, target_kind, annotation.
        /// Endpoints are canonical node ids (intent ids, qualified row
        /// ids); display labels are normalized away (add-graph-views D2).
        /// Every recorded edge is one row (multiplicity preserved); every
        /// typing violation is one annotation row (empty source id/kind,
        /// `violation:<edge_kind>` in the field column, the full reason
        /// text — tab-escaped — in the annotation column, per D3's open
        /// question decided for full reasons). `dot`/`mermaid` write
        /// plain-text graph projections (byte-stable re-runs; visual
        /// grammar: solid = state machine, dashed = guards, bold =
        /// `emits`, dotted = traceability, red dashed =
        /// dangling/violations — violations and dangling references are
        /// annotated elements, never silently cleaned, D3). Rendering
        /// stays external (D8): pipe into `dot -Tsvg`, `graph-easy`, or
        /// paste the mermaid into an `mmdc`/viz-js target — no `--render`.
        /// `--view wiring` selects the wiring view over the chosen format
        /// (add-graph-views task 1.6, specodelic-5qj): the corpus's
        /// `constraints.satisfies` edges project to FILE level — each
        /// endpoint collapses to its owning intent/file, the drawn arrow
        /// follows the satisfies edge direction (consumer file → the
        /// producer's published contract, per the decision record's sample
        /// outputs), self-loops (a file satisfying its own contract) are
        /// dropped, and the remaining cross-file instances aggregate per
        /// distinct pair (the count rides as the edge label in
        /// dot/mermaid, the annotation column in the TSV). A corpus with
        /// files but zero remaining satisfies edges — including one whose
        /// satisfies edges are all self-loops — emits a labeled `no_wiring`
        /// element, never a silently clean diagram. Requires `--format`;
        /// composes with `edges`, `dot`, and `mermaid`. Overrides
        /// `--json`/
        /// `--human`: the raw text goes straight to stdout — the one
        /// documented exception to Output::emit, scoped to this flag so
        /// awk/jq pipelines consume it without an envelope parser. Zero
        /// spec files on a real path exit 0 with empty output; a
        /// nonexistent or unreadable path is an invocation error (exit 2,
        /// labeled envelope on stderr — a typo'd path is not a clean empty
        /// corpus, specodelic-0zk F3); typing violations are findings
        /// (exit 1 — matching the JSON envelope's exit, violations still
        /// riding along as annotation rows per D3, specodelic-0zk F8).
        #[arg(long)]
        format: Option<GraphFormat>,
        /// View selection over the text projections (see the format
        /// flag's help for the wiring semantics). Requires `--format` —
        /// there is no JSON wiring envelope in v1 to fall back to.
        /// `--view scenario <slug>` names the scenario card's slug as the
        /// option's second value (equivalently `--view scenario=<slug>`):
        /// the binding-row id is the card's join key (add-scenario-card).
        #[arg(
            long,
            requires = "format",
            value_name = "VIEW [SLUG]",
            num_args(1..=2)
        )]
        view: Option<Vec<String>>,
        /// Contracts dir for the scenario card's archetype and
        /// test-binding layers (the hh64 join: every *.toml beneath it,
        /// the dir-root config.toml excluded, contract `id` == slug).
        /// Scenario-view-only; defaults to .espectacular.
        #[arg(long)]
        contracts: Option<String>,
        /// Oracle JSONL grading the scenario card's attestation tier:
        /// conform verdict records for the slug, classified parse-level
        /// against the binding's own file (no lint gate). Scenario-view-only.
        #[arg(long)]
        oracle: Option<String>,
    },
    /// Translate a linted spec file into TOML / proptest / TLA+ artifacts
    Compile {
        /// Spec files to compile
        paths: Vec<String>,
        /// Directory for the written artifacts (default `specodelic/`,
        /// committed — byte-stable output makes reruns diff-visible)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
    },
    /// Run the model checker (stateright default, TLC opt-in) against compiled output
    ModelCheck {
        /// Spec files whose compiled module to check
        paths: Vec<String>,
        /// Directory holding the compiled artifacts (must match compile's
        /// out-dir — model_check never re-compiles)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
        /// Stated depth bound (exhaustive_within_bound — part of the report)
        #[arg(long, default_value_t = 100)]
        max_depth: u32,
        /// Optional state-count budget
        #[arg(long)]
        max_states: Option<u64>,
        /// Optional wall-clock budget in seconds
        #[arg(long)]
        timeout_secs: Option<u64>,
        /// Model-check backend (openspec/specs/model_check/spec.md: stateright embedded
        /// default; tlc = the JVM reference engine over the compiled .tla)
        #[arg(long, value_enum, default_value_t = ModelBackend::Stateright)]
        backend: ModelBackend,
        /// Path to tla2tools.jar (required for --backend tlc; the JVM
        /// binary comes from PATH or SPK_TLC_JAVA)
        #[arg(long)]
        tlc_jar: Option<String>,
    },
    /// Run compiled proptest blocks and gate on the model_check outcome
    Verify {
        /// Spec files to verify
        paths: Vec<String>,
        /// Directory holding the compiled artifacts (must match compile's
        /// out-dir — verify never re-compiles)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
        /// Wall-clock bound in seconds on the verify runner's cargo test
        /// run — a hanging predicate is killed and reported as a labeled
        /// timeout, never a silent hang. 0 runs unbounded.
        #[arg(long, default_value_t = verify::DEFAULT_VERIFY_TIMEOUT_SECS)]
        timeout_secs: u64,
    },
    /// Evaluate an external oracle's recorded traces against a spec —
    /// READ-ONLY evaluation: conform classifies, it never generates,
    /// never writes artifacts, and never advances the lifecycle
    /// (openspec/changes/add-conform phase 4)
    Conform {
        /// The spec file to conform (exactly one)
        spec_path: String,
        /// JSONL scenario corpus from the external oracle — one
        /// {id, setup?, trace} object per line
        #[arg(long)]
        oracle: String,
        /// Declare closed-world mode: a trace nothing covers is
        /// forbidden, not underspecified — the declaration is recorded
        /// in every verdict record and the report header. Without it,
        /// absence of coverage is underspecified and never forbidden.
        #[arg(long)]
        closed_world: bool,
        /// Structural-only mode (gh-17 friction 2): prose-guarded traces
        /// whose step sequence conforms to the declared transition
        /// relation report `agree` instead of `unknown` — with a reason
        /// that still names the uninterpretable guard, never claiming
        /// the prose invariant was checked. Default mode is unchanged:
        /// prose guards stay `unknown`.
        #[arg(long)]
        structural_only: bool,
        /// Directory holding the compiled artifacts (must match compile's
        /// out-dir — conform never re-compiles)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
    },
    /// Re-validate a recorded oracle corpus against the current model —
    /// the graded-evidence audit (add-evidence-audit, slice 1): every
    /// record carries the audit class AND the underlying conform verdict.
    /// READ-ONLY like conform: classifies, never compiles, never writes
    /// artifacts, never advances the lifecycle. `--before` diffs a prior
    /// report (same class ⇒ current, worsened ⇒ stale, absent ⇒ new); a
    /// scope digest mismatch between the reports is a labeled refusal —
    /// never silently diffed across corpus versions.
    Audit {
        /// The spec file to audit (exactly one)
        spec_path: String,
        /// JSONL oracle corpus of recorded examples — one {id, setup?,
        /// trace} object per line (the same corpus shape conform consumes)
        #[arg(long)]
        oracle: String,
        /// A prior audit report (the JSON envelope a previous
        /// `spk audit --json` run wrote): rows diff per record — same
        /// class ⇒ current, worsened ⇒ stale, absent ⇒ new; a
        /// scope_sha256 mismatch is a labeled refusal, never a silent diff.
        #[arg(long)]
        before: Option<String>,
        /// Record the report as a declared expectation baseline: when it
        /// is later used with --before, stale rows fail the run (exit 1).
        #[arg(long)]
        declare_expectation: bool,
        /// Declare closed-world mode (passed through to conform's walk)
        #[arg(long)]
        closed_world: bool,
        /// Directory holding the compiled artifacts (must match compile's
        /// out-dir — audit never re-compiles)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
    },
    /// Judge one spec file with the single judge verb: conform's gate and
    /// trace walk, verify's both-gates evaluation, and audit's
    /// classification, diff and ladder rung — one row vocabulary, one
    /// report, one exit contract. Exit 0/1 mean a judgement was emitted;
    /// 2 means none was. READ-ONLY over evidence: it never compiles and
    /// never writes an artifact.
    Check {
        /// The spec file to judge (exactly one)
        spec_path: String,
        /// Optional JSONL oracle corpus of recorded examples — when
        /// omitted, only the spec's own compiled evidence is judged
        #[arg(long)]
        oracle: Option<String>,
        /// A prior audit or check report (the JSON envelope a previous
        /// run wrote): rows diff per key — same class ⇒ current,
        /// worsened ⇒ stale, absent ⇒ new
        #[arg(long)]
        before: Option<String>,
        /// Declare closed-world mode (passed through to conform's walk)
        #[arg(long)]
        closed_world: bool,
        /// Structural-only mode (passed through to conform's walk)
        #[arg(long)]
        structural_only: bool,
        /// Record the report as a declared expectation baseline: stale
        /// rows fail a later run that uses it with --before
        #[arg(long)]
        declare_expectation: bool,
        /// Directory holding the compiled artifacts (must match
        /// compile's out-dir — check never re-compiles)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
        /// Wall-clock bound in seconds on the properties runner; 0 runs
        /// unbounded. A killed run is a labeled termination, not a verdict
        #[arg(long, default_value_t = verify::DEFAULT_VERIFY_TIMEOUT_SECS)]
        timeout_secs: u64,
    },
    /// Rename a spec row id, updating the definition and every [[link]]
    /// atomically (all-or-nothing, verified against the linters)
    Rename {
        /// Current id (e.g. compile.compile_is_total)
        old_id: String,
        /// New id
        new_id: String,
        /// Files or directories to operate on (defaults to ./specs)
        paths: Vec<String>,
    },
    /// Advise on tidy-first splits for high unrelated fan-in nodes
    Refactor {
        /// Files or directories (defaults to ./specs)
        paths: Vec<String>,
        /// Fan-in count that counts as "high" (threshold_is_per_repo_setting:
        /// configured per invocation, never a number fixed in openspec/specs/refactor/spec.md)
        #[arg(long)]
        high_fan_in: Option<usize>,
        /// Comma-separated row ids a proposed changeset would touch, enabling
        /// the narrow_diff_heuristic (strict-subset, no-coherent-dependency flag)
        #[arg(long)]
        changeset: Option<String>,
    },
    /// Detect id collisions and dangling renames before a branch merge
    Merge {
        /// Incoming (branch) spec tree directory
        #[arg(long)]
        branch: Option<String>,
        /// Common-ancestor spec tree directory (omit for a conservative
        /// check where every id shared by both tips counts as new)
        #[arg(long)]
        base: Option<String>,
        /// Current spec tree (defaults to ./specs)
        paths: Vec<String>,
    },
    /// Run the full pipeline: parse → lint (Checker Ownership order) → compile
    /// → model_check → verify, gating each stage exactly as
    /// openspec/specs/orchestrate/spec.md specifies (rename is never part of a run)
    Orchestrate {
        /// Files or directories (defaults to ./specs)
        paths: Vec<String>,
        /// Directory for the compiled artifacts (default `specodelic/`,
        /// committed — byte-stable output makes reruns diff-visible)
        #[arg(long, default_value = "specodelic")]
        out_dir: String,
        /// Stated depth bound for the model_check stage
        #[arg(long, default_value_t = 100)]
        max_depth: u32,
        /// Optional state-count budget for the model_check stage
        #[arg(long)]
        max_states: Option<u64>,
        /// Optional wall-clock budget (seconds) for the model_check stage
        #[arg(long)]
        timeout_secs: Option<u64>,
        /// Model-check backend (openspec/specs/model_check/spec.md: stateright embedded
        /// default; tlc = the JVM reference engine over the compiled .tla)
        #[arg(long, value_enum, default_value_t = ModelBackend::Stateright)]
        backend: ModelBackend,
        /// Path to tla2tools.jar (required for --backend tlc)
        #[arg(long)]
        tlc_jar: Option<String>,
    },
    /// Wrap an existing plain openspec delta: the delta stays byte-plain
    /// and the specodelic layer is scaffolded into a sibling `layer.md`
    /// sidecar (Revision 19); an already-migrated pair is refused. With
    /// --rekey, instead rewrite an `id: spec` dual-format file to its
    /// Revision 18 real id (naming law; idempotent no-op when already real).
    /// With --to-revision, instead upgrade a corpus across the known
    /// format revisions (a dry run unless --write is given).
    Migrate(MigrateArgs),
    /// Scaffold a new spec file from the four-layer template
    New {
        /// Intent id for the new spec (e.g. order.cancel)
        id: String,
        /// Target file (defaults to <id with . → ->.md)
        #[arg(short, long)]
        file: Option<String>,
    },
    /// Export the parsed Spec IR for one file as a json envelope
    /// (syntax-only — succeeds independently of lint status; no lint
    /// status is embedded; exactly one file per invocation)
    Parse {
        /// Spec file to parse (exactly one)
        file: String,
    },
    /// Check a change proposal's `## Intent` provenance table
    /// (add-requirement-provenance): parse-or-refuse the table and emit
    /// `provenance.table_shape` findings. Exits 0 with zero findings when
    /// the table is well-formed or no `## Intent` section exists, 1 when
    /// any `provenance.*` finding exists, and 2 when the change directory
    /// or its proposal.md is missing or the table cannot be parsed
    /// (labeled error, remediation hint, zero partial findings)
    Provenance {
        /// Change directory containing proposal.md
        change_dir: String,
    },
    /// Explain the Specodelic format — embedded guide, works offline
    Explain {
        /// Topic to explain; omit to list the topics
        topic: Option<String>,
    },
    /// Print the guide's closed value sets as a JSON envelope (kinds, row
    /// shapes, format revision); `--schema` selects the versioned acset
    /// Schema export instead (add-graph-views D4 — the schema view's
    /// transport interface)
    Guide {
        /// Export the versioned acset Schema payload instead of the value
        /// sets (consumed by scripts/graph_views.py's schema view)
        #[arg(long)]
        schema: bool,
    },
    /// Diagnose the Specodelic workspace setup
    Doctor {
        /// Auto-repair what the doctor can repair (the SPECODELIC block
        /// in AGENTS.md); repaired checks are verified after the fix
        #[arg(short, long)]
        fix: bool,
    },
    /// Write/refresh the SPECODELIC managed block in AGENTS.md (agent
    /// facing: lint rules + format revision + core commands)
    Init {
        /// Overwrite even if a newer block version was hand-edited
        #[arg(short, long)]
        force: bool,
    },
    /// File an issue against the upstream repo via gh
    Feedback {
        /// Kind of feedback: bug, feature, question, or chore
        kind: String,
        /// Print the issue body and gh command without submitting
        #[arg(long)]
        dry_run: bool,
        /// Read the last error from scratch to auto-populate the body
        #[arg(long)]
        from_last_error: bool,
        /// Override the issue title (wins over derived titles)
        #[arg(long)]
        title: Option<String>,
    },
    /// Print the version-matched agent guide to stdout (the agents-doc
    /// contract: static markdown, exit 0, no file I/O — ddl captures it
    /// per spk version for `ddl agents sync`)
    AgentsDoc,
    /// Archive an openspec change while preserving its dual-format
    /// layer (openspec archive --skip-specs + verbatim deploy of the
    /// archived deltas; specodelic-fzo / GH#7)
    ArchiveCompanion {
        /// The openspec change id to archive
        change_id: String,
        /// Resolve and verify the restore plan without invoking openspec
        /// or writing anything
        #[arg(long)]
        dry_run: bool,
    },
    /// Wire or unwire the specodelic dual-format gate in the repo's
    /// hook chain (lefthook managed block — never claims core.hooksPath)
    Hooks {
        /// Whether to wire (install) or unwire (uninstall) the gate
        #[arg(value_enum)]
        action: HooksAction,
    },
    /// Install the first-party managed skill pack (specodelic-design)
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },
    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

/// The `migrate` verb's arguments: the plain-delta wrap, the `--rekey`
/// rewrite, and the corpus revision upgrade (`--to-revision`) — three
/// modes over one positional path list.
#[derive(Args)]
struct MigrateArgs {
    /// Delta file to wrap in place (must contain ## ADDED and/or ##
    /// MODIFIED Requirements); with --to-revision, the corpus paths to
    /// upgrade across the known format revisions
    #[arg(required = true)]
    paths: Vec<String>,
    /// Print the resulting content without writing the file
    #[arg(long)]
    dry_run: bool,
    /// Rekey an `id: spec` dual-format file to its real parent-dir-derived id
    #[arg(long)]
    rekey: bool,
    /// Upgrade the given paths to the named format revision
    #[arg(long, value_name = "N")]
    to_revision: Option<u32>,
    /// The revision the corpus is authored at (default: detected from the files)
    #[arg(long, value_name = "R")]
    from_revision: Option<u32>,
    /// Apply the revision upgrade (without it the upgrade is a dry run)
    #[arg(long, visible_alias = "force")]
    write: bool,
}

#[derive(Subcommand)]
enum SkillAction {
    /// Write the managed skill pack under the target directory
    /// (default `~/.claude/skills`, creating parents). Refuses to
    /// overwrite files without the managed marker (exit 2); the
    /// envelope lists the written paths and `pack_content_hash`.
    Install {
        /// Target directory (default `~/.claude/skills`); the pack is
        /// written under `<dir>/specodelic-design/`
        #[arg(long)]
        dir: Option<String>,
    },
}

fn main() {
    // Handle `--version --json` before normal parsing (genesis convention).
    // Hand-rolled (design Decision 4): the payload carries `format_revision`,
    // domain data genesis's fixed helper cannot express.
    if print_version_json() {
        return;
    }
    let cli = Cli::parse();
    let verbosity = cli.verbose.verbosity();
    let format = cli.format.format();

    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();

    let exit_code = run(&cli, format, verbosity, &mut stdout, &mut stderr);
    // A report that could not be written is not a clean run: a consumer
    // parsing a truncated envelope must see a non-zero exit
    // (specodelic-nnbf). Broken pipes stay graceful (piping into `head`).
    let exit_code = if REPORT_WRITE_FAILED.swap(false, std::sync::atomic::Ordering::SeqCst) {
        exit_code.max(1)
    } else {
        exit_code
    };
    std::process::exit(exit_code);
}

/// `--version --json` handled pre-parse (genesis convention) with a
/// domain-extended payload: `{name, version, format_revision}` — genesis's
/// `maybe_print_version_json` prints a fixed `{name, version}` payload with
/// no extension point, so the envelope is hand-rolled here (design
/// Decision 4). Plain `--version` falls through to clap.
fn print_version_json() -> bool {
    let args: Vec<String> = std::env::args().collect();
    let has_version = args.iter().any(|a| a == "--version" || a == "-V");
    let has_json = args.iter().any(|a| a == "--json" || a == "-j");
    if !(has_version && has_json) {
        return false;
    }
    let envelope = Envelope::success(
        VERSION,
        VERSION,
        EnvelopeKind::Version,
        serde_json::json!({
            "name": "specodelic",
            "version": VERSION,
            "format_revision": guide::FORMAT_REVISION,
        }),
        vec![],
        vec![],
    );
    println!("{}", serde_json::to_string(&envelope).unwrap());
    true
}

/// `graph --format <projection>` (add-graph-views D2/D3/D8): the raw
/// projection text straight to stdout — the one documented exception to
/// Output::emit, scoped to this flag. The transform's scope gate
/// (intentless corpora) is the Python layer's beat; the tool-level
/// projection stays well-formed per openspec/specs/graph/spec.md's parsed-not-linted
/// note: zero spec files on a real path exit 0 with empty output.
///
/// Exit-code semantics follow the corpus-wide 0/1/2 mapping
/// (openspec/specs/errors/spec.md `exit_code_mapping`, specodelic-0zk F3+F8): a
/// nonexistent/unreadable path is an invocation error (exit 2 — a typo'd
/// path must not read as an empty corpus), and typing violations are
/// findings (exit 1) while still riding along as annotation rows (D3).
/// The view name → view mapping for the hand-parsed `--view` values (the
/// scenario arm is handled by the caller — it carries the slug).
fn view_name(name: &str) -> Option<GraphView> {
    match name {
        "wiring" => Some(GraphView::Wiring),
        "states" => Some(GraphView::States),
        "precedence" => Some(GraphView::Precedence),
        _ => None,
    }
}

/// The scenario view's argument refusals — the raw-text channel's labeled
/// envelope on stderr (mirrors the F3 refusal below), exit 2, before
/// anything parses or renders.
fn scenario_arg_refusal(message: &str, hint: &'static str, stderr: &mut impl std::io::Write) {
    let out: Output<()> = Output::failure(message.to_string()).with_next_step(hint);
    let _ = out.emit(
        VERSION,
        OutputFormat::Json,
        Verbosity::Quiet,
        &mut Vec::new(),
        stderr,
    );
}

fn cmd_graph_projection(
    paths: &[String],
    format: &GraphFormat,
    view_values: Option<&[String]>,
    contracts: Option<&str>,
    oracle: Option<&str>,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    // --view carries the view name and — for the scenario card only — its
    // slug: `--view scenario <slug>` (or `scenario=<slug>`). Hand-parsed
    // here: the slug rides the OPTION (a trailing positional after the
    // variadic paths would mis-assign — clap's low-index-multiples rule),
    // and every other breach is a labeled invocation error before
    // anything parses or renders.
    let (view, slug): (Option<GraphView>, Option<String>) = match view_values {
        None => (None, None),
        Some([name]) => {
            if let Some(("scenario", slug)) = name.split_once('=') {
                (Some(GraphView::Scenario), Some(slug.to_string()))
            } else if name == "scenario" {
                scenario_arg_refusal(
                    "the scenario view names a binding-row slug — the card's join key; usage: spk graph <paths> --view scenario <slug> --format <fmt>",
                    "spk graph <paths> --view scenario <slug> --format <fmt>",
                    stderr,
                );
                return 2;
            } else {
                match view_name(name) {
                    Some(v) => (Some(v), None),
                    None => {
                        scenario_arg_refusal(
                            &format!(
                                "unknown view {name:?} — --view takes wiring, states, precedence, or scenario=<slug>"
                            ),
                            "spk graph <paths> --view <view> --format <fmt>",
                            stderr,
                        );
                        return 2;
                    }
                }
            }
        }
        Some([name, slug]) if name == "scenario" => (Some(GraphView::Scenario), Some(slug.clone())),
        Some([name, _]) => {
            scenario_arg_refusal(
                &format!("only --view scenario names a slug — {name:?} takes no second value"),
                "pass the corpus paths first: spk graph <paths> --view <view>",
                stderr,
            );
            return 2;
        }
        Some(_) => unreachable!("clap caps --view at two values"),
    };
    // The scenario card's inputs are invocation errors outside the
    // scenario view — labeled, before anything parses or renders.
    if !matches!(view, Some(GraphView::Scenario)) && (contracts.is_some() || oracle.is_some()) {
        scenario_arg_refusal(
            "the --contracts/--oracle arguments belong to the scenario view (--view scenario)",
            "pass --view scenario <slug> to project a scenario card",
            stderr,
        );
        return 2;
    }
    let (specs, _checklists, _notes, _parse_errors) = parse_batch(paths, Verbosity::Quiet);
    if specs.is_empty() {
        // F3 (specodelic-0zk): a named root that never resolves is an
        // invocation error, not a clean empty corpus. `collect_specs`
        // pushes a nonexistent root through as a file, so parse_batch
        // never distinguishes it from a real empty path — check the roots
        // directly. At least one readable root keeps the parsed-not-linted
        // exit 0 (the zero_file fixture's contract).
        let roots = named_roots(paths);
        if roots.iter().all(|r| std::fs::metadata(r).is_err()) {
            // Projection stdout is the raw text channel — the labeled
            // refusal envelope routes to stderr (mirrors cmd_graph's
            // JSON-mode refusal, which exits 2 for the same input).
            let refusal: Output<()> = Output::failure(
                "no spec files found and no path resolves — the named path(s) do not exist or are unreadable",
            )
            .with_next_step("pass files or directories containing *.md specs with YAML frontmatter");
            let _ = refusal.emit(
                VERSION,
                OutputFormat::Json,
                Verbosity::Quiet,
                &mut Vec::new(),
                stderr,
            );
            return 2;
        }
        return 0;
    }
    // The scenario card dispatches into the commands layer (its slug and
    // inputs are validated there; the bare-scenario refusal above
    // guarantees a slug).
    if let Some(GraphView::Scenario) = view {
        let slug = slug.expect("scenario view carries a slug past the refusal");
        return commands::corpus::cmd_graph_scenario_projection(
            &specs, format, &slug, contracts, oracle, stdout, stderr,
        );
    }
    // F8 (specodelic-0zk): violations flip the exit code like the JSON
    // envelope mode does, without changing the projection text — the
    // annotation rows still ride along (D3: a view is never cleaner than
    // the artifact).
    let violations = graph::build(&specs).violations;
    let text = match (format, view) {
        (GraphFormat::Edges, None) => graph::edges_tsv(&specs),
        (GraphFormat::Dot, None) => graph::dot_projection(&specs),
        (GraphFormat::Mermaid, None) => graph::mermaid_projection(&specs),
        (GraphFormat::Edges, Some(GraphView::Wiring)) => graph::wiring_tsv(&specs),
        (GraphFormat::Dot, Some(GraphView::Wiring)) => graph::wiring_dot(&specs),
        (GraphFormat::Mermaid, Some(GraphView::Wiring)) => graph::wiring_mermaid(&specs),
        (GraphFormat::Edges, Some(GraphView::States)) => graph::states_tsv(&specs),
        (GraphFormat::Dot, Some(GraphView::States)) => graph::states_dot(&specs),
        (GraphFormat::Mermaid, Some(GraphView::States)) => graph::states_mermaid(&specs),
        (GraphFormat::Edges, Some(GraphView::Precedence)) => graph::precedence_tsv(&specs),
        (GraphFormat::Dot, Some(GraphView::Precedence)) => graph::precedence_dot(&specs),
        (GraphFormat::Mermaid, Some(GraphView::Precedence)) => graph::precedence_mermaid(&specs),
        // The scenario view dispatched into the commands layer above —
        // these arms exist only for exhaustiveness.
        (_, Some(GraphView::Scenario)) => {
            unreachable!("the scenario view dispatched above")
        }
    };
    let _ = write!(stdout, "{text}");
    if violations.is_empty() { 0 } else { 1 }
}

/// `spk guide [--schema]` (add-graph-views 2.2, D4): the guide's closed
/// value sets (kinds, row shapes, format_revision) as a JSON envelope —
/// or, with `--schema`, the versioned acset Schema export that is the
/// Python schema view's sole structural input. Both emit through
/// genesis Output::emit; the reference-typing table stays out of both
/// payloads (guide typing constants are not a derivation source).
fn cmd_guide(
    schema: bool,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    let (payload, next_step, human): (serde_json::Value, &str, String) = if schema {
        let export = guide::schema_export(&acset::schema::canonical());
        let morphs = export["morphisms"].as_array().map(Vec::len).unwrap_or(0);
        let objects = export["objects"].as_array().map(Vec::len).unwrap_or(0);
        let text = format!(
            "schema export: {objects} objects, {morphs} morphisms — {} (derived from the lint-gated acset Schema; render with: scripts/graph_views.py schema <export.json>)",
            guide::FORMAT_REVISION
        );
        (
            export,
            "render the schema view: python3 scripts/graph_views.py schema <export.json>",
            text,
        )
    } else {
        (
            guide::value_set_payload(),
            "versioned schema export: specodelic guide --schema --json",
            format!(
                "guide value sets — format revision: {} (use --schema for the acset Schema export)",
                guide::FORMAT_REVISION
            ),
        )
    };
    let out = Output::success(payload).with_next_step(next_step);
    emit_report(out, Some(human), format, verbosity, stdout, stderr);
    0
}

/// The `migrate` verb's dispatch. The corpus revision upgrade is wired
/// here; the wrap and `--rekey` paths keep their existing command arm
/// (src/commands/manage.rs) and their existing behavior — exactly one
/// file each.
fn cmd_migrate_verb(
    args: &MigrateArgs,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    if let Some(target) = args.to_revision {
        if args.rekey {
            let out: Output<serde_json::Value> = Output::failure(
                "--rekey and --to-revision are different modes — pick one",
            )
            .with_next_step(
                "run: spk migrate --rekey <file> (the Revision 18 re-key) or spk migrate --to-revision <N> <paths...> (the corpus upgrade)",
            );
            emit_report(out, None, format, verbosity, stdout, stderr);
            return 2;
        }
        return cmd_migrate_upgrade(
            &UpgradeRequest {
                paths: &args.paths,
                from_revision: args.from_revision,
                target,
                write: args.write,
                dry_run: args.dry_run,
            },
            format,
            verbosity,
            stdout,
            stderr,
        );
    }
    if args.paths.len() != 1 {
        let out: Output<serde_json::Value> = Output::failure(format!(
            "the migrate wrap path takes exactly one file — {} paths given",
            args.paths.len()
        ))
        .with_next_step(
            "run: spk migrate <file> (one delta file); the corpus upgrade takes --to-revision <N> <paths...>",
        );
        emit_report(out, None, format, verbosity, stdout, stderr);
        return 2;
    }
    cmd_migrate(
        &args.paths[0],
        args.dry_run,
        args.rekey,
        format,
        verbosity,
        stdout,
        stderr,
    )
}

/// The corpus revision upgrade (`spk migrate --to-revision <N>`): plan
/// the upgrade across the known format revisions, then write only the
/// files a registered step changed. A dry run unless `--write` is
/// given; a refusal (an unknown revision, a target below the corpus's
/// current revision, a file that cannot be upgraded) writes nothing.
/// The upgrade request the migrate verb hands to its upgrade arm.
struct UpgradeRequest<'a> {
    /// The supplied paths (files or corpus directories).
    paths: &'a [String],
    /// The declared source revision, when the adopter named one.
    from_revision: Option<u32>,
    /// The requested target revision.
    target: u32,
    /// Apply the plan (`--write`).
    write: bool,
    /// The explicit preview flag (`--dry-run`).
    dry_run: bool,
}

/// The corpus revision upgrade (`spk migrate --to-revision <N>`): plan
/// the upgrade across the known format revisions, then write only the
/// files a registered step changed. A dry run unless `--write` is
/// given; a refusal (an unknown revision, a target below the corpus's
/// current revision, a file that cannot be upgraded) writes nothing.
fn cmd_migrate_upgrade(
    request: &UpgradeRequest<'_>,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    let UpgradeRequest {
        paths,
        from_revision,
        target,
        write,
        dry_run,
    } = *request;
    if write && dry_run {
        let out: Output<serde_json::Value> = Output::failure(
            "--write and --dry-run conflict — the revision upgrade is a dry run unless --write is given"
                .to_string(),
        )
        .with_next_step(
            "run: spk migrate --to-revision <N> <paths...> (preview) or add --write (apply)",
        );
        emit_report(out, None, format, verbosity, stdout, stderr);
        return 2;
    }
    let files = collect_specs(paths);
    if files.is_empty() {
        let out: Output<serde_json::Value> = Output::failure(format!(
            "no markdown files found under {}",
            paths.join(", ")
        ))
        .with_next_step("pass the corpus paths to upgrade (a directory or a spec file)");
        emit_report(out, None, format, verbosity, stdout, stderr);
        return 2;
    }
    let mut inputs: Vec<(std::path::PathBuf, String)> = Vec::new();
    for file in &files {
        match std::fs::read_to_string(file) {
            Ok(text) => inputs.push((file.clone(), text)),
            Err(e) => {
                let out: Output<serde_json::Value> =
                    Output::failure(format!("{}: unreadable ({e})", file.display()))
                        .with_next_step("pass a readable UTF-8 markdown file");
                emit_report(out, None, format, verbosity, stdout, stderr);
                return 2;
            }
        }
    }
    let plan = match migrate::plan_upgrade(&inputs, from_revision, target) {
        Ok(plan) => plan,
        Err(e) => {
            let hint = match e {
                migrate::UpgradeError::UnknownTargetRevision(_)
                | migrate::UpgradeError::UnknownSourceRevision(_) => {
                    "run: spk --version --json — it reports the embedded format revision"
                }
                migrate::UpgradeError::TargetBelowCurrent { .. } => {
                    "an upgrade never moves a corpus backwards — target the corpus's current revision or higher"
                }
                migrate::UpgradeError::NoDerivableId(_) => {
                    "move the file under its capability directory (openspec/specs/<cap>/spec.md) — the id derives from the parent dir"
                }
                migrate::UpgradeError::UnreadableFrontmatter(_) => {
                    "close the frontmatter fence (---) so the id line can be read"
                }
            };
            let out: Output<serde_json::Value> =
                Output::failure(e.to_string()).with_next_step(hint);
            emit_report(out, None, format, verbosity, stdout, stderr);
            return 2;
        }
    };
    // Write only the files a registered step changed — every other file
    // keeps its bytes (line endings and final terminator included).
    let mut written = 0usize;
    if write {
        for file in plan.files.iter().filter(|f| f.changed) {
            if let Err(e) = std::fs::write(&file.path, &file.content) {
                let out: Output<serde_json::Value> =
                    Output::failure(format!("{}: write failed ({e})", file.path.display()))
                        .with_next_step("check file permissions");
                emit_report(out, None, format, verbosity, stdout, stderr);
                return 2;
            }
            written += 1;
        }
    }
    let changed: Vec<serde_json::Value> = plan
        .files
        .iter()
        .filter(|f| f.changed)
        .map(|f| {
            let mut entry = serde_json::json!({
                "path": f.path.display().to_string(),
                "revisions": f.applied,
            });
            if !write {
                entry["content"] = serde_json::json!(f.content);
            }
            entry
        })
        .collect();
    let skipped: Vec<serde_json::Value> = plan
        .skipped
        .iter()
        .map(|s| serde_json::json!({"path": s.path.display().to_string(), "reason": s.reason}))
        .collect();
    let out: Output<serde_json::Value> = Output::success(serde_json::json!({
        "mode": "upgrade",
        "source_revision": plan.source_revision,
        "target_revision": plan.target_revision,
        "dry_run": !write,
        "files_scanned": inputs.len(),
        "files_changed": changed.len(),
        "files_written": written,
        "changed": changed,
        "skipped": skipped,
    }))
    .with_next_step("run: spk lint <corpus> — the upgraded corpus must lint clean");
    emit_report(out, None, format, verbosity, stdout, stderr);
    0
}

/// Group the `check` invocation's flags into its target struct (kept out
/// of `run`'s match arm so the dispatcher's line count stays inside the
/// pretender ratchet).
fn cmd_check_command(
    command: &Commands,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    let Commands::Check {
        spec_path,
        oracle,
        before,
        closed_world,
        structural_only,
        declare_expectation,
        out_dir,
        timeout_secs,
    } = command
    else {
        unreachable!("cmd_check_command is called only for Commands::Check")
    };
    let target = specodelic::check::CheckTarget {
        oracle: oracle.clone(),
        before: before.clone(),
        closed_world: *closed_world,
        structural_only: *structural_only,
        declare_expectation: *declare_expectation,
        out_dir: out_dir.clone(),
        timeout_secs: *timeout_secs,
    };
    // The gate's corpus context (specodelic-qbox): the same discovery and
    // the same batch parse conform uses — the judged file is linted
    // WITHIN its corpus, so its cross-file references resolve instead of
    // dangling. No corpus root means the labeled isolated-file fallback.
    let (corpus_ctx, corpus_warnings) = commands::corpus::corpus_context_for(spec_path, verbosity);
    let gate = specodelic::check::CorpusGate {
        corpus: corpus_ctx,
        warnings: corpus_warnings,
    };
    specodelic::check::cmd_check_in_corpus(
        spec_path, target, gate, format, verbosity, stdout, stderr,
    )
}

fn run(
    cli: &Cli,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    match &cli.command {
        Commands::Lint {
            paths,
            base,
            conform_records,
        } => cmd_lint_conform_records(
            paths,
            base.as_deref(),
            conform_records.as_deref(),
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Parse { file } => cmd_parse(file, format, verbosity, stdout, stderr),
        Commands::Provenance { change_dir } => {
            commands::provenance::cmd_provenance(change_dir, format, verbosity, stdout, stderr)
        }
        Commands::Graph {
            paths,
            format: Some(format),
            view,
            contracts,
            oracle,
        } => cmd_graph_projection(
            paths,
            format,
            view.as_deref(),
            contracts.as_deref(),
            oracle.as_deref(),
            stdout,
            stderr,
        ),
        Commands::Graph {
            contracts, oracle, ..
        } if contracts.is_some() || oracle.is_some() => {
            scenario_arg_refusal(
                "the --contracts/--oracle arguments belong to the scenario view (--view scenario)",
                "pass --view scenario <slug> --format <fmt> to project a scenario card",
                stderr,
            );
            2
        }
        Commands::Graph { paths, .. } => cmd_graph(paths, format, verbosity, stdout, stderr),
        Commands::Compile { paths, out_dir } => {
            cmd_compile(paths, out_dir, format, verbosity, stdout, stderr)
        }
        Commands::ModelCheck {
            paths,
            out_dir,
            max_depth,
            max_states,
            timeout_secs,
            backend,
            tlc_jar,
        } => cmd_model_check(
            paths,
            CheckTarget {
                out_dir: out_dir.clone(),
                bound: model_check::Bound {
                    max_depth: *max_depth,
                    max_states: *max_states,
                    timeout_secs: *timeout_secs,
                },
                backend: backend.clone(),
                tlc_jar: tlc_jar.clone(),
            },
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Verify {
            paths,
            out_dir,
            timeout_secs,
        } => cmd_verify(
            paths,
            out_dir,
            *timeout_secs,
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Conform {
            spec_path,
            oracle,
            closed_world,
            structural_only,
            out_dir,
        } => commands::corpus::cmd_conform(
            spec_path,
            commands::corpus::ConformTarget {
                oracle: oracle.clone(),
                closed_world: *closed_world,
                structural_only: *structural_only,
                out_dir: out_dir.clone(),
            },
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Audit {
            spec_path,
            oracle,
            before,
            closed_world,
            declare_expectation,
            out_dir,
        } => audit::cmd_audit(
            spec_path,
            audit::AuditTarget {
                oracle: oracle.clone(),
                before: before.clone(),
                closed_world: *closed_world,
                declare_expectation: *declare_expectation,
                out_dir: out_dir.clone(),
            },
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Check { .. } => {
            cmd_check_command(&cli.command, format, verbosity, stdout, stderr)
        }
        Commands::Rename {
            old_id,
            new_id,
            paths,
        } => cmd_rename(old_id, new_id, paths, format, verbosity, stdout, stderr),
        Commands::Refactor {
            paths,
            high_fan_in,
            changeset,
        } => cmd_refactor(
            paths,
            *high_fan_in,
            changeset.as_deref(),
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Merge {
            branch,
            base,
            paths,
        } => cmd_merge(
            branch.as_deref(),
            base.as_deref(),
            paths,
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::Orchestrate {
            paths,
            out_dir,
            max_depth,
            max_states,
            timeout_secs,
            backend,
            tlc_jar,
        } => cmd_orchestrate(
            paths,
            OrchestrateTarget {
                out_dir: out_dir.clone(),
                bound: model_check::Bound {
                    max_depth: *max_depth,
                    max_states: *max_states,
                    timeout_secs: *timeout_secs,
                },
                backend: backend.clone(),
                tlc_jar: tlc_jar.clone(),
            },
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::New { id, file } => {
            cmd_new(id, file.as_deref(), format, verbosity, stdout, stderr)
        }
        Commands::Migrate(args) => cmd_migrate_verb(args, format, verbosity, stdout, stderr),
        Commands::Explain { topic } => {
            cmd_explain(topic.as_deref(), format, verbosity, stdout, stderr)
        }
        Commands::Guide { schema } => cmd_guide(*schema, format, verbosity, stdout, stderr),
        Commands::Doctor { fix } => cmd_doctor(*fix, format, verbosity, stdout, stderr),
        Commands::Init { force } => cmd_init(*force, format, verbosity, stdout, stderr),
        Commands::Feedback {
            kind,
            dry_run,
            from_last_error,
            title,
        } => cmd_feedback(kind, *dry_run, *from_last_error, title.as_deref()),
        Commands::Hooks { action } => cmd_hooks(
            matches!(action, HooksAction::Install),
            format,
            verbosity,
            stdout,
            stderr,
        ),
        Commands::AgentsDoc => {
            use std::io::Write;
            let _ = write!(stdout, "{}", specodelic::agents_doc::GUIDE);
            0
        }
        Commands::ArchiveCompanion { change_id, dry_run } => {
            cmd_archive_companion(change_id, *dry_run, format, verbosity, stdout, stderr)
        }
        Commands::Skill {
            action: SkillAction::Install { dir },
        } => cmd_skill_install(dir.clone(), format, verbosity, stdout, stderr),
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            match generate_completions(&mut cmd, *shell) {
                Ok(()) => 0,
                Err(e) => {
                    let out: Output<serde_json::Value> =
                        Output::failure(format!("completions generation failed: {e}"));
                    emit_report(out, None, format, verbosity, stdout, stderr);
                    1
                }
            }
        }
    }
}

/// The named roots of a batch: the paths as given, defaulting to
/// `./specs` (shared by collect_specs and the projection exit-code
/// check — specodelic-0zk).
pub(crate) fn named_roots(paths: &[String]) -> Vec<std::path::PathBuf> {
    if paths.is_empty() {
        vec!["specs".into()]
    } else {
        paths.iter().map(std::path::PathBuf::from).collect()
    }
}

/// Collect spec files from paths (files, or directories searched
/// recursively for `.md`, skipping hidden and build directories:
/// `.git`, `target`, `node_modules`, anything dot-prefixed).
pub(crate) fn collect_specs(paths: &[String]) -> Vec<std::path::PathBuf> {
    /// Directories never descended into during recursive collection
    /// (beads specodelic-6pi: recursion must not sweep VCS/build junk).
    fn skipped_dir(p: &std::path::Path) -> bool {
        match p.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.starts_with('.') || name == "target" || name == "node_modules",
            None => true,
        }
    }
    fn walk(
        dir: &std::path::Path,
        files: &mut Vec<std::path::PathBuf>,
        visited: &mut std::collections::BTreeSet<std::path::PathBuf>,
    ) {
        // Build aliases: `is_dir()` follows directory symlinks, so a link
        // back to an ancestor would recurse forever with no output at all
        // (specodelic-p39i). Visited-set on the canonical path keeps
        // legitimate symlinked trees supported and cuts cycles; a second
        // link to an already-seen directory also stops duplicate reads.
        let key = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if !visited.insert(key) {
            return;
        }
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                if !skipped_dir(&p) {
                    walk(&p, files, visited);
                }
            } else if p.extension().is_some_and(|e| e == "md") {
                files.push(p);
            }
        }
    }
    let roots = named_roots(paths);
    let mut files = vec![];
    let mut visited = std::collections::BTreeSet::new();
    for root in roots {
        if root.is_dir() {
            // The root itself is never skipped (the user named it);
            // only nested directories are filtered.
            walk(&root, &mut files, &mut visited);
        } else {
            files.push(root);
        }
    }
    files
}

/// The ingestion size cap (hostile-input gate, specodelic-suz): a
/// spec file is prose — corpus files are ~10-50 KB; anything beyond
/// this bound is not a spec, and reading it is an unbounded-memory risk.
pub(crate) const MAX_INPUT_BYTES: u64 = 2 * 1024 * 1024;

/// Corpus discovery (gh#2.2, specodelic-ag5): consumer repos keep their
/// specs under an openspec/ tree (openspec/changes/*/specs/…), while bare
/// `spk lint`/`spk graph` scan `specs/` — so the natural invocation finds
/// nothing and the working one is undiscoverable. When cwd carries an
/// openspec/ tree, the zero-files failures and doctor name it instead of
/// leaving trial-and-error.
pub(crate) fn openspec_tree_present() -> bool {
    std::path::Path::new("openspec").is_dir()
}

/// `spk lint --conform-records` plumbing (ticket specodelic-vkxv): read
/// and parse the oracle JSONL through conform's OWN `parse_corpus` — one
/// parser, never a second — then install the records for this one lint
/// run and delegate to `cmd_lint`. The checker the engine runs is the
/// advisory `linter-scenario_reconciliation` (warnings channel, exit 0);
/// a records file that fails to read or parse is a labeled invocation
/// refusal (exit 2) BEFORE anything is linted — a malformed ledger never
/// half-reconciles.
fn cmd_lint_conform_records(
    paths: &[String],
    base: Option<&str>,
    conform_records: Option<&str>,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    let Some(path) = conform_records else {
        return cmd_lint(paths, base, format, verbosity, stdout, stderr);
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            let out: Output<()> =
                Output::failure(format!("cannot read the conform records {path}: {e}"))
                    .with_next_step(
                        "pass an existing JSONL records file — one {id, setup?, trace} object per line (--conform-records)",
                    );
            emit_report(out, None, format, verbosity, stdout, stderr);
            return 2;
        }
    };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(e) => {
            let out: Output<()> =
                Output::failure(format!("the conform records {path} are not valid UTF-8: {e}"))
                    .with_next_step(
                        "fix the records file — one {id, setup?, trace} JSON object per line (--conform-records)",
                    );
            emit_report(out, None, format, verbosity, stdout, stderr);
            return 2;
        }
    };
    let records = match specodelic::conform::parse_corpus(text) {
        Ok(records) => records,
        Err(e) => {
            let out: Output<()> = Output::failure(format!(
                "the conform records {path} failed to parse: {e}"
            ))
            .with_next_step(
                "fix the records file — the same JSONL `spk conform --oracle` consumes (--conform-records)",
            );
            emit_report(out, None, format, verbosity, stdout, stderr);
            return 2;
        }
    };
    // One lint run, one carrier lifetime: installed before `cmd_lint`
    // (which may lint twice — the requested set and the corpus-wide
    // resolution pass — so the records must survive both), cleared when
    // it returns. Process-local by construction: one CLI invocation is
    // one process.
    let _records = specodelic::lint::set_conform_records(std::sync::Arc::new(records));
    cmd_lint(paths, base, format, verbosity, stdout, stderr)
}

/// Parse a batch, skipping non-spec files (no frontmatter) with a note.
/// A `*.checklist.md` file is not a spec — it's the external-completeness
/// manifest (openspec/specs/linter-external_completeness/spec.md, mp1 row 10 decision):
/// parsed leniently into [`checklist::Checklist`] and returned alongside
/// the specs for `spk lint`'s optional non-gating pass. Other commands
/// ignore checklists (external_completeness never gates a stage).
/// The batch parse outcome: specs, declared checklists, labeled skip
/// notes, and STRUCTURED parse errors (Ro5 CORR-001 over
/// specodelic-8kk — gates read the fourth element, never note prose;
/// a file whose path contains "parse error" must not flip a gate).
pub(crate) fn parse_batch(
    paths: &[String],
    verbosity: Verbosity,
) -> (
    Vec<Spec>,
    Vec<checklist::Checklist>,
    Vec<String>,
    Vec<String>,
) {
    let mut specs = vec![];
    let mut checklists = vec![];
    let mut notes = vec![];
    let mut parse_errors: Vec<String> = vec![];
    for f in collect_specs(paths) {
        // Hostile-input gate (specodelic-suz): only regular files of a
        // bounded size are ever read. A FIFO named *.md blocks forever;
        // a char device (/dev/zero) reads unbounded and OOM-kills; an
        // oversized regular file bloats memory. All are labeled, name
        // the offending path, and are skipped — never read.
        let meta = match std::fs::metadata(&f) {
            Ok(m) => m,
            Err(e) => {
                notes.push(format!("{}: unreadable ({e})", f.display()));
                continue;
            }
        };
        if !meta.is_file() {
            notes.push(format!(
                "{}: skipped (not a regular file — only regular files are ingested, never a FIFO, device, or other special file)",
                f.display()
            ));
            continue;
        }
        if meta.len() > MAX_INPUT_BYTES {
            notes.push(format!(
                "{}: skipped (exceeds the 2 MiB input cap — corpus files are ~10-50 KB; split or move the file)",
                f.display()
            ));
            continue;
        }
        let text = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                notes.push(format!("{}: unreadable ({e})", f.display()));
                continue;
            }
        };
        // A checklist manifest declares the external-completeness pass —
        // intercepted before the frontmatter check (it intentionally has
        // none) and never left on the floor as a "skipped" note.
        if checklist::is_checklist_path(&f) {
            checklists.push(checklist::parse_str(f.clone(), &text));
            continue;
        }
        // Non-spec files (STATUS.md, USAGE.md, ...) have no frontmatter — skip.
        if !text.trim_start().starts_with("---") {
            notes.push(format!(
                "{}: skipped (no frontmatter — not a spec file)",
                f.display()
            ));
            continue;
        }
        match spec::parse_str(&text) {
            Ok(mut s) => {
                s.path = Some(f);
                specs.push(s);
            }
            Err(e) => parse_errors.push(format!("{}: parse error: {e}", f.display())),
        }
    }
    let _ = verbosity;
    (specs, checklists, notes, parse_errors)
}

/// Set when a report could not be written to stdout for a reason other
/// than a consumer closing the pipe (specodelic-nnbf): a truncated
/// envelope must never read as a clean run.
static REPORT_WRITE_FAILED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Classify one report write: `true` when the failure must fail the run.
/// `BrokenPipe` is a consumer that stopped reading (`spk graph | head`),
/// not a report-integrity problem — that stays a graceful exit 0.
fn write_failed(result: std::io::Result<()>) -> bool {
    match result {
        Ok(()) => false,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => false,
        Err(e) => {
            use std::io::Write as _;
            let _ = writeln!(std::io::stderr(), "report write failed: {e}");
            true
        }
    }
}

fn emit_report<T: serde::Serialize + std::fmt::Debug>(
    out: Output<T>,
    human_text: Option<String>,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) {
    let mut failed = false;
    if format == OutputFormat::Human {
        if let Some(text) = &human_text {
            failed |= write_failed(writeln!(stdout, "{text}"));
        }
        failed |= write_failed(
            out.with_verbosity(Verbosity::MAX + 1)
                .emit(VERSION, format, verbosity, stdout, stderr),
        );
    } else {
        failed |= write_failed(out.emit(VERSION, format, verbosity, stdout, stderr));
    }
    if failed {
        REPORT_WRITE_FAILED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_pipe_is_not_a_report_write_failure() {
        let epipe = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "consumer left");
        assert!(!write_failed(Err(epipe)), "`| head` stays a graceful exit");
        assert!(!write_failed(Ok(())), "a completed write is not a failure");
    }

    #[test]
    fn other_write_errors_fail_the_run() {
        let failed = std::io::Error::other("no space");
        assert!(
            write_failed(Err(failed)),
            "a truncated report must not exit 0 (specodelic-nnbf)"
        );
    }

    /// specodelic-p39i: a directory symlink pointing back at an ancestor
    /// used to recurse forever with no output; the walk now visits each
    /// canonical directory once.
    #[cfg(unix)]
    #[test]
    fn corpus_walk_terminates_on_a_symlink_cycle() {
        let dir = std::env::temp_dir().join(format!("spk_loop_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(
            sub.join("d.md"),
            "---\nid: d\nkind: intent\nstatement: \"THE d system SHALL exist.\"\n---\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(&dir, sub.join("up")).unwrap();
        let files = collect_specs(&[dir.display().to_string()]);
        assert_eq!(files.len(), 1, "the cycle is cut: {files:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
