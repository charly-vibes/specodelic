# Tasks: add-scenario-card

## 1. Red — failing tests first (same edit set as the implementation)

- [x] 1.1 Fixture test: a binding row claiming given + two exercised
      transitions + asserts + one verifies constraint renders exactly
      those highlights (2 claimed states, 2 bold folded edges) and
      exactly 1 frame — mermaid and dot (tests/cli/graph_scenario_view.rs
      `scenario_card_highlights_exactly_the_claimed_elements`,
      `scenario_card_dot_pins_the_frame_and_highlights`).
- [x] 1.2 TSV join test: binding row with the tier annotation, the
      machine's folded rows, the four citation rows in pinned cell
      order, the contract rows, and the labeled verdict-layer element
      (`scenario_card_tsv_pins_the_join_rows`).
- [x] 1.3 Phantom test: an unresolved `on` citation renders red-dashed
      naming the target and draws no edge and no node, exit 0, in all
      three formats over a lint-dirty fixture
      (`scenario_card_annotates_phantom_refs_without_edges_or_nodes`).
- [x] 1.4 Tier test: draft hatched `[unconfirmed]`, confirmed plain
      `[confirmed]`, confirmed + oracle record `[attested: permitted 1]`
      (`scenario_card_grades_the_three_tiers`, plus the module-level
      grading and oracle-classification tests).
- [x] 1.5 Layer tests: `no_archetype`/`no_test_bindings` labeled
      absences, layer independence, inactive-contract annotation,
      `no_conform_records` without `--oracle`
      (`scenario_card_renders_absent_layers_as_labeled_elements`).
- [x] 1.6 `no_projection` exit 0 in every format regardless of the
      contracts dir (`scenario_card_unbound_slug_is_labeled_and_exits_zero`).
- [x] 1.7 Determinism: two runs byte-identical in all three formats
      (`scenario_card_is_byte_identical_on_rerun`).
- [x] 1.8 Refusal tests: ambiguous slug, out-of-scope/malformed
      contracts, scenario-only input scoping
      (`scenario_card_refuses_an_ambiguous_slug`,
      `scenario_card_refuses_broken_contract_inputs`,
      `scenario_card_args_are_scoped_to_the_scenario_view`).
- [x] 1.9 Module unit tests over the pure pieces: tier grading, badge
      spellings, node-id mapping, claim/dangle classification, contract
      shape checks and the root-config exclusion, ambiguity refusal,
      empty-card TSV (src/graph_scenario.rs `mod tests`).

## 2. Green — implementation

- [x] 2.1 `src/graph_scenario.rs`: the projection core (slug join over
      `Spec.scenario.bindings`, claim/dangle classification off the
      graph report, tier grading, hh64 contract join, oracle layer) and
      the three renderers with the pinned labels and grammar.
- [x] 2.2 `src/graph.rs`: visibility only — the shared helpers
      (`dot_escape`, `mermaid_escape`, `mermaid_node_ids`, `owning_file`,
      `states_label`, `states_fan_in_suffix`,
      `states_dangling_annotations`) and Debug on the states structs; no
      behavior change, every existing view byte-identical.
- [x] 2.3 `src/acset/instance.rs`: Revision 23 parity — the instance
      builder interns scenario_binding rows and notes their cells like
      the other five row kinds (root-cause fix: `graph::build` panicked
      on any binding-carrying corpus; the card is its first such
      consumer — flagged to the orchestrator as out-of-target).
- [x] 2.4 `src/main.rs`: the `GraphView::Scenario` variant, the `--view`
      value grammar (`scenario <slug>` / `scenario=<slug>`), the
      scenario-only input guards, dispatch; `src/commands/corpus.rs`:
      `cmd_graph_scenario_projection` (render dispatch + refusal
      envelopes + the exit mapping); `src/lib.rs`: module registration.

## 3. Gates (orchestrator)

- [ ] 3.1 `cargo fmt`, `clippy -D warnings`, `just test-smart` (or the
      full suite), including the new tests above.
- [ ] 3.2 Dogfood: `spk graph openspec --view scenario <slug>` once the
      corpus carries its first bindings table; until then the fixtures
      carry both sides (spec + contracts + oracle).

## 4. Spec deploy (orchestrator)

- [ ] 4.1 `spk lint` over openspec/changes/add-scenario-card/specs —
      layer 0 findings (graph-views/layer.md is the specodelic sidecar).
- [ ] 4.2 `openspec validate --strict` over the change.
- [ ] 4.3 `just archive-change id=add-scenario-card` once implementation
      is complete.
