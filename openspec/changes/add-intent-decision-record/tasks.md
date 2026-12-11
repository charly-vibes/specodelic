# Tasks: add-intent-decision-record

Each task names its layer row (`intent.record.layer.*`) and runs as one
red → green → refactor cycle; refactors land as separate commits.

## 0. Fixtures (shared by every cycle)

- [ ] 0.1 `tests/fixtures/intent/records/`: one clean change directory
      (`decisions.md` plus one `specs/<cap>/layer.md` whose intent row and one
      constraint are grounded), plus one mutant per finding rule (extra field,
      extra table, bad vocabulary value, malformed pointer, malformed frame
      hash, edited phrase, paraphrased quote, inflated grade, unframed
      selection, missing end state, dangling grounds link, unrooted layer,
      malformed table) and one advisory fixture (constraint grounded only by
      `assumed` rows; a row reading "do option 2 as above").

## 1. Parse or refuse — `record_parseable`, `refusal_effect`

- [ ] 1.1 RED: `spk intent check` on the malformed-table mutant expects exit 2,
      a labeled error naming the line, a remediation hint and zero findings.
      A cell containing an escaped `\|` is refused the same way (#21). The
      verb doesn't exist yet, so this fails.
- [ ] 1.2 GREEN: `src/intent.rs` record parser plus the `intent` subcommand
      in `src/commands/`, emitting through the envelope.
- [ ] 1.3 RED→GREEN: a change with no `decisions.md` exits 0 with "no decision
      record found" and zero findings.

## 2. Shape and vocabulary — `shape_closed`

- [ ] 2.1 RED: the extra-field, extra-table, bad-vocabulary, malformed-pointer
      and malformed-frame-hash mutants each expect one `intent.record_shape`
      finding naming the field and value.
- [ ] 2.2 GREEN: closed field, column, table and vocabulary sets as constants
      (single source, reused by `spk explain intent`).

## 3. Phrase hash and fidelity label — `hash_integrity`, `fidelity_not_claimed`, `read_only_model_free`

- [ ] 3.1 RED: a property test generates arbitrary text with whitespace runs
      and newlines; the normalized cell verifies offline, and any
      single-character edit gives `intent.said_hash`.
- [ ] 3.2 RED: the clean record reports every decision's transcript fidelity
      as `not_checked`, with no verified label; results are identical with
      `HOME` set to an empty temp dir, and no file is created or modified.
- [ ] 3.3 GREEN: `normalize` plus SHA-256; no session-store access anywhere.

## 4. Verbatim quotes — `quotes_verbatim`

- [ ] 4.1 RED: the paraphrased-quote mutant gives `intent.quote_not_verbatim`
      naming the row and source; `source: none` with `quote: none` gives no
      finding; a `decision:<path>` quote is checked against the file's bytes.
- [ ] 4.2 GREEN.

## 5. Grade derivation — `grade_not_inflated`, `selection_framed`

- [ ] 5.1 RED: a table-driven test over (source, chosen, edits, assent) →
      derived grade, covering the four spec scenarios:
      - an uncontested recommendation derives `assumed`, and claiming
        `ratified` gives `intent.grade_inflated` naming both grades;
      - engaged edits derive `ratified`;
      - an unchosen option derives `assumed`;
      - under-claiming is silent.
- [ ] 5.2 RED: a non-stated assent with zero or two chosen rows gives
      `intent.selection_unframed`.
- [ ] 5.3 GREEN.

## 6. Slots and reference advisory — `slots_present`, `reference_advisory`

- [ ] 6.1 RED: a file with no end_state row gives `intent.slot_missing`
      naming the file; an empty decision gives `intent.slot_missing` naming
      the decision; a row reading "do option 2 as above" gives an advisory
      with tokens `option 2` and `as above`, and the exit code is unchanged.
- [ ] 6.2 GREEN.

## 7. Grounding — `grounds_resolve`, `intent_rooted`, `assumption_surface`

- [ ] 7.1 RED: the dangling-link mutant gives `intent.grounds_dangling`
      naming the row and link; a link to a deployed corpus row and a link to
      the change's own layer row both resolve; `grounds: none` is silent.
- [ ] 7.2 RED: the unrooted-layer mutant gives `intent.intent_unrooted`
      naming the layer file and intent id; a change with no layer files gives
      no such finding.
- [ ] 7.3 RED: a constraint grounded only by `assumed`-deriving rows gives an
      `intent.rests_on_assumption` advisory naming the constraint and the
      grounding rows, exit code unchanged; adding one `stated` grounding row
      silences it. The derived grade is used, never the claimed grade.
- [ ] 7.4 GREEN: resolve links through the existing lint reference resolver
      over `openspec/specs/` plus the change's `specs/*/layer.md`.
- [ ] 7.5 REFACTOR: if 7.4 needed a new entry point into the resolver,
      extract it so `spk lint` and `spk intent check` share it (separate
      commit).

## 8. Exit contract and docs — `finding_effect`

- [ ] 8.1 RED: one finding gives exit 1 with the `intent.*` rule id in the
      envelope; the explain-topic docs check requires an `intent` topic.
- [ ] 8.2 GREEN: `spk explain intent` documents the record format, the
      grades, the engagement rule, grounding, the `not_checked` label and the
      exit contract.

## 9. Dogfood and gates

- [ ] 9.1 `spk intent check openspec/changes/add-intent-decision-record`
      exits 0 on this change's own `decisions.md` (its `grounds` cells were
      filled when the plan was revised: d1.p1 and d1.e1 root
      `[[intent.record.layer]]`). The expected advisories are
      `intent.rests_on_assumption` for `assumption_surface` (grounded only by
      d6.a2). Record the run id.
- [ ] 9.2 Author one `.espectacular/intent-record/<scenario-slug>.toml`
      contract per scenario, bound to the test that pins it;
      `ah check --changes add-intent-decision-record` reports zero `no-toml`
      findings (pre-implementation baseline: every scenario `no-toml`).
- [ ] 9.3 `just ci` green; `spk lint` on the change is clean apart from the
      observability advisories; `openspec validate --strict` passes.
- [ ] 9.4 The reviewer confirms or overturns decision d2.a1 (the separate
      `decisions.md` file versus a `proposal.md` section) before archive.
- [ ] 9.5 `just archive-change id=add-intent-decision-record`.
