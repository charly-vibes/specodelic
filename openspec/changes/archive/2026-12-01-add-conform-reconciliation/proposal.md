# Change: Add conform reconciliation — reconciling binding on-sets against oracle records

## Why

Revision 23 gave every `#### Scenario:` heading a structured claim: the
`### Scenario bindings` table, whose `on` cell declares which Transitions
the scenario exercises. Separately, `spk conform` evaluates EXTERNAL
oracle traces (`ScenarioTrace` records in JSONL) against a compiled
Model. Today the two ledgers never meet: a binding can claim an on-set
the oracle never touches, and an oracle can exercise transitions the
binding's claim omits — a silent divergence between claim and evidence.
This change reconciles the two LEDGERS as an advisory lint pass (ticket
specodelic-vkxv): evidence, not prose similarity, is the drift detector.

**Anti-goal (pinned):** no prose-similarity checking between scenario
text and bindings — drift is detected via evidence, not NLP.

## What Changes

- **New advisory checker capability** `linter-scenario_reconciliation`
  (lands through this change's delta + companion archive), with three
  rules, all on the warnings channel (exit 0, never `issues`):
  - `scenario_reconciliation_orphan_record`: a record whose `id`
    matches no declared `#### Scenario:` slug corpus-wide. The join is
    PINNED to exact string equality (spec-audit GAP-1): never fuzzy,
    prefix, suffix, or case-insensitive — a near-miss id is named as an
    orphan, never silently matched (join-by-convention, not silence).
  - `scenario_reconciliation_missing_binding`: a slug with records but
    no binding row in its owning file — evidence exists, claim missing;
    the finding names both ledgers (the record and the file's table).
  - `scenario_reconciliation_divergence`: the record's exercised
    transitions are not a subset of its binding row's `on` set — the
    finding names the scenario, the binding row id, AND the conform
    record.
- **Records input**: `spk lint --conform-records <jsonl>` consumes the
  SAME JSONL shape `spk conform --oracle` eats, through conform's own
  `parse_corpus` (one parser, never a second). The flag is OPTIONAL:
  absent → the checker is SKIPPED entirely (no records ⇒ no findings,
  never fabricated — pinned acceptance). A records file that fails to
  read or parse is a labeled invocation refusal (exit 2) before
  anything is linted.
- **Engine**: a corpus-level pass in `src/lint/rules.rs`
  (`lint_scenario_reconciliation`) wired into the lint corpus pass in
  `src/lint/mod.rs` via an explicit records seam
  (`lint_corpus_records`); the CLI arm feeds it through a process-local
  carrier (`lint::set_conform_records`), because `cmd_lint`'s envelope
  signature is owned by concurrently-in-flight work. `RULE_TABLE` grows
  the three one-line semantics.
- **Scope discipline**: a trace touching an UNDECLARED transition is
  already conform's own indictment — this checker never re-reports
  conform's verdicts; it compares ledgers only.

## Impact

- Specs: new `openspec/specs/linter-scenario_reconciliation/spec.md`
  (via this change's delta + `just archive-change` companion). No
  delta to `linter-scenario_bindings` — ticket pxjn's change owns that
  capability; this checker composes with it (the unbound hint speaks
  for slugs without rows in the claims ledger; the missing-binding
  advisory speaks only when records supply evidence).
- Code: `src/lint/rules.rs` (the reconciliation pass),
  `src/lint/mod.rs` (carrier + seam + dispatch + RULE_TABLE),
  `src/main.rs` (the `--conform-records` flag on the lint subcommand
  and its labeled-refusal plumbing). `src/conform.rs` needs NO edit —
  `parse_corpus`/`ScenarioTrace` were already pub.
- Confidence-tier pairing (documented, NO code coupling): a clean
  reconciliation on a `status=confirmed` binding is the scenario
  card's top confidence tier — ticket specodelic-a950 computes its
  tier from the records directly; this checker only supplies the
  advisory enforcement.
