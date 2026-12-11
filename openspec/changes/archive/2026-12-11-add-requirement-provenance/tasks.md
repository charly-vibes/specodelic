# Tasks: add-requirement-provenance

Each task names its layer row (`requirement.provenance.layer.*`) and runs as
one red → green → refactor cycle; refactors land as separate commits.
Sections 1–6 map to the bd slices `specodelic-9g04.1`–`.7` (epic
`specodelic-9g04`); task 6.4 is `.7`. The red gate and Meter for every slice
is `cargo test --test provenance` (`tests/provenance.rs`).

## 0. Fixtures

- [ ] 0.1 `tests/fixtures/provenance/` (built incrementally: each slice adds
      the fixtures its own RED test needs): one clean change directory
      (`proposal.md` with an Intent section and a Provenance table, one
      `specs/<cap>/layer.md` whose intent row is stated, one row derived from
      a deployed corpus row, one from a decision record, two rows unlisted),
      plus one mutant per finding (extra column, bad basis, duplicate row,
      unknown row, paraphrased quote, unresolvable ref, self-derived ref,
      derived intent row, malformed table) and one with "as above" in the
      Intent paragraph.

## 1. Parse or refuse — `intent_section_parseable`, `refusal_effect`

- [ ] 1.1 RED: the malformed-table mutant expects exit 2, a labeled error
      naming the line, a remediation hint and zero findings; a missing
      `proposal.md` exits 2. The verb doesn't exist yet, so this fails.
- [ ] 1.2 GREEN: `src/provenance.rs` section parser plus the `provenance`
      subcommand, emitting through the envelope.
- [ ] 1.3 RED→GREEN: a proposal without `## Intent` exits 0 with "no intent
      found" and zero findings; the shape mutants each give
      `provenance.table_shape`.

## 2. References — `refs_resolve`, `derived_from_corpus`, `no_self_derivation`

- [ ] 2.1 RED: unknown row gives `provenance.row_unknown`; unresolvable
      derived ref gives `provenance.ref_unresolved`; a ref to a row the change
      defines (including a redefined deployed row) gives
      `provenance.self_derived`; a deployed row link and an
      `openspec/decisions/` path both pass.
- [ ] 2.2 GREEN: resolve through the existing lint reference resolver over
      `openspec/specs/` and the change's `specs/*/layer.md`.
- [ ] 2.3 REFACTOR: if 2.2 needed a new resolver entry point, share it with
      `spk lint` (separate commit).

## 3. Stated quotes and intent rows — `stated_quotes_intent`, `intent_rows_stated`

- [ ] 3.1 RED: a quote split across a line break passes; a paraphrase gives
      `provenance.quote_not_verbatim`; a layer whose intent row is missing or
      derived gives `provenance.intent_not_stated`.
- [ ] 3.2 GREEN.

## 4. Advisories — `assumed_listed`, `cold_read_advisory`

- [ ] 4.1 RED: the clean fixture gives one `provenance.assumed` advisory
      listing exactly the two unlisted rows, counts stated/derived/assumed,
      exit 0; a fully listed layer gives no advisory; "as above" in the
      Intent gives `provenance.unresolved_reference`, exit unchanged.
- [ ] 4.2 GREEN.

## 5. Read-only and exit contract — `read_only_model_free`, `finding_effect`

- [ ] 5.1 RED: results are identical with `HOME` set to an empty temp dir and
      no file is created or modified; one finding gives exit 1 with its
      `provenance.*` rule id; the explain-topic docs check requires a
      `provenance` topic.
- [ ] 5.2 GREEN: `spk explain provenance` documents the Intent section, the
      three grades, the checks and the exit contract.

## 6. Dogfood and gates

- [ ] 6.1 `spk provenance openspec/changes/add-requirement-provenance` exits
      0 on this change's own proposal. Expected advisory: the assumed list
      holds `finding_effect`, `refusal_effect` and every property, state and
      transition. Record the run id.
- [ ] 6.2 Author one `.espectacular/requirement-provenance/<scenario-slug>.toml`
      contract per scenario, bound to the test that pins it;
      `ah check --changes add-requirement-provenance` reports zero `no-toml`
      findings.
- [ ] 6.3 `just ci` green; `spk lint` on the change is clean apart from the
      observability advisories; `openspec validate --strict` passes.
- [ ] 6.4 `just archive-change id=add-requirement-provenance`.
