# Change: Add the scenario card view (`spk graph --view scenario <slug>`)

## Why

Revision 23 landed the scenario layer: `#### Scenario:` headings record
their slugs, the optional `### Scenario bindings` table binds a slug to
its file's machine (`given`/`on`/`asserts`/`verifies`), and 687
espectacular contracts carry the archetype and test bindings for the
same slugs (hh64). Nothing renders that join. A reviewer asking "what
does this scenario claim about its machine, how confident is the claim,
and what tests stand behind it" must read four artifacts by hand — the
spec's Model, the bindings table, the contract TOML, and the oracle
corpus — with no cross-check between them. The bindings table exists
precisely to be projected; leaving it unrendered repeats the states-view
gap (specodelic-kl1o) one layer up: structure the code and tests pin but
no view shows.

The data is already extracted: the parse records the binding rows and
the heading slugs; `graph::build` resolves every binding-cell reference
(and reports the unresolved ones as structured dangles); the states core
folds the machine; `conform::classify_traces` grades oracle traces
parse-level. Under D1 (views derive from artifacts alone) a scenario
projection is a transform, not a new extraction — and the card is the
view that makes the binding layer thinkable-with at exactly the moment
the corpus starts adopting bindings one file at a time.

## What Changes

- `spk graph --view scenario <slug>`: a new view over the parsed corpus,
  same three-format contract as the other views (`--format edges` TSV,
  dot, mermaid). ONE parse-level projection joining four mechanisms,
  bindings as the join key:
  - **Bindings (claim layer):** the owning file's machine renders with
    the states view's folding conventions (one solid labeled edge per
    transition, fan-in suffixes over distinct sources); `given` and
    `asserts` citations highlight their states (bold + dotted claim
    edge from the binding node), `on` citations bold their transitions'
    folded edges, `verifies` citations render one labeled precondition
    frame per cited constraint (`constraint_guards_are_frames`
    precedent), never machine nodes.
  - **Dangling citations:** an unresolved binding-cell reference
    renders red-dashed naming the target and draws NO edge and NO node
    — no phantom elements ever (specodelic-szen class). The card is
    parse-level ("requires parsed, not linted"): fixtures may be
    lint-dirty and still render, exit 0.
  - **Confidence grading (per binding row):** three pinned tiers —
    `unconfirmed` (status absent or `draft`: hatched gray dash +
    `[unconfirmed]` badge), `confirmed` (status `confirmed`, no oracle
    evidence: plain, its own middle tier), `attested` (status
    `confirmed` AND ≥1 conform verdict record for the slug: the
    strongest tier, the badge carries the verdict breakdown). `--oracle
    <scenarios.jsonl>` supplies the records; classification runs
    parse-level against the binding's own file (no lint gate, no
    compiled artifacts). The verdict layer absent renders the labeled
    `no_conform_records` element.
  - **Archetype and contract test bindings (hh64 join, reused
    verbatim):** every `*.toml` beneath `--contracts` (default
    `.espectacular`) with ONLY the dir-root `config.toml` excluded,
    contract `id` == slug exactly, `[[tests.<runner>]]` entries
    carrying a non-empty `command` or `flags`, active-only
    contribution (status/superseded_by), DISTINCT pairs, sorted
    everywhere. Absent layers render the labeled `no_archetype` /
    `no_test_bindings` elements; the layers are independent (tests
    render under a `no_archetype` element); an inactive matching
    contract annotates (`contract_inactive`) without contributing. A
    contracts dir that is missing, empty, or holds a malformed contract
    refuses with a labeled hint before any output (the hh64
    out-of-scope / artifact-invalid classes).
- A slug with no binding row renders the labeled `no_projection`
  element and exits 0 — in every format, regardless of the contracts
  dir (the join key fires before any other input loads). A slug bound
  by more than one row refuses (exit 2) naming every binding file.
- View selection grows by one: `--view scenario <slug>` (the slug
  rides the `--view` option as its second value — equivalently
  `scenario=<slug>` — because clap cannot follow a variadic positional
  with another positional safely; every other breach is a labeled
  exit-2 refusal). `--contracts` and `--oracle` are scenario-view-only
  and refuse outside it. No existing view's output changes — the
  wiring/states/precedence/raw projections are byte-unchanged.
- View logic lives in a dedicated module, `src/graph_scenario.rs`
  (src/graph.rs stays the shared projection core the future Turtle
  emission builds on); the CLI dispatch wires through
  `src/commands/corpus.rs`.
- Out of scope (named rejections): cross-file binding projections (the
  own-file v1 restriction is Revision 23's; lifting it is its own
  revision); a JSON envelope for the card (views are text projections
  by contract); archetype value-set validation (PF/SA/BP/CE/NR is the
  format doc's closed set — enforcement is a linter beat, the card
  renders the cell verbatim); editing the linter or conform engines
  (read-only consumption of both).

## Impact

- **Affected specs**: `openspec/specs/graph-views/spec.md` (five new
  requirement families, pinned tokens: `no_projection`,
  `no_archetype`, `no_test_bindings`, `no_conform_records`; tiers
  `unconfirmed` < `confirmed` < `attested`).
- **Affected code**: `src/graph_scenario.rs` (new: the projection core,
  the hh64 contract join, the oracle layer, three renderers),
  `src/graph.rs` (visibility only: shared helpers + the states core
  reusable from the card — no behavior change), `src/main.rs` (one
  view variant + the `--view` value grammar + scenario-only input
  guards), `src/commands/corpus.rs` (the card's dispatch + exit
  mapping), `src/lib.rs` (module registration).
- **Unaffected**: all existing projections and views byte-for-byte; the
  linter; the conform engine; the contract TOML format.
- **Deploy order**: none — additive view, no data migration; ships
  behind the normal red-first gate.
