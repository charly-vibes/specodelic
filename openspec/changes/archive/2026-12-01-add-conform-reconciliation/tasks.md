# Tasks: add-conform-reconciliation

## 1. Red — failing tests first

- [x] 1.1 Divergence test: a record exercising `t2` while its binding
      row's `on` cell cites only `t1` fires exactly one
      `scenario_reconciliation_divergence` advisory naming the
      scenario, the binding row id, AND the conform record.
- [x] 1.2 Clean test: evidence ⊆ on-set (and an empty trace) produces
      zero reconciliation findings.
- [x] 1.3 Orphan test: a record whose id equals no declared slug fires
      exactly one `scenario_reconciliation_orphan_record` advisory
      naming the id; no other reconciliation rule speaks for it.
- [x] 1.4 Exact-match test: prefix (`on`), suffix (`ones`), and case
      (`One`) near-misses are all orphans — never fuzzy-matched into
      the declared slug.
- [x] 1.5 Corpus-join test: a record joins the file that DECLARES its
      slug, whatever else was linted alongside it; a slug with records
      but no binding row fires `scenario_reconciliation_missing_binding`
      attributed to the owning file and naming both ledgers.
- [x] 1.6 Skip test: no records ⇒ zero reconciliation findings through
      `lint_corpus` (the carrier defaults to absent) and through
      `lint_corpus_records(…, None)` — while the same corpus WITH
      records fires, proving absence of records is the only silence.
- [x] 1.7 Channel test: all three rules fire on the warnings channel
      only; no `linter.scenario_reconciliation_*` finding ever lands in
      `issues`; `failures()` stays 0.

## 2. Green — implementation

- [x] 2.1 `src/lint/rules.rs`: `lint_scenario_reconciliation` (the
      corpus-level pass), `exercised_transitions` (distinct trimmed
      actions), `RECORDS_LEDGER` (the orphans' findings ledger).
- [x] 2.2 `src/lint/mod.rs`: the process-local records carrier
      (`set_conform_records`/`clear_conform_records`), the explicit
      `lint_corpus_records` seam behind `lint_corpus`, dispatch after
      the advisory passes, three `RULE_TABLE` semantics, the catalog
      fixture exemption, and the `tests::scenario_reconciliation`
      module registration.
- [x] 2.3 `src/main.rs`: the optional `--conform-records <jsonl>` flag
      on the lint subcommand; `cmd_lint_conform_records` reads and
      parses through conform's `parse_corpus` (labeled exit-2 refusal
      on unreadable / non-UTF-8 / malformed records), installs the
      records for the one lint run, delegates to `cmd_lint`, clears.
- [x] 2.4 No `src/conform.rs` edit needed: `parse_corpus` and
      `ScenarioTrace` were already pub and are reused verbatim.

## 3. Format delta (this change)

- [x] 3.1 `specs/linter-scenario_reconciliation/spec.md`: the NEW
      checker capability's requirements — exact join, divergence,
      missing binding, skip-when-absent, advisory channel — each with
      WHEN/THEN scenarios.
- [x] 3.2 `specs/linter-scenario_reconciliation/layer.md`: the layer
      sidecar (constraints, model, deriving properties) per the
      add-delta-layer-sidecar shape.

## 4. Gates (orchestrator runs)

- [ ] 4.1 `just test-smart` green on the affected set.
- [ ] 4.2 `just lint-specs` clean.
- [ ] 4.3 `just ci` green (fmt, clippy `-D warnings`, tests, release build).
- [ ] 4.4 `openspec validate --strict` on the change.
- [ ] 4.5 Archive via the companion recipe, then `just lint-specs`
      again over the deployed checker file.
