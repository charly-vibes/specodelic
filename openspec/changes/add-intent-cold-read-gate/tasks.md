# Tasks: add-intent-cold-read-gate

Prerequisite: `add-intent-decision-record` is applied (parser, resolvers,
normalization, exit contract). Each task names its layer row
(`intent.acceptance.layer.*`) and runs as one red → green → refactor cycle;
refactors land as separate commits.

## 0. Fixtures

- [ ] 0.1 Extend `tests/fixtures/intent/records/` with one clean record per
      tier (T0 with an elapsed window; T1 with an equivalent backbrief; T2
      with a delta read-back and a later human assent) and one mutant per
      acceptance rule.
- [ ] 0.2 Extend `tests/fixtures/intent/stores/` with a delta agent message
      quoting two assumed rows and a later human "ok", plus an out-of-order
      variant where the assent comes first.

## 1. Tier from consequences — `tier_from_consequences`

- [ ] 1.1 RED: a table-driven test over consequence rows → derived tier
      (worst row governs; `uncertain` gives T2; `reversible: no` gives T2);
      a declared T1 with a `one_way` row gives `intent.tier_understated`
      naming the forcing row; T1 without a table gives
      `intent.consequences_missing`.
- [ ] 1.2 GREEN: `src/intent/acceptance.rs` registers the `### Consequences`
      table with the intent-record shape check (it is a declared table, so no
      `record_shape` finding).

## 2. Tier history — `tier_monotone_agents`

- [ ] 2.1 RED: an agent lowering T2→T1 gives `intent.tier_lowered_by_agent`;
      a human lowering with a resolving pointer gives no finding; with the
      store absent it is labeled `unverifiable` with no finding.
- [ ] 2.2 GREEN, reusing the intent-record pointer resolver.

## 3. Backbrief presence, blindness, scoring — `backbrief_present`, `backbrief_blind`, `backbrief_discriminating`

- [ ] 3.1 RED: a T1 decision without a backbrief gives
      `intent.backbrief_missing` listing the missing fields; a T0 decision
      without one gives no finding.
- [ ] 3.2 RED: `inputs` containing `interpretation` gives
      `intent.backbrief_not_blind`.
- [ ] 3.3 RED: a property test generates backbrief answers against a fixed
      options table. A finding fires exactly when the chosen id, the rejected
      set, an identifier's verbatim presence or a non-empty violation is
      wrong. A stated decision requires `none` for chosen and rejected.
- [ ] 3.4 GREEN.

## 4. Independence and verdict — `reader_independence`, `verdict_recorded_not_computed`, `divergent_blocks`

- [ ] 4.1 RED: a same-family reader gives a finding at T2 and an advisory at
      T1; empty `reader_competence` gives a finding; no output string says
      "independent" without "recorded" (string pin).
- [ ] 4.2 RED: an out-of-set `judge_verdict` gives `intent.record_shape`;
      `divergent` with status provisional, ratified or verified gives
      `intent.accepted_while_divergent`.
- [ ] 4.3 GREEN.

## 5. Acceptance lifecycle — `t0_window`, `t1_equivalent`, `t2_never_deemed`, `t2_readback_complete`, `verified_needs_evidence`

- [ ] 5.1 RED: T0 provisional without a window, with an unelapsed window
      (injected clock) or with empty `reversible_how` gives
      `intent.default_acceptance_invalid`.
- [ ] 5.2 RED: T1 provisional with `unjudged` gives
      `intent.default_acceptance_invalid`.
- [ ] 5.3 RED: T2 provisional, or ratified with `human_assent: none`, gives
      `intent.t2_not_ratified`; a delta message missing an assumed row gives
      `intent.readback_incomplete`; the out-of-order fixture gives
      `intent.t2_not_ratified`.
- [ ] 5.4 RED: verified with `verification: none` gives
      `intent.verified_without_evidence`.
- [ ] 5.5 GREEN: the check time is injectable (`--now`, defaulting to the
      system clock) so the window tests are deterministic.

## 6. Challenges — `human_challenge_prevails`, `agent_challenge_needs_evidence`

- [ ] 6.1 RED: a human challenge with outcome `rejected` gives
      `intent.human_challenge_overridden`; an agent challenge with
      `evidence: none` and outcome `upheld` gives
      `intent.challenge_unevidenced`; an upheld challenge while ratified gives
      `intent.challenge_ignored`.
- [ ] 6.2 GREEN.

## 7. Exit contract and docs — `acceptance_finding_effect`

- [ ] 7.1 RED: an acceptance finding gives exit 1 through the intent-record
      envelope; `spk explain intent` documents tiers, the backbrief fields,
      the lifecycle and challenge asymmetry (explain-topic docs check).
- [ ] 7.2 GREEN.
- [ ] 7.3 REFACTOR: unify the intent-record and acceptance finding emission
      (separate commit).

## 8. Dogfood and gates

- [ ] 8.1 Add T1 acceptance tables (consequences, a backbrief from a
      different-family reader with the inputs restricted to
      said+frame+options, judged by TypeSafe) to decision d4 of
      `../add-intent-decision-record/decisions.md`. `spk intent check` must
      pass. Record the run id.
- [ ] 8.2a Author one `.espectacular/intent-acceptance/<scenario-slug>.toml` contract per
      scenario, bound to the test that pins it; `ah check --changes add-intent-cold-read-gate`
      reports zero `no-toml` findings (pre-implementation baseline: every
      scenario `no-toml`, 2026-12-11).
- [ ] 8.2 `just ci` green; `spk lint` on the change is clean apart from the
      observability advisory; `openspec validate --strict` passes.
- [ ] 8.3 `just archive-change id=add-intent-cold-read-gate`, after
      `add-intent-decision-record` is archived.
