<!--
Embedded Specodelic format primer — rendered by `spk explain`.

Not a spec file: no frontmatter, lives in `src/`, never scanned by the
linter. Closed value sets are NOT listed here — `{{placeholder}}` slots
render from the constants in `src/guide.rs` so the primer cannot
disagree with the enforced sets. Topics are delimited by
`<!-- topic: <id> -->` markers; ids are append-only.
-->

<!-- topic: format -->
# format

Specodelic is a four-layer markdown specification format: **one file is
one spec**, machine-linted and machine-compiled.

A spec file is:

1. **Intent** — a YAML frontmatter block (`id`, `kind`, `statement`).
   The `statement` must match one of the five EARS patterns (topic
   `ears`).
2. **Constraints** — a `## Constraints` markdown table with fixed
   columns (`id`, `kind`, `expr`, `traces_to`). Each row is one named,
   machine-checkable claim.
3. **Model** — a `## Model` section with a `### States` bullet list and
   a `### Transitions` table (`id`, `from`, `to`, `guard`). The machine
   reads the lifecycle; the guard cell cites a Constraint with a
   file-qualified wiki-link (topic `references`).
4. **Properties** — a `## Properties` table (`id`, `kind`,
   `derives_from`, `generator`, `predicate`). Every Constraint needs a
   deriving Property (`coverage`).

Closed sets (Intent kinds, Constraint kinds, Property kinds) render in
topic `kinds`; the typed reference fields render in topic `references`.

File naming law: the frontmatter `id` equals the filename stem with
`-` ⇔ `.` — `linter-graph_shape.md` declares `id: linter.graph_shape`.
`_` is literal in both.

Prose is never parsed (`prose_untouched`): rationale and description
text stay free-form. Only frontmatter and the fixed-schema tables carry
structure. Inside a table cell a literal `|` must be escaped as `\|`
(e.g. a union type `int \| float \| str`) — the parser splits cells on
unescaped pipes.
machine-checkable content, so the linter and compiler inspect
structured fields exclusively.

<!-- topic: ears -->
# ears

The Intent `statement` must match exactly one of the five EARS
patterns, with an imperative `SHALL`:

| Pattern            | Shape                                                  |
|--------------------|--------------------------------------------------------|
| Ubiquitous         | `THE <system> SHALL <response>`                        |
| Event-Driven       | `WHEN <trigger> THE <system> SHALL <response>`         |
| State-Driven       | `WHILE <state> THE <system> SHALL <response>`          |
| Unwanted-Behavior  | `IF <condition> THEN THE <system> SHALL <response>` (also `WHEN <trigger> THEN … SHALL`) |
| Optional-Feature   | `WHERE <feature> IS INCLUDED THE <system> SHALL <response>` |

Conformance is shape-only grammar checking — word choice inside the
slots is never judged. A statement without `SHALL` fails
`ears_syntax`; so does a statement matching no pattern.

<!-- topic: kinds -->
# kinds

Intent `kind` — one of: {{intent_kinds}}.

Constraint row `kind` (`constraint_kind_closed`) — one of:
{{constraint_kinds}}.

- `invariant` — a claim the machine checks; the only kind of Constraint
  a transition `guard` may cite (a guard may also cite a State — the
  "has reached state X" pattern).
- `advisory` — a claim checked and reported but never gating; it can
  never guard a transition, by typing not by convention.
- `effect` — an output claim; the only kind a State `emits` field may
  reference (the Moore-machine output of that state).
- `extension_point` — a published contract a consumer file points at
  outbound via `satisfies`; the consumer's row keeps its own ordinary
  `traces_to`.

Property row `kind` (`property_kind_closed`) — one of: {{property_kinds}}.

- `unit` — one proptest block from the predicate.
- `law` — the predicate expands into one block per named `**case:**`
  label; `law_requires_cases` demands at least `identity` and
  `associativity` — a floor, not a ceiling. Since Revision 21 a case may
  carry its own executable body under its case key (`**case::**`),
  written as ``**identity::** `**rust:** v0.len() >= 1` ``: the body is
  emitted verbatim as that case's block, and a case with no body keeps
  the `todo_predicate!` placeholder. The labels stay the enumeration of
  record — a body never adds a case.

Closed sets grow only under a new `## Revision` heading, never silently
(`append_only_variants`).

<!-- topic: references -->
# references

Structured cells reference other specs with `[[wiki-links]]` — a target
may be a file id (`specodelic`), a row id (`specodelic.model_present`),
a section anchor (`model.state`), or a row member
(`specodelic.model.parse`). Every structured-field reference must
resolve somewhere in the corpus (`total_refs`).

**Refs are file-qualified**: the general shape is
`[[<file-id>.<row-id>]]`. A bare-text cell (`derives_from: C-foo`)
produces no reference at all — the property reports as orphaned. A bare
`[[C-foo]]` (no dot in the target) is skipped as metasyntactic in every
file: dotless spellings are format prose, never references. A
`spec.md` file under its capability directory carries its real id
(`openspec/specs/ge-cli/spec.md` → `id: ge.cli` — Revision 18) and
cites its own rows file-qualified: `[[ge.cli.c1]]`.

**Resolution algorithm** (for dotted ids — file ids routinely contain
namespace dots): exact file id first, then every dot split from the
LAST to the FIRST: `prefix` must be a known file id and the remainder must be a
row, the `model.state`/`model.transition` anchor, or `row.member` —
the row is the single segment right after the split, everything after
it is a member path (row ids are never dotted). Last-dot wins, so
`[[linter.frontmatter.has_id]]` resolves as file `linter.frontmatter`,
row `has_id`, while `[[specodelic.model.state]]` resolves as file
`specodelic`, anchor `model.state`.

Each reference field is a typed foreign key (`ref_kind_compatible`):

{{reference_typing}}

Notable consequences: a transition guard cites an `invariant` Constraint
or a State; a state's `emits` cites only `effect` Constraints;
`satisfies` is an outbound pointer to a contract published elsewhere
and is not a reachability edge; `observes` points from a consuming row
at an effect Constraint — a declared observable — and, like
`satisfies`, is not a reachability edge and joins no acyclic set
(mutual cross-file observation is well-formed).

<!-- topic: lifecycle -->
# lifecycle

The Model section declares the states a spec artifact moves through
and the transitions between them. The canonical pipeline lifecycle:

`draft → parsed → linted → compiled → model_checked → verified`

- `parse` requires valid frontmatter (`frontmatter_valid`,
  `id_matches_file`)
- `lint` is the join point of the linter checkers — it requires every
  owned checker to pass
- `compile` requires `coverage` and `law_requires_cases`
- `model_check` requires a complete Model section (`model_present`)
- `verify` requires `no_counterexample`, `properties_pass`, and
  every opted-in invariant claim verified — prose-only invariants stay
  explicitly unchecked and are never counted as verified. Verification
  is bounded model checking of the claims the spec opts into; it is
  not a substitute for the application's own test suite.
Every transition's `guard` must be non-null (`guard_required`) and may
cite an `invariant` Constraint or a State. Every state must appear as a `from`
or `to` in at least one transition (`every_state_used`), and every
transition's endpoints must be declared states
(`every_transition_valid`).

<!-- topic: lint-rules -->
# lint-rules

Lint findings are self-describing: each carries its rule id (e.g.
`linter.ears_syntax`) and a one-line semantics string, so the error
itself is the documentation. The catalog below is generated from the
same table the linter uses — it enumerates exactly the rule ids this
binary can emit.

Advisory findings (the `linter-observability`, `linter-content_advisories`
and `linter-packs` skew families) never gate: they ride the warnings
channel and the run exits 0. In `--json` output the same advisory text
appears twice by contract — once in the report payload (`data.warnings`,
the per-file machine report) and once in the envelope's top-level
`warnings` channel (the genesis envelope convention every command
follows). The duplication is the contract, not a bug: a consumer may read
either view, and neither is a projection of the other.

{{lint_rules}}
<!-- topic: dual-format -->
# dual-format

Where specodelic meets **OpenSpec**: this repo manages its engineering
change workflow in openspec (proposals → tasks → archive), and every
deployed capability spec is also a lint-clean specodelic file. One
markdown file, two parsers, requirement text authored once — while
change deltas stay plain openspec files with their layer beside them.

A **dual-format file** carries both grammars:

- Specodelic half: YAML frontmatter (a real `id` from the naming law,
  `kind: intent`, an EARS `statement`) plus the `## Constraints`,
  `## Model`, and `## Properties` tables.
- Openspec half: `## Purpose` and the single `## Requirements`
  section — written by openspec's own archive apply, never a
  hand-maintained mirror.

**Change deltas are plain (Revision 19).** A delta under
`openspec/changes/<id>/specs/<cap>/` carries the openspec grammar only
— `## ADDED/MODIFIED/REMOVED Requirements`, no frontmatter, no layer
tables, no mirror — and `openspec validate` is its gate. The
specodelic layer is carried by a sibling `layer.md` **sidecar**: a
real, lint-clean specodelic file whose id derives from the parent
directory plus a `.layer` suffix
(`specs/cap-a/layer.md` → `id: cap.a.layer`). The retired
`## Requirements` mirror needed two per-requirement linter rules
(`linter.requirement_drift`, `linter.dual_format_valid`'s pairing
arm) — retired with the mirror itself; plain deltas cannot carry the
shape they policed.

**Naming law** (Revision 18 + the Revision 19 sidecar arm):
`spec.md` derives its expected id from its PARENT DIRECTORY name —
`openspec/specs/ge-cli/spec.md` declares `id: ge.cli` (the `-` ⇔ `.`
mapping); `layer.md` derives the parent-directory id plus `.layer`.
There is no `id: spec`: every specodelic file carries its real id,
wiki-refs resolve corpus-wide, and two files claiming the same intent
id are refused on command paths (`duplicate_corpus_identity`).

**Enforcement**: a deployed capability spec under `openspec/specs/`
must be dual-format or CI fails; a change delta must be plain —
openspec validate (1.x) fails any delta carrying frontmatter-era
shapes (a mirror is "ignored", layer tables are "not carried").
Dual-format files trace to their own intent with the file's real id:
`traces_to: [[<file-id>]]` is the intended constraint → intent edge;
a sidecar traces the same way with its `<cap>.layer` id.

**Migration** (plain openspec capability spec → compliant, or plain
delta → the sidecar pair):

1. Capability spec: add the frontmatter (the real id derived by the
   naming law — `spec.md` under its capability directory → parent-dir
   name), `kind: intent`, one EARS `SHALL` statement condensing the
   requirements, then derive the tables: one `invariant` Constraint
   per MUST the requirements imply, a Model covering the scenarios,
   one unit Property deriving from each constraint (the coverage
   rule). The `## Requirements` section stays as openspec wrote it.
2. Change delta: leave the delta plain and run
   `spk migrate <delta>.md` — it creates the sibling `layer.md`
   sidecar with generated frontmatter (parent-dir id + `.layer`) and
   wired scaffold layers, byte-preserving the delta text.
3. Gates: `spk lint <file>` (or the sidecar pair),
   `openspec validate --all --strict` (1.x) — both must pass.

<!-- topic: packs -->
## Domain packs — first-class vocabulary extension (Revision 14)

A domain pack is a four-layer spec file with `kind: profile` frontmatter
whose manifest is exactly six per-facet closed tables: `## Sections`,
`## Kinds`, `## References`, `## Checkers`, `## Floors`, `## Requires`.
The manifest declares exactly what the pack introduces; the structural
rule is the append-only `pack_shape` lint finding. The corpus spec is
`packs.md`.

- **Discovery** is a corpus scan — every `kind: profile` file in the
  workspace is a candidate pack (anchored at the git toplevel, so a
  subdirectory lint still finds workspace packs). No config file, no
  registry outside the corpus.
- **Opt-in is advisory-first, triggered by vocabulary use**: a file
  using vocabulary a discovered pack declares gets that pack's checkers
  run for it (per-pack attribution, longest-prefix matching). An
  explicit `uses` column (set-valued, targets the pack's frontmatter id)
  upgrades to declared enablement and enables pinning/skew checks.
  Declared vocabulary used with no pack discovered or declared is a
  labeled failure finding naming the candidate pack and both
  remediations.
- **Lifecycle**: the pack's Model carries `draft` → `published` →
  `deprecated`; `pack_shape` must pass in every state; draft packs'
  findings name the draft status; deprecated packs stay advisory with
  the deprecation named. The pack-authored `## Requires` table pins the
  base format revision (and pack deps); skew against the workspace
  corpus revision is a warnings-channel advisory, never silent, never
  failing.
- **Self-exemption**: a pack file is never a consumer — its own manifest
  rows trigger no checkers and produce no orphan findings.
- **Base closed sets freeze by policy** from Revision 14 on: pack
  vocabulary is pack-qualified (`bioimage.tolerance`), never global —
  two packs claiming the same mechanism is legitimate; collision exists
  only at vocabulary level.

<!-- topic: conform -->
# conform

`spk conform <file> --oracle <corpus.jsonl>` evaluates an EXTERNAL
oracle's recorded traces against a spec — the compiled Model's declared
transition relation and the executable claims cited by its guards. It
is READ-ONLY: conform classifies, it never generates, never writes
artifacts, and never advances the lifecycle. The command-path input
gate applies: the file must be lint-clean with current compiled
artifacts (conform never re-compiles), and the scenario corpus must
fully parse — a refused invocation emits ZERO verdict records.

## The oracle corpus — JSONL schema

One JSON object per line, each `{id, setup?, trace}`; unknown fields
are refused, never silently ignored (`deny_unknown_fields` — the
refusal names the offending field and line, e.g. a misspelled
`observes` comes back as "unknown field `observes`, expected `action`
or `observations`"). Missing `id` and duplicate ids are refused too
(the report is keyed by scenario id).

```json
{"id": "confirm-happy", "setup": {"state": "held"},
 "trace": [{"action": "confirm", "observations": {"status": "confirmed"}}]}
```

- `id` — unique across the corpus.
- `setup` — opaque EXCEPT its `state` entry: the value must name a
  declared Model state — the initial state anchoring the trace to the
  States list. No `setup`, or a `state` value no declared Model state
  declares, leaves no Model element anchoring the trace →
  `underspecified` (the no-anchor reason). Every other `setup` key is
  a free-variable name, opaque to conform.
- `trace` — the ordered steps, each `{action, observations?}`:
  - `action` — a declared transition id/name; matching is string
    identity after trimming (mechanical, never semantic).
  - `observations` — a MAP of free-variable name → declared state or
    effect id; each value is a string or an array of strings. The
    field is deliberately named `observations` — never `observes` —
    to avoid colliding with the format's typed reference field of the
    same name (design D3 of add-conform).

## The verdict taxonomy — closed values with decision rules

Every trace receives exactly one verdict (totality); the values are
never coerced into a binary pass/fail. Rules, in evaluation order per
step:

| Verdict | Decision rule |
|---------|---------------|
| `forbidden` | Positive contradiction: a declared transition exercised from a state it is not declared from, or a state observation naming a state other than the transition's declared target — the compiled Model forbids the step/outcome (`contradiction_forbidden_any_mode`, in ANY invocation mode). Also absence of coverage when `--closed-world` was declared (`closed_world_forbidden_recorded`). |
| `underspecified` | No declared Model element or claim covers the trace: an undeclared action, an observation naming no declared state or effect, or no/undeclared initial state. Open world by default (`uncovered_trace_never_forbidden`) — absence of coverage is never forbidden without the explicit `--closed-world` declaration. |
| `unsupported` | A covering claim's evaluator kind exists in the format but has no emitter in this run (`**py:**`/`**ts:**`) — the reason names the kind (`unsupported_evaluator_kind`). |
| `unknown` | A covering claim's expr is prose — not interpretable by this run; prose never implies a permitted/forbidden judgment (`prose_claim_not_interpretable`, naming the claim). |
| `permitted` | The walk explains the trace through declared transitions AND every covering claim is executable (`**rust:**` fragment, `**kernel:**` expression, or a pure citation expression like `[[a]] ∧ [[b]]`) with its guard enabled each step. An empty trace from a declared state is explainable: `permitted` with no steps. |
| `agree` | Structural-only mode ONLY (`--structural-only`): the step sequence conforms to the declared transition relation while a covering guard's expr is prose — the reason STILL names the uninterpretable guard (`structural_agree_prose_guard_unchecked`), so the record never claims the prose invariant was checked. Default mode is unchanged: prose guards stay `unknown`. |

Order matters: the first prose or unsupported covering claim decides —
a trace covered by BOTH a prose claim and an executable claim is
`unknown` (or `agree` under `--structural-only`), never `permitted`.

## `permitted` requires executable claims

Out of the box, a fully prose spec can never yield `permitted`: every
guard's cited invariant is prose, so every fully-covered trace is
`unknown` and the run validates only Model-relation explainability.
The path to `permitted` opts each cited invariant into an executable
evaluator — a `**rust:**` fragment, a `**kernel:**` expression, or a
pure citation expression resolved by the citation algebra. That is a
cross-feature interaction (conform × kernel markers × citation
algebra): citation-expr constraints are NOT "just prose with links" —
they are executable. `**py:**`/`**ts:**` do not count: no emitter
exists in this run, so a covering claim of those kinds yields
`unsupported`.

## No `emits` column → non-target observations are `underspecified`

A Model without an `emits` column declares no effects, so an
observation value that is not the exercised transition's target state
names no declared state or effect → `underspecified`. Declaring
`emits` on states (citing `effect` constraints — topic `kinds`) is
what makes non-target observations coverable.

## The kernel grammar (folded summary)

A `**kernel:**` marker opts a claim into the min-expr kernel — the
closed, decidable bounded logic over acset instances I(k):

```text
expr    := unary ('∧' unary)*
unary   := '¬' unary | primary
primary := '∀' var '∈' Object ':' expr
         | '∃' var '∈' Object ':' expr
         | '(' expr ')'
         | 'resolves(m)' | 'unique(m)' | 'acyclic(m)'
         | 'reachable(a, b, m)'
         | term ('==' | '<' | '<=' | '>' | '>=') term
term    := '|' Object '|' | Int | '⊥' | var | Id | var.morphism
```

Quantifier objects are the schema's objects (`Constraint`, `Intent`,
`Property`, `State`, `Transition`); anything outside the closed set is
refused with `kernel_grammar_closed`, naming the offending token and
the full closed atomic set. Every atomic names its proven grounding
(graph traversal, acset traversal, model_check bounded evaluation),
so evaluation is total over finite instances and `unknown` never
coerces to pass.

An id literal is resolved against the evaluation corpus: it must name
a declared id (Intent ids are the file ids; row ids are file-qualified
— `file.row`). A literal that resolves to no declared id — an
unqualified `both_go`, or a typo'd `file.both_gooo` — cannot be
discharged: it evaluates `unknown` with a labeled reason naming the
literal, never a vacuous `verified` or `counterexample`. The same
rule applies to `reachable`'s target id.

## Shared fragment definitions (`## Fragments`, folded summary)

A spec file may carry an optional `## Fragments` section of named
shared definitions — `def <name>:` followed by a fenced rust body.
Any fragment cell in the same file references a helper with the `@name`
token, and compile inlines each referenced body at every use site as a
`({ <items> <name> })` block expression: per-row blocks stay
self-contained (the inline-not-shared-module decision of record — no
artifact-layout change for any consumer), and the rewrite is valid
identically for predicate assertions and ModelIR invariant fragments.

The section is opaque prose to the linter — no frontmatter, tables, or
typed references, no gating rule disturbed. Compile is stricter, all
labeled at `fragment_extraction`: a malformed or duplicate `def` line;
a helper name colliding with a generated symbol (`spec_gen`,
`todo_predicate`, a block fn, or the `v0`, `v1`, … strategy-binding
namespace — never a silent shadow); a helper body carrying a
`fragment_hygiene` banned token (helpers inherit the fragment token ban
verbatim, imprecision included); an `@name` no `def` defines; and
mutually referencing defs (a cycle — inlining terminates by
construction). A def reachable from no fragment cell is a dead helper:
compile succeeds and the warning rides the warnings channel. A file
without the section compiles byte-identically (pure widening).

<!-- topic: oracle-records -->
# oracle-records

The `conform --oracle` corpus is JSONL: one JSON object per line, never a
wrapper array. Each line is one scenario record:

    {"id": "confirm-happy", "setup": {"state": "held"},
     "trace": [{"action": "confirm", "observations": {"status": "confirmed"}}]}

Record fields, required vs optional:

- `id` — REQUIRED, and unique across the corpus. It keys the verdict
  record and the deterministic report order (records are sorted by
  scenario id). A line missing `id`, or repeating one already seen, is
  refused at `corpus_parse` with the line number; evidence is never
  silently overwritten.
- `setup` — OPTIONAL object, default `{}`. Only its `state` entry is
  interpreted: the value must name a declared Model `### States` entry,
  and that state anchors the trace before its first step. Every other
  key is a free-variable name, opaque to conform. No `setup`, or a
  `state` the Model does not declare, leaves no anchor: in the default
  open-world mode it is `underspecified`; only under the explicitly
  declared `--closed-world` mode is it `forbidden`
  (`closed_world_forbidden_recorded`) — see topic `verdict-taxonomy`.
- `trace` — REQUIRED, an ordered array of steps. Order is the executed
  order; conform never reorders or infers a step. An empty array is
  legal: a zero-step trace from a declared state is explainable.
- `expect` — OPTIONAL, closed set `{forbidden}` (gh-18 item 7): the
  oracle's declared expectation for its own trace. `expect: forbidden`
  marks an intentional negative probe — a trace the Model is supposed to
  refuse. A matching `forbidden` verdict is agreement-tier
  (`expectation_met: true`, counted in `agreement_counts`, never a hard
  violation); a mismatch keeps the mechanical verdict and prepends the
  distinct `expectation_unmet` reason marker. Any other spelling is a
  `corpus_parse` refusal, never a silent "no expectation".

Each step is `{action, observations?}`:

- `action` — REQUIRED string, matched to a declared transition id/name
  by trimmed string identity, never semantically.
- `observations` — OPTIONAL object, default `{}`. Keys are free-variable
  names (opaque to conform); each value is a string or an array of
  strings naming a declared state or a declared effect. The field is
  deliberately named `observations` — never `observes` — to avoid
  colliding with the format's typed reference field of the same name
  (design D3).

Both the record and the step deserialize with `deny_unknown_fields`: a
typo is a refused corpus, never an ignored field — a misspelled
`observes` comes back as "unknown field `observes`, expected `action`
or `observations`", naming the offending field and line. Blank lines are
skipped; a completely empty corpus is valid and yields a report with
zero records and the evidence_scope intact.

Real records used by the engine tests (topic `verdict-taxonomy` names
their verdicts):

    {"id": "confirm-happy", "setup": {"state": "held"}, "trace": [{"action": "confirm", "observations": {"status": "confirmed"}}]}
    {"id": "wrong-state-reopen", "setup": {"state": "held"}, "trace": [{"action": "reopen"}]}
    {"id": "missing-expire", "setup": {"state": "held"}, "trace": [{"action": "expire"}]}
    {"id": "expected-deny-confirm", "setup": {"state": "confirmed"}, "trace": [{"action": "confirm"}], "expect": "forbidden"}

The first is covered by both the prose `audited` invariant and the
executable `locked` one (topic `claim-executable`); the second exercises
`reopen` from a state it is not declared from; the third names an action
no transition declares. The fourth exercises `confirm` (declared
`held → confirmed`) from `confirmed`, so the Model forbids the step and
the matching `expect: forbidden` records agreement-tier
`expectation_met: true` — an intentional negative probe, never a hard
violation.

<!-- topic: verdict-taxonomy -->
# verdict-taxonomy

Every oracle trace receives exactly one verdict from a closed set —
totality is enforced, never coerced into a binary pass/fail. The default
taxonomy is five values; a sixth exists only under the explicit
`--structural-only` mode.

- `permitted` — the walk explains the trace through declared transitions
  AND every covering claim is executable with its guard enabled on each
  step. An empty trace from a declared state is `permitted`.
- `forbidden` — positive contradiction (`contradiction_forbidden_any_mode`,
  in ANY invocation mode): a declared transition exercised from a state
  it is not declared from, or a state observation naming a state other
  than the transition's declared target. The reason names the
  contradicted executable claim(s). Under the explicitly declared
  `--closed-world` mode only, absence of coverage is also `forbidden`
  (`closed_world_forbidden_recorded`).
- `underspecified` — no declared Model element or claim covers the
  trace: an undeclared action, an observation naming no declared state
  or effect, or no/undeclared `setup.state`. In the default open-world
  mode this is never `forbidden` (`uncovered_trace_never_forbidden`).
- `unknown` — a claim covers the trace but is not interpretable by this
  run: its expr is prose. Prose-dominated traces classify here — the
  reason is `prose_claim_not_interpretable` and names the claim; the
  record is advisory-tier (`advisory: true`), counted only in
  `advisory_counts`, never in `verdict_counts`, and prose never implies
  `permitted` or `forbidden`.
- `unsupported` — the covering claim's evaluator kind exists in the
  format but has no emitter in this run (`**py:**`/`**ts:**`); the
  reason is `unsupported_evaluator_kind` and names the kind.
- `agree` — `--structural-only` ONLY: the step sequence conforms to the
  declared transition relation while a covering guard's expr is prose.
  The reason is `structural_agree_prose_guard_unchecked` and still names
  the uninterpreted guard, so the record never claims the prose
  invariant was checked. The default mode keeps such traces `unknown`.

Evaluation order matters: contradictions are decided during the walk;
then the first covering claim that is unsupported or prose decides — a
trace covered by BOTH a prose claim and an executable claim is `unknown`
(or `agree` under `--structural-only`), never `permitted`.

Every verdict record carries `scenario_id`, `verdict`, `reason`,
`evaluated_claim_ids`, `closed_world`, and `advisory`; the report adds
`report_schema_version`, the fixed `evidence_scope`, `scope_sha256`,
`verdict_counts`, and `advisory_counts` (plus `agreement_counts` for
met expectations). A prose-only `unknown` is advisory-tier —
`advisory: true` — and is counted only in `advisory_counts`, never in
`verdict_counts`.

Exit status follows the hard `verdict_counts`: any `forbidden` or
`unsupported` yields exit 1; `permitted`, `unknown`, `underspecified`,
and `agree` alone yield exit 0 — advisory-tier coverage gaps stay
visible, never fatal. A declared expectation is its own tier: an unmet
`expect: forbidden` rides the hard forbidden count and exits 1 even
when the mechanical verdict is `permitted` or an advisory `unknown`; a
met expectation is agreement-tier (`expectation_met: true`) and never
gates.

Real classifications from the engine fixture corpus:

| record `id` | verdict | reason rule |
|-------------|---------|-------------|
| `reopen-happy` | `permitted` | executable `locked` claim; the walk explains the step |
| `wrong-state-reopen` | `forbidden` | `contradiction_forbidden_any_mode` |
| `missing-expire` | `underspecified` | `uncovered_trace_never_forbidden` |
| `confirm-happy` | `unknown` | `prose_claim_not_interpretable` (`audited`) |
| `escalate-happy` | `unsupported` | `unsupported_evaluator_kind` (`py`) |

<!-- topic: claim-executable -->
# claim-executable

The permitted-requires-executable-claims rule: `permitted` is reachable
only when every claim covering the trace has an executable claim record.
The rule ids are the ones the engine and its specs already use:
`prose_never_checked` (the conform invariant — verdicts derive only from
structural Model facts and executable claims), `required_claims_classified`
(model_check's required/unchecked partition, reused rather than forked),
and `required_claims_govern_acceptance` (verify's acceptance rule: a
required claim must be verified before the file can become `verified`).

Executable evaluator kinds — the required set:

- `**rust:**` invariant fragment.
- `**kernel:**` expression (the bounded min-expr kernel).
- A pure citation expression, `[[a]] ∧ [[b]]`, resolved by the citation
  algebra: citation-expr constraints are executable, not "prose with
  links".

Not executable:

- Prose (no marker): classified `unchecked`, never required, never
  implying a judgment. Remediation: make the claim interpretable —
  rewrite the expr as a `**rust:**`, `**kernel:**`, or citation
  expression — or accept that covering traces stay `unknown`.
- `**py:**`/`**ts:**` fragments: grammar-valid, but no emitter exists in
  this run. Remediation: use `**rust:**`/`**kernel:**`/citation now, or
  wait for the labeled emitter follow-up. A covering claim of either kind
  yields `unsupported`, never `permitted`.

When the rule fires: after the walk has explained the trace, the first
prose or unsupported covering claim decides the record. A prose claim
yields `unknown` with `prose_claim_not_interpretable` (or `agree` with
`structural_agree_prose_guard_unchecked` under `--structural-only`); a
`py`/`ts` claim yields `unsupported` with `unsupported_evaluator_kind`.
A trace covered by BOTH a prose claim and an executable claim is
`unknown`/`agree`, never `permitted`. A contradiction is separate but
also executable-claim bound: `forbidden` in any mode
(`contradiction_forbidden_any_mode`), naming the contradicted executable
claim.

Consequence: out of the box, a fully prose spec can never yield
`permitted` — every guard cites a prose invariant, so every fully
covered trace is `unknown` and a conform run validates only
Model-relation explainability. The record's `evaluated_claim_ids` names
the claims actually evaluated, so a `permitted` record is auditable back
to executable claim records.

From the engine fixture corpus: `reopen-happy` is `permitted` because its
covering claim `locked` is a `**rust:**` fragment; `confirm-happy` is
`unknown` because its covering claim `audited` is prose; `escalate-happy`
is `unsupported` because its covering claim `portable` is `**py:**`.

<!-- topic: provenance -->
# provenance

`spk provenance <change-dir>` audits how a change's rows are grounded in
the human's stated intent. Model-free and read-only: it reads only the
change directory, the deployed corpus (`openspec/specs/`) and
`openspec/decisions/`; it never calls a language model or network service
and never writes a file.

The input is the `## Intent` section of the change's `proposal.md`: one
or more paragraphs readable cold (no forward references, no leftover
phrases like "as above"), optionally followed by a `### Provenance`
table with exactly the columns `row`, `basis`, `ref`:

    | row        | basis   | ref                                  |
    |------------|---------|--------------------------------------|
    | [[locked]] | stated  | "the lock must be re-entrant"        |
    | [[audited]]| derived | [[audit-trail]]                      |

The three grades of `basis`:

- `stated` — the `ref` is a verbatim quote of the Intent paragraphs
  (matched after whitespace normalization: every whitespace run
  collapsed to one space, both sides trimmed; a quote split over a line
  break still matches).
- `derived` — the `ref` is a `[[link]]` resolving to a row in the
  deployed corpus, or a repository-relative path to an existing file
  under `openspec/decisions/`. Never a row the change itself defines —
  citing your own rows is self-derivation.
- `assumed` — unlisted. Every constraint, property, state and transition
  row with no Provenance row is implicitly assumed; the human's review
  list is exactly these rows.

The checks (findings, each with a `provenance.*` rule id):

- `provenance.table_shape` — table shape: columns exactly `row`/`basis`/
  `ref`, one `[[id]]` link per `row` cell, no row twice, `basis` in the
  closed set.
- `provenance.row_unknown` — every `row` link names a row defined in a
  layer file under the change's own `specs/`.
- `provenance.quote_not_verbatim` — `stated` refs quote the intent
  verbatim (after whitespace normalization).
- `provenance.ref_unresolved` — `derived` refs resolve (deployed row or
  decision record).
- `provenance.self_derived` — no `derived` ref names a row the change's
  own layer files define, including a deployed row the change redefines.
- `provenance.intent_not_stated` — every change layer's intent row (the
  frontmatter `id`) is listed with basis `stated`.

Advisories (never affect the exit code):

- `provenance.assumed` — one per layer file listing its assumed row ids;
  the report includes per-layer counts of stated, derived and assumed.
- `provenance.unresolved_reference` — cold-read advisory: the Intent
  paragraphs or a layer's intent `statement` contain a whole-word,
  case-insensitive reference from the closed list `this`, `these`,
  `those`, `the above`, `as above`, `aforementioned`, `same as`,
  `option <n>`.

Exit contract (standard envelope):

- `0` — no findings; advisories are allowed.
- `1` — any `provenance.*` finding exists; the envelope lists it with
  its rule id.
- `2` — refusal: change directory or `proposal.md` missing, or the
  Provenance table unparseable; labeled error, remediation hint, no
  partial findings.

A change with no `## Intent` section is out of scope: the command
reports that no intent was found and exits 0 with zero findings.
