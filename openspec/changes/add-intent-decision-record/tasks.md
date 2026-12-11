# Tasks: add-intent-decision-record

Each task names its layer row (`intent.record.layer.*`) and runs as one
red → green → refactor cycle; refactors land as separate commits.

## 0. Fixtures (shared by every cycle)

- [ ] 0.1 `tests/fixtures/intent/stores/`: minimal pi, omp and codex session
      stores built from the real shapes the trace scanner measured
      (`.wai/projects/specodelic/research/assets/2026-12-11-spk-trace-scan.py`).
      Each holds one user message answering one agent message that offers two
      options, plus one multi-line user message.
- [ ] 0.2 `tests/fixtures/intent/records/`: one clean `decisions.md` per
      harness, plus one mutant per finding rule (extra field, bad vocabulary
      value, edited phrase, rewritten option, paraphrased quote, inflated
      grade, unframed selection, missing end state, malformed table).

## 1. Parse or refuse — `record_parseable`, `refusal_effect`

- [ ] 1.1 RED: `spk intent check` on the malformed-table mutant expects exit 2,
      a labeled error naming the line, a remediation hint and zero findings.
      The verb doesn't exist yet, so this fails.
- [ ] 1.2 GREEN: `src/intent.rs` record parser plus the `intent` subcommand
      in `src/commands/`, emitting through the envelope.
- [ ] 1.3 RED→GREEN: a change with no `decisions.md` exits 0 with "no decision
      record found" and zero findings.

## 2. Shape and vocabulary — `shape_closed`

- [ ] 2.1 RED: the extra-field, extra-column and bad-vocabulary mutants each
      expect one `intent.record_shape` finding naming the field and value.
- [ ] 2.2 GREEN: closed field, column and vocabulary sets as constants
      (single source, reused by `spk explain intent`).

## 3. Phrase hash — `hash_integrity`

- [ ] 3.1 RED: a property test generates arbitrary text with whitespace runs
      and newlines; the normalized cell verifies offline, and any
      single-character edit gives `intent.said_hash`.
- [ ] 3.2 GREEN: `normalize` plus SHA-256, with no transcript access.

## 4. Transcript pointers and frame fidelity — `pointer_honesty`, `read_only_model_free`

- [ ] 4.1 RED: the clean record against each fixture store gives
      `transcript_verified`; the rewritten-option mutant gives
      `intent.option_not_in_frame`; an unknown message id gives
      `intent.pointer_dangling`; a frame after the source is a finding.
- [ ] 4.2 RED: with the store directory absent, the result is `unverifiable`
      with no `transcript_verified` and exit 0; with `--require-transcripts`,
      exit 1.
- [ ] 4.3 RED: store bytes and mtimes are unchanged after check (read-only
      pin).
- [ ] 4.4 GREEN: `src/intent/transcripts.rs` with read-only pi, omp and codex
      resolvers behind one trait; store roots are configurable
      (`--stores <dir>`, defaulting to `~/.pi`, `~/.omp`, `~/.codex`) so
      tests never read the real home.
- [ ] 4.5 REFACTOR: share the JSONL record-walking helpers with any future
      trace tooling (separate commit).

## 5. Verbatim quotes — `quotes_verbatim`

- [ ] 5.1 RED: the paraphrased-quote mutant gives `intent.quote_not_verbatim`
      naming the row and source; `source: none` with `quote: none` gives no
      finding; a `decision:<path>` quote is checked against the file's bytes.
- [ ] 5.2 GREEN.

## 6. Grade derivation — `grade_not_inflated`, `selection_framed`

- [ ] 6.1 RED: a table-driven test over (source, chosen, edits, assent) →
      derived grade, covering the four spec scenarios:
      - an uncontested recommendation derives `assumed`, and claiming
        `ratified` gives `intent.grade_inflated` naming both grades;
      - engaged edits derive `ratified`;
      - an unchosen option derives `assumed`;
      - under-claiming is silent.
- [ ] 6.2 RED: a non-stated assent with zero or two chosen rows gives
      `intent.selection_unframed`.
- [ ] 6.3 GREEN.

## 7. Slots and advisory — `slots_present`, `reference_advisory`

- [ ] 7.1 RED: a file with no end_state row gives `intent.slot_missing`
      naming the file; an empty decision gives `intent.slot_missing` naming
      the decision; a row reading "do option 2 as above" gives an advisory
      with tokens `option 2` and `as above`, and the exit code is unchanged.
- [ ] 7.2 GREEN.

## 8. Capture — `capture_faithful`

- [ ] 8.1 RED: capture of the fixture user message emits a skeleton that
      passes checks 3 and 4 unchanged; capture of an assistant message is
      refused with a label; capture of a message containing `|` is refused
      with a label pointing at #21; without `--append`, no file is written.
- [ ] 8.2 GREEN.

## 9. Exit contract and docs — `finding_effect`

- [ ] 9.1 RED: one finding gives exit 1 with the `intent.*` rule id in the
      envelope; the explain-topic docs check requires an `intent` topic.
- [ ] 9.2 GREEN: `spk explain intent` documents the record format, the
      grades, the engagement rule and the exit contract.

## 10. Dogfood and gates

- [ ] 10.1 `spk intent check openspec/changes/add-intent-decision-record`
      passes against the real pi store. This change's own `decisions.md` is
      the acceptance fixture. Record the run id.
- [ ] 10.2a Author one `.espectacular/intent-record/<scenario-slug>.toml` contract per
      scenario, bound to the test that pins it; `ah check --changes add-intent-decision-record`
      reports zero `no-toml` findings (pre-implementation baseline: every
      scenario `no-toml`, 2026-12-11).
- [ ] 10.2 `just ci` green; `spk lint` on the change is clean apart from the
      observability advisories; `openspec validate --strict` passes.
- [ ] 10.3 The reviewer confirms or overturns decision d2.a1 (the separate
      `decisions.md` file versus a `proposal.md` section) before archive.
- [ ] 10.4 `just archive-change id=add-intent-decision-record`.
