# specodelic justfile — local/CI workflow for the specodelic CLI
#
# Run `just` for default (build + test), `just ci` for the full gate.
# The openspec/specs/ tree is the dogfood corpus (single tree, specodelic-jf1):
# format's own spec files.

set shell := ["bash", "-uc"]

# Default: build and test
default: build test

# === Build Commands ===

build:
    cargo build

build-release:
    cargo build --release

install:
    cargo install --path .

# === Test Commands ===

test:
    cargo test

test-name name:
    cargo test {{name}} -- --nocapture

# Smart test run (default for agents / iterative red→green loops):
# testaruda computes the affected test set from the working diff via
# provenance analysis, runs only those tests, and ingests the results.
# Falls back to a plain `cargo test` if the store/config is missing or
# confidence is low (--safe). The full `cargo test` remains the CI gate
# (`just ci`); this recipe is for fast feedback, not the gate.
test-smart:
    testaruda select --safe --human

# Blast-radius preview: list the tests a change WOULD affect without
# running anything. Useful before a refactor; pass an explicit file
# list: just test-blast src/foo.rs,tests/foo.rs
test-blast *files:
    #!/usr/bin/env bash
    if [ -z "{{files}}" ]; then
        testaruda select --pre-edit --human
    else
        testaruda select --pre-edit --human --files "{{files}}"
    fi

# === Testaruda observability ===

# Usage counters: tests tracked, runs ingested, quarantined (flaky) tests
test-metrics:
    testaruda metrics --human

# Cross-tool health summary (also covers other .genesis/tools.toml tools)
test-status:
    testaruda status --human

# Calibration gate: does the predictive ranking actually recall failures?
# NOTE: reports NOT CALIBRATED while ingested runs contain zero failures
# (recall 0/0 degenerates to 0.0) — that is a no-signal state, not a
# regression. It becomes meaningful once a real failure has been ingested.
test-calibrate:
    testaruda calibrate --human

# Cross-validate selection semantics against the Soufflé Datalog oracle
test-oracle:
    testaruda oracle --human

# Why did (or didn't) a test get selected? Pass a test node_id or numeric
# ID — node_ids are store-relative, e.g. src::lint::anchors_resolve_but_name_no_row(Test)
# (not the full crate path cargo prints). List IDs: sqlite3 .testaruda/store.db \
#   "select id, node_id from test_items;"
test-why test_id:
    testaruda explain --human "{{test_id}}"

# === Lint Commands ===

fmt:
    cargo fmt

fmt-check:
    cargo fmt --check

lint:
    cargo clippy -- -D warnings

# === Spec Commands ===

# Lint the corpus with the freshly built specodelic (coverage gaps tracked in beads)
lint-specs:
    spk lint openspec/specs

# Derive the reference graph (corpus-wide — graph resolves across the
# whole tree, capability specs included)
graph-specs:
    spk graph openspec/specs

# Validate every active change and every capability spec (openspec, strict,
# non-interactive — CI safe). Plain pinned invocation (specodelic-s8fg
# task 6, decision 2026-10-19-validate-pin-retired.md): the 0.19.0 pin was
# retired with the dual-format delta shape; `openspec` on PATH must BE
# @fission-ai/openspec@2.1.0 (CI installs it; dev machines:
# `npm install -g @fission-ai/openspec@2.1.0`).
openspec-validate:
    python3 scripts/spec_validate.py

# Lint the openspec tree with the freshly built spk: dual-format files
# (frontmatter + tables) are checked; plain prose files are exempt
# (no frontmatter — not a spec file)
lint-deltas:
    spk lint openspec

# Corpus-wide model-check gate (specodelic-12e): the model checker must be
# exercised on the corpus the tool ships with — its artifacts were once
# re-keyed by hand without a re-run, and just ci stayed green because no
# stage ran model-check at all. `spk` via the [dev] shim so the gate can
# never hit a stale installed binary. Fails the gate on any non-clean
# outcome (nonzero exit).
model-check-specs:
    cargo run -q --bin spk -- model-check {{CORPUS_DIRS}}

# The properties-only verify gate (add-verify-runner-seams, P3): a scoped
# CI gate that fails IFF some file's PROPERTIES gate failed. It never
# fails on a skipped, stale or missing MODEL stage — the model gate's
# state rides its own envelope field — and it never claims `verified`.
# The per-file `properties.state` is exactly the signal ("failed" iff a
# compiled block failed). `spk` via the [dev] shim so the gate can
# never hit a stale installed binary; the verify command's own exit code
# (1 on any blocked file) is deliberately ignored — this gate is scoped
# to the properties stage.
verify-properties *paths:
    #!/usr/bin/env bash
    set -euo pipefail
    # just interpolates the variadic parameter into the script text (the
    # recipe's arguments are not shell positional parameters) — split them
    # back into the script's own argument list.
    set -- {{paths}}
    if [ "$#" -eq 0 ]; then
        echo "usage: just verify-properties <spec files...>" >&2
        exit 2
    fi
    out="$(spk verify --json "$@" 2>/dev/null || true)"
    printf '%s' "$out" | python3 -c 'import json,sys; data=(json.load(sys.stdin) or {}).get("data") or {}; files=(data.get("verified") or [])+(data.get("blocked") or []); bad=[f for f in files if ((f.get("properties") or {}).get("state"))=="failed"]; [print("properties failed: {} — {}".format(f.get("file"), (f.get("properties") or {}).get("detail"))) for f in bad]; sys.exit(1 if bad else 0)'

# The scoped properties gate for the migrated corpus files (specodelic-lf3):
# it fails IFF the PROPERTIES gate failed for
# openspec/specs/compile/spec.md, openspec/specs/packs/spec.md,
# openspec/specs/specodelic/spec.md or openspec/specs/kinds/spec.md —
# "failed" means a compiled proptest! block failed. It never fails on a
# skipped, stale or missing MODEL stage (the model gate's state rides its
# own envelope field) and it never claims `verified`: the scoped
# properties-only verdict leaves verify's `both_gates_required`
# conjunction untouched — a properties pass here is not a file verdict.
# The PROPERTIES stage itself must be a PASS, not merely "not failed":
# a stale, missing or uncompilable artifact means no block was judged
# (the corpus could not even be compiled), and a gate that passes on an
# unjudged stage is a green light with nothing behind it.
# `spk` via the [dev] shim so the gate can never hit a stale
# installed binary; the verify command's own exit code (1 on any blocked
# file) is deliberately ignored — this gate is scoped to the properties
# stage.
verify-specs:
    #!/usr/bin/env bash
    set -euo pipefail
    out="$(spk verify --json openspec/specs/compile/spec.md openspec/specs/packs/spec.md openspec/specs/specodelic/spec.md openspec/specs/kinds/spec.md 2>/dev/null || true)"
    if [ -z "$out" ]; then
        echo "verify-specs: the verify command produced no output — the properties stage could not be judged" >&2
        exit 1
    fi
    printf '%s' "$out" | python3 -c 'import json,sys; data=(json.load(sys.stdin) or {}).get("data") or {}; files=(data.get("verified") or [])+(data.get("blocked") or []); bad=[f for f in files if ((f.get("properties") or {}).get("state"))!="pass"]; [print("properties not passed: {} — {}: {}".format(f.get("file"), (f.get("properties") or {}).get("state"), (f.get("properties") or {}).get("detail") or f.get("message"))) for f in bad]; sys.exit(1 if bad else 0)'

# The corpus-backed capability dirs — the files that were the specs/
# corpus before the single-tree migration (specodelic-jf1). compile and
# model-check are per-file gates that refuse stateless specs, so the
# capability specs authored without a Model section cannot ride them;
# the dogfood compile/model-check gates target exactly this set (their
# artifacts are the tracked specodelic/ corpus).
CORPUS_DIRS := "openspec/specs/specodelic openspec/specs/kinds openspec/specs/packs openspec/specs/graph openspec/specs/compile openspec/specs/model_check openspec/specs/verify openspec/specs/rename openspec/specs/merge openspec/specs/refactor openspec/specs/orchestrate openspec/specs/errors openspec/specs/linter-frontmatter openspec/specs/linter-schema_shape openspec/specs/linter-ears_syntax openspec/specs/linter-coverage openspec/specs/linter-graph_shape openspec/specs/linter-model_shape openspec/specs/linter-referential_integrity openspec/specs/linter-external_completeness openspec/specs/linter-failure_shape openspec/specs/linter-observability"

# Epic status snapshot for autonomous orchestration (specodelic-k9v): pipeline
# run states, in-progress tickets, unpushed commits, subagent session audit
epic-status:
    bash scripts/epic-status.sh

# Section-sync check: in every dual-format file the ADDED Requirements
# and Requirements sections must carry identical requirement text
sync-sections:
    python3 scripts/check_section_sync.py openspec

# Lint fenced spec examples embedded in the corpus docs (USAGE.md's
# quick-start blocks are runnable format artifacts — they drifted once,
# specodelic-vpx; this gate keeps every frontmatter example lint-clean)
lint-doc-examples:
    python3 scripts/check_doc_examples.py openspec/specs openspec/USAGE.md

# Docs-accuracy gate (specodelic-lf4b.10): re-run the quickstart commands
# whose output is captured verbatim in docs/src/installation.md and
# docs/src/examples/worked-example.md, and diff the real output against
# the fenced blocks in the docs. Captured output rots as the tool evolves
# (the 7-vs-9 explain-topics drift is the existence proof); this fails on
# drift naming the doc and command. Scenario inputs live under
# docs/fixtures/doc-outputs (inputs only — expected outputs are parsed
# live from the docs, never duplicated). Never hand-edit an expected
# block to go green: re-capture from the real binary instead.
doc-examples:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -q
    python3 scripts/check_quickstart_outputs.py --spk target/debug/spk

# Honest dogfood gate: corpus findings vs the shrink-only baseline
# (openspec/specs/.lint-baseline). Baseline is empty today — the corpus lints
# fully clean — so this is strict zero-findings until an entry is added,
# and an entry may only ever be REMOVED, never added.
lint-baseline:
    python3 scripts/check_lint_baseline.py openspec/specs

# SUMMARY completeness: every frontmatter-bearing openspec/specs/<cap>/spec.md
# must be linked from docs/src/SUMMARY.md
# (hand-written SUMMARY can silently miss new spec files, specodelic-b3p)
summary-completeness:
    python3 scripts/check_summary_completeness.py .

# Format-summary copies must name the four layers in order (specodelic-oeuz)
format-summary:
    python3 scripts/check_format_summary.py .

# Explain-topic doc guard: README.md, docs/src/index.md and
# docs/src/installation.md must agree with the served `spk explain`
# TOPICS count parsed from src/guide.rs (README said six, index said
# eight, installation said seven — against a binary serving nine;
# specodelic-lf4b.1). The stdlib unittest for the guard needs no
# separate recipe: sync-sections-test below discovers all
# scripts/test_*.py, including test_check_explain_topic_docs.py.
check-explain-topic-docs:
    python3 scripts/check_explain_topic_docs.py .

# Pack-inventory doc guard (specodelic-typ0): README.md,
# docs/src/{index,faq,commands}.md and llms.txt claim pack counts and
# name pack ids as hardcoded prose — the inventory drifted twice on the
# same day (README "four" vs commands.md "three"; fd2fbe0 fixed by
# hand). Source of truth is packs/*.md frontmatter; the guard fails on
# any count phrase that matches no derived count, any audited surface
# missing a required pack id, and a stale llm.txt (regenerated via
# stamp_llms.py root, never hand-edited). The stdlib unittest for the
# guard needs no separate recipe: sync-sections-test discovers all
# scripts/test_*.py, including test_check_pack_doc_counts.py.
pack-doc-counts:
    python3 scripts/check_pack_doc_counts.py .

# Evidence-axis drift guard (add-evidence-record-axes): the normative
# five-axis table in docs/src/graded-evidence.md must match the code
# closed sets (Verdict, AuditClass, AuditClass::of) in both directions;
# reserved rows must carry triggers; unparseable input fails closed.
# The stdlib unittest needs no separate recipe: sync-sections-test
# discovers all scripts/test_*.py, including test_check_evidence_axes.py.
evidence-axes:
    python3 scripts/check_evidence_axes.py .

# Tests for the section-sync script itself (stdlib unittest): drift
# logic + the capability-format check (openspec/specs/<cap>/spec.md
# must be dual-format — frontmatter-less capability specs fail CI;
# spk lint cannot see them, they parse-skip)
sync-sections-test:
    python3 -m unittest discover -s scripts -p 'test_*.py'

# Archive a change bypassing the lossy spec regeneration, then copy each
# dual-format delta verbatim into openspec/specs/ (the specodelic layer
# survives into engineering truth)
archive-change id:
    #!/usr/bin/env bash
    set -euo pipefail
    # Delegates to the tool-level companion (specodelic-fzo / GH#7):
    # openspec archive --skip-specs + verbatim deploy of the archived
    # deltas, fail-closed on any delta lacking the dual-format layer.
    # `spk` via the [dev] shim so the recipe can never hit a stale
    # installed binary lacking the subcommand.
    #
    # `just` treats `id=<value>` as a positional value, so the corpus's
    # documented form (`just archive-change id=<change-id>`) arrives with the
    # literal `id=` prefix attached; the normalizer strips it before the
    # companion sees it (specodelic-4yve).
    #
    # The companion goes through `cargo run --bin spk` (the 4yve contract
    # stubs cargo to observe the call) so the recipe can never hit a stale
    # installed spk lacking the subcommand — cargo builds the workspace bin.
    change_id="$("{{justfile_directory()}}/scripts/archive_change_id.sh" "{{id}}")"
    cargo run -q --bin spk -- archive-companion "$change_id"

# Derived graph views (add-graph-views D6, tasks 3.1–3.3): regenerate the
# Mermaid includes in docs/src/views/ from this repo's own corpus. The
# views are build-time artifacts — gitignored, never committed — so
# graph_is_derived_not_authored holds by construction (no hand-edit path,
# no staleness machinery). All envelopes come from the same freshly built
# binary (`spk` via the [dev] shim); the graph and schema envelopes
# feed scripts/graph_views.py; intermediate exports stay in target/
# (gitignored). Deliberately NOT in `just ci` (task 3.3): rendering is
# build-time only, and an artifact that is never stored cannot go stale.
docs-graphs:
    #!/usr/bin/env bash
    set -euo pipefail
    SCRATCH=target/docs-graphs
    OUT=docs/src/views
    rm -rf "$SCRATCH"
    mkdir -p "$SCRATCH" "$OUT"
    # Same binary, one build: the graph and schema envelopes (task 3.1)
    spk graph openspec/specs --format edges > "$SCRATCH/edges.tsv"
    spk graph openspec/specs --json > "$SCRATCH/graph.json"
    spk lint openspec/specs --json > "$SCRATCH/lint.json"
    spk guide --schema --json > "$SCRATCH/schema.json"
    # Derived views → docs/src/views/ (gitignored, D6)
    python3 scripts/graph_views.py schema "$SCRATCH/schema.json" \
        > "$OUT/schema.md"
    python3 scripts/graph_views.py states "$SCRATCH/edges.tsv" \
        --graph "$SCRATCH/graph.json" --lint "$SCRATCH/lint.json" \
        > "$OUT/states.md"
    python3 scripts/graph_views.py trace "$SCRATCH/edges.tsv" \
        --graph "$SCRATCH/graph.json" --lint "$SCRATCH/lint.json" \
        > "$OUT/trace.md"
    spk graph openspec/specs --view wiring --format mermaid \
        > "$OUT/wiring.md"
    # ASCII renderings — external renderer through the D8 pipe (decision
    # record openspec/decisions/2026-10-16-gently-render-boundary.md):
    # gently, the family's Graph::Easy port, parses the DOT projection
    # natively. A missing renderer degrades to a labeled note, never a
    # silently clean artifact (specodelic-f7yi). Whole-corpus only —
    # per-file/state-machine ASCII is blocked upstream (gently-hpd).
    if command -v gently >/dev/null 2>&1; then
        if ! spk graph openspec/specs --view wiring --format dot \
            | gently --as ascii > "$OUT/wiring.ascii" 2>/dev/null; then
            printf 'gently could not render the wiring projection — a labeled note, never a silently clean artifact; regenerate once upstream layout fixes land (repro: spk graph openspec/specs --view wiring --format dot | gently --as ascii)\n' \
                > "$OUT/wiring.ascii"
        fi
        if ! spk graph openspec/specs --format dot \
            | gently --as ascii > "$OUT/graph.ascii" 2>/dev/null; then
            printf 'gently could not render the whole-corpus projection — a labeled note, never a silently clean artifact; regenerate once upstream layout fixes land (repro: spk graph openspec/specs --format dot | gently --as ascii)\n' \
                > "$OUT/graph.ascii"
        fi
    else
        printf 'gently not installed — ASCII views skipped (cargo install gently-cli)\n' \
            > "$OUT/wiring.ascii"
        cp -f "$OUT/wiring.ascii" "$OUT/graph.ascii"
    fi
    # Clean-tree assertion (task 3.1): after a full build, git status
    # scoped to the output dir must stay empty — the views are gitignored
    # (D6), so any entry here is a leak into the tracked tree.
    if [ -n "$(git status --porcelain --untracked-files=all -- "$OUT")" ]; then
        echo "docs-graphs: generated views leaked into git status:" >&2
        git status --porcelain --untracked-files=all -- "$OUT" >&2
        exit 1
    fi
    echo "graph views regenerated: $OUT/{schema,states,trace,wiring}.md{,.ascii}"

# Build the docs book locally, mirroring the docs.yml workflow steps
# (specodelic-2m7: the shared scripts/stamp_llms.py keeps both paths in
# lockstep — release page before the build, stamped llms.txt after; the
# repo-root narrative is refreshed by the `root` phase, lf4b.11).
# Depends on docs-graphs (add-graph-views task 3.3): the generated views
# must exist before mdbook resolves the {{#include}} directives.
# Fetch the vendored mermaid bundle if missing (see .gitignore for why it
# is not tracked). Version pinned to what mdbook-mermaid 0.17.1 bundles.
# Runs in docs-build AND docs.yml (CI) — keep both paths in lockstep.
[private]
docs-mermaid:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -f vendor/mermaid.min.js ]; then
        mkdir -p vendor
        curl -fsSL -o vendor/mermaid.min.js \
            https://cdn.jsdelivr.net/npm/mermaid@11.6.0/dist/mermaid.min.js
        echo "fetched vendor/mermaid.min.js (mermaid 11.6.0)"
    fi

docs-build: docs-graphs docs-mermaid
    #!/usr/bin/env bash
    set -euo pipefail
    # Single tree (specodelic-jf1): the corpus is the openspec tree;
    # one docs copy (docs/src/specs), the docs/src/openspec mirror is
    # retired with the two-tree layout. The corpus prose companions
    # (STATUS/USAGE/theory/CHANGELOG — pages the docs prose links to)
    # ride the same copy target.
    rm -rf docs/src/specs docs/src/openspec
    cp -r openspec/specs docs/src/specs
    # Companions copy to docs/src/ root, NOT docs/src/specs/: the corpus
    # links them as ../../theory.md (openspec tree depth), so the book
    # source must place them two levels above docs/src/specs/<cap>/spec.md
    # or the rendered links 404 (caught by scripts/check_links.py,
    # specodelic-47gw.6). SUMMARY lists them from docs/src/ accordingly.
    cp openspec/STATUS.md openspec/USAGE.md openspec/theory.md \
        openspec/CHANGELOG.md docs/src/
    # Book link gate (specodelic-zbzq): every relative .md link in the
    # book must resolve to a SUMMARY.md chapter — the four corpus
    # companions were copied and linked from prose but never listed, so
    # the deployed pages 404'd. Runs on the copied tree, same as CI.
    python3 scripts/check_book_links.py docs/src
    python3 scripts/stamp_llms.py page
    mdbook build
    # Unresolved-include gate: mdbook only WARNS on a missing include
    # directive and emits the raw text — a green build can still ship a
    # page with unrendered views. Fail loudly instead (docs.yml runs the
    # same assertion after mdbook build — keep both in lockstep). The
    # {{'{{'}} escapes just's interpolation.
    if grep -rq "{{'{{'}}#include" book/; then
        echo "docs-build: unresolved include directive leaked into the built book:" >&2
        grep -rl "{{'{{'}}#include" book/ >&2
        exit 1
    fi
    python3 scripts/stamp_llms.py llms
    # specodelic-lf4b.11: refresh the repo-root narrative too, so any
    # docs build surfaces drift between llms.txt and llm.txt in git
    # status instead of letting it rot silently.
    python3 scripts/stamp_llms.py root
    echo "docs built: book/index.html"

# Regenerate the checked-in stamped artifacts (docs/src/release.md and
# llm.txt) from Cargo.toml / llms.txt / docs/src/SUMMARY.md — both are
# generated but tracked, so repo browsers read them straight from git
# (specodelic-lf4b.11). release.yml runs the same stamps on a tag push
# and commits them to main (commit-stamp at release time); this target is
# the local equivalent for drift between releases. Never hand-edit those
# two files.
[private]
stamp-artifacts:
    #!/usr/bin/env bash
    set -euo pipefail
    python3 scripts/stamp_llms.py page
    python3 scripts/stamp_llms.py root
    echo "stamped: docs/src/release.md, llm.txt"

# === Research record (kaya) ===

# Capture a scheduled snapshot: observe wai and git, then rebuild products.
# Serialized against concurrent captures via a lockfile; skipped when the
# tree is dirty (checked under the lock, so a queued capture re-checks),
# so a capture never builds over half-finished work. Pattern:
# charly-vibes/kaya justfile:record-capture @ v0.4.1 (specodelic-47gw.1).
# PATH kaya (pinned 0.4.1 in versions.ddl.toml), never a stale install.
# UNBLOCK: a red record-lag gate clears by running this on a CLEAN tree
# (commit first, then `just record-capture`, then push).
record-capture:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p .kaya
    exec 9>.kaya/capture.lock
    flock 9
    if [ -n "$(git status --porcelain)" ]; then
        echo "record-capture: SKIP - working tree is dirty; commit or stash first"
        exit 0
    fi
    kaya import wai --project specodelic
    # --limit 200 (not the adapter default 100): a capture gap (cron
    # outage, holiday) must not leave middle commits unobserved when the
    # import observes only the N most recent commits.
    kaya import git --project specodelic --limit 200 \
        --exclude-message-prefix "chore(record):"
    kaya build
    kaya publish

# Verify the committed record against its projections without writing
record-verify:
    kaya check

# Fail when the record's capture frontier is more than `bound` commits
# behind (nightly-only capture makes a day of lag normal; 60 covers the
# busiest plausible day). Pattern: charly-vibes/kaya record-lag @ v0.4.1.
record-lag mode="fail" bound="60":
    python3 scripts/record-lag.py --mode {{mode}} --bound {{bound}}

# Render the research/publication trees into the built book artifact, then
# check every relative link in the artifact (specodelic-47gw.6; kaya v0.4.1
# pattern). Run after docs-build; the Docs workflow runs the same two
# scripts after its own mdbook build (lockstep via shared scripts).
docs-publications:
    python3 scripts/build_publications.py
    python3 scripts/check_links.py

# === CI Pipeline ===

ci: fmt-check lint test build-release standard-gate openspec-validate lint-deltas model-check-specs verify-specs sync-sections sync-sections-test summary-completeness format-summary check-explain-topic-docs pack-doc-counts evidence-axes lint-doc-examples doc-examples lint-baseline pretender-check guard-kernel-agreement guard-siblings guard-drill-lock guard-espectacular

# Structural-quality hard gate (pretender, gate mode — pretender.toml
# thresholds are a ratchet: entries only move DOWN; never touch .git/hooks,
# the gate runs here and via lefthook pre-commit instead)
# The pin guard runs first (specodelic-6bq2): the ratchet-max values were
# recorded under the pinned pretender's metric counting — another version
# reports false reds. Pin lives in scripts/guards/pretender-pin.sh.
pretender-check:
    scripts/guards/pretender-pin.sh .
    pretender check

# Backend-agreement property (add-min-expr-kernel D2, specodelic-36n): the
# kernel fixture corpus's per-cell three-valued statuses are checked on
# every CI run. Rust-only until l8l — the py backend seat in the harness
# reports labeled Unsupported; the cross-backend assertion activates when
# l8l's emitter lands and is never commented out.
guard-kernel-agreement:
    cargo test --test kernel_agreement
    cargo test --test kernel_agreement_py

# Sibling-tool constraint guard (AGENTS.md hard blockers) — also wired into
# pre-commit/pre-push via lefthook.yml and the .beads/hooks shim chain
guard-siblings:
    scripts/guards/sibling-blockers.sh .

# Gate-drill advisory lock guard (specodelic-do8, dz4 remediation-b): fails
# (exit 1) if a LIVE gate-drill lock is held — a drill's seeded-violation
# state must never be swept into a concurrent session's commit. Stale locks
# warn only. Wired into pre-commit AND pre-push via lefthook.yml; drills
# should be run through scripts/guards/gate-drill.sh (worktree or lock).
guard-drill-lock:
    scripts/guards/gate-drill-lock.sh check .

# Espectacular scenario-conformance gate (specodelic-c0o): every deployed
# openspec #### Scenario: block must resolve to a contract TOML in
# .espectacular/ whose bound test actually runs and passes. Espectacular is
# READ-ONLY over openspec/ — findings never drive spec edits. Pre-commit
# runs the structural-only half (ah check in lefthook.yml, EDGE-003: no
# test execution at commit time); this recipe adds the executed half.
guard-espectacular:
    ah check --run-tests

# Session start
prime:
    bd ready

# Publish to crates.io (run after `just ci` passes)
publish:
    cargo publish

# Render the scenario card (a950) for one slug over the spec corpus:
# `just scenario-view transitions-fold-to-labeled-edges`
scenario-view id:
    spk graph --format edges --view scenario {{id}} openspec/specs

# RED gate for the recipe (wlkt.2): a fixture card renders byte-identically twice
scenario-view-gate:
    python3 scripts/scenario_view_gate.py

# Binding-on-touch meter (wlkt.2): unannotated-hint counts per capability
scenario-waves:
    python3 scripts/scenario_wave_status.py

# Fleet standard gate (specodelic-kaji): enrolled in `ddl gates standard`.
# Accepted gaps live in .ddl/standard.toml with an expiry; delete them as
# they are fixed. Runs here and via the lefthook pre-push chain.
standard-gate:
    ddl gates standard
