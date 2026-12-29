//! Purpose: the version-matched agent guide served by `spk agents-doc`.
//!
//! Responsibilities:
//! - hold the guide text: a leading `trigger:` line, the orientation body
//!   (lint-rule catalog grouped by theme and the command list), and exactly
//!   one `<!-- always -->` section carrying specodelic's per-session rules;
//! - stay static: ddl captures the guide per spk version, so it must not
//!   depend on repository state, files, or the corpus being linted.
//!
//! Rationale: the agents-doc contract — print markdown to stdout and exit
//! 0; ddl uses the trigger line as the guide index entry and copies the
//! always section verbatim into the root agent block. Rule ids cite the
//! embedded linter catalog so the prose never duplicates enforced sets.

/// The full guide printed by `spk agents-doc`.
pub const GUIDE: &str = "\
trigger: when writing or refactoring a Markdown spec

# specodelic guide

specodelic lints spec Markdown (YAML frontmatter + fixed-schema tables)
and compiles it to executable artifacts. Write specs so `spk lint` passes;
embedded format revision 24.

## Lint rules by theme

Every violation names its `rule_id`. Findings exit 1; advisories ride the
warnings channel (exit 0).

- Frontmatter & identity: `linter.frontmatter_valid` (kind must be
  `intent`), `linter.id_matches_file` (id = filename stem, `-` → `.`;
  `spec.md` derives from its parent directory), `linter.unique_id`.
- Intent statement: `linter.ears_syntax` (imperative `SHALL`, one of the
  five EARS patterns), `linter.no_conjoined_id`, `linter.no_universal_in_id`.
- Model: `linter.model_present` (States list + Transitions table),
  `linter.guard_required`, `linter.every_state_used`,
  `linter.every_transition_valid`, `linter.terminal_states_emit`,
  `linter.error_labels_unique`, `linter.guard_negation_total`.
- References: `linter.total_refs` (corpus-wide [[link]] resolution),
  `linter.ref_kind_compatible` (kind-compatible targets, Schema-as-data),
  `linter.no_self_ref`, `linter.acyclic`, `linter.single_root_reachable`
  (own-file reachability; cross-file-only rows warn).
- Traceability: `linter.coverage` (every constraint has a deriving
  property), `linter.no_orphan_property`, `linter.law_cases`,
  `linter.observability` (advisory).
- Schema shape: `linter.constraint_kind_closed` (invariant/advisory/effect/
  extension_point), `linter.property_kind_closed` (unit/law),
  `linter.row_shape_closed`, `linter.pack_shape`,
  `linter.orphan_vocabulary`, `linter.skew_advisory` (advisory),
  `linter.schema_matches_typing_table`.
- Content hygiene: `linter.placeholder_content` (advisory),
  `linter.tautological_predicate` (advisory),
  `linter.fragment_binds_nothing`, `linter.vacuous_invariant` (advisory).
- Checklists: `linter.checklist_well_formed`, `linter.every_item_accounted`,
  `linter.covered_maps_resolve`, `linter.waiver_has_rationale`,
  `linter.no_duplicate_claim`.
- Scenario bindings: `linter.scenario_binding_targets_declared_scenario`,
  `linter.scenario_binding_refs_own_file`,
  `linter.scenario_binding_status_closed` (draft/confirmed),
  `linter.scenario_binding_covers_constraint` (advisory),
  `linter.scenario_binding_unbound_scenario` (advisory),
  `linter.scenario_binding_table_absent` (advisory),
  `linter.scenario_binding_uninformative` (advisory).
- Conform records (only with `spk lint --conform-records`, advisory):
  `linter.scenario_reconciliation_divergence`,
  `linter.scenario_reconciliation_missing_binding`,
  `linter.scenario_reconciliation_orphan_record`.

## Commands

- `spk lint <dir>` — check the invariants (fails with a hint on zero files)
- `spk graph <dir>` — typed reference graph (state edges, typing
  violations, supersedes cycles)
- `spk compile <files>` — emit TOML / proptest / TLA+ artifacts
- `spk model-check <files>` — run the model checker against compiled
  output (stateright; reports land as `*.check.json`)
- `spk explain [topic]` — the embedded format primer (works offline)
- `spk doctor` — diagnose workspace + block currency
- `spk feedback bug --dry-run` — file an issue against upstream

<!-- always -->
- Write specs so `spk lint` passes before declaring spec work done.
- After upgrading spk, run `spk init --force` to refresh the managed block.
<!-- /always -->
";
