---
id: graph.views.layer
kind: intent
statement: "WHEN the graph artifact is derived, THE scenario card view SHALL render, for one binding-row slug, ONE parse-level projection joining the owning file's folded machine (citations highlighted, dangling citations annotated with no edges and no phantom nodes), the binding row's confidence tier (unconfirmed hatched, confirmed, attested over oracle records), the contract TOML's archetype and test bindings under the hh64 join, and the conform verdict records — each absent layer its labeled no_* element, byte-identical on re-runs, and never a view cleaner than the artifacts it reads."
---

<!-- Error labels are file-id-namespaced (error-contract): an error
(effect) Constraint's expr reads `<owning-file-id>.<variant_head>(field, …)`
and the owning id is THIS file's own id — `graph.views.layer.` — so a failure label
here reads `graph.views.layer.<variant_head>(field, …)`. The archive companion re-keys
that namespace to the deployed spec id when it attaches the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| process_lifecycle | invariant | `the capability advances through its declared lifecycle states under the repo's change process — each stage transition fires only when its stage gate holds` | [[graph.views.layer]] |
| card_is_parse_level | invariant | `the scenario card consumes the parsed Spec and the derived graph report alone — requires parsed, not linted — so a binding row renders while its file is lint-red mid-change; the value-set and target-kind contracts of binding cells stay the linter's beat, and the card never re-reports them` | [[graph.views.layer]] |
| card_join_key_ambiguity_refused | invariant | `the binding-row id IS the slug and the join key; a slug bound by zero rows renders the labeled no_projection element at exit 0, and a slug bound by more than one row refuses with a labeled error naming every binding file — a silent first-pick would render a claim the corpus never picked` | [[graph.views.layer]] |
| card_citations_highlight | invariant | every resolved given/asserts citation highlights its cited state with a dotted claim edge from the binding node, every resolved on citation bolds its transition's folded edge (the states view's folding conventions reused), and every verifies citation renders one labeled precondition frame on the binding node (constraint_guards_are_frames precedent) — never a machine node | [[graph.views.layer]] |
| card_dangling_no_phantom | invariant | every unresolved binding-cell citation renders as a red-dashed element naming the unresolved target and draws no edge and no node — no phantom elements ever (the specodelic-szen contract class); the card exits 0 over it, parse-level | [[graph.views.layer]] |
| card_confidence_tiers | invariant | every binding row grades into exactly one pinned tier — unconfirmed (status absent or draft: hatched gray dash + an unconfirmed badge), confirmed (status confirmed, no oracle evidence: plain, its own middle tier), attested (status confirmed AND ≥1 conform verdict record for the slug: the strongest tier with the verdict breakdown in the badge) — and the tier rides both the edges TSV annotation and the binding node's label/class | [[graph.views.layer]] |
| card_contract_layers_hh64 | invariant | the archetype and test-binding layers join by exact contract id == slug over the hh64 contract walk (every *.toml beneath the contracts dir, the dir-root config.toml alone excluded, `tests` entries keyed by runner carrying a non-empty command or flags, active-only contribution, DISTINCT pairs) — an absent layer renders no_archetype or no_test_bindings, the layers stay independent, and an inactive matching contract annotates without contributing; a contracts dir that is missing, empty, or malformed refuses with a labeled hint before any output | [[graph.views.layer]] |
| card_verdict_layer_labeled | invariant | the conform verdict layer grades attestation off the --oracle corpus classified parse-level against the binding's own file (conform::classify_traces — no lint gate, no compiled artifacts); with no records for the slug it renders the labeled no_conform_records element | [[graph.views.layer]] |
| card_view_shape | invariant | an unbound slug renders the labeled no_projection element and exits 0 in every format; re-running over an unchanged corpus is byte-identical (sorted machines, claims, dangles, contract rows, verdict counts); exit codes otherwise inherit the projection exit_code_mapping — typing violations exit 1 riding annotation rows, refusals exit 2 — and nothing is ever written to the worktree | [[graph.views.layer]] |

## Model

### States
- `proposed`
- `approved`
- `implemented`
- `archived`

### Transitions

| id          | from        | to          | guard                                                                                     |
|-------------|-------------|-------------|--------------------------------------------------------------------------------------------|
| approve     | proposed    | approved    | [[graph.views.layer.process_lifecycle]] ∧ `proposal reviewed and approved by the maintainer`  |
| implement   | approved    | implemented | [[graph.views.layer.process_lifecycle]] ∧ `all tasks.md items complete; spk lint, view tests, and openspec validate --strict pass`  |
| archive     | implemented | archived    | [[graph.views.layer.process_lifecycle]] ∧ `just archive-change id=add-scenario-card ran with the dual-format recipe`  |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| card_parse_level_checked | unit | [[graph.views.layer.card_is_parse_level]] | `lint_dirty_fixture_rendered()` | `the card renders exit 0 over a binding row whose status column the row-shape rule would flag — the card is parse-level` |
| card_join_key_checked | unit | [[graph.views.layer.card_join_key_ambiguity_refused]] | `unbound_and_ambiguous_slugs()` | `unbound slug renders no_projection at exit 0 ∧ ambiguous slug exits 2 naming every binding file` |
| card_citations_checked | unit | [[graph.views.layer.card_citations_highlight]] | `two_exercised_transitions_plus_one_constraint()` | `exactly the 2 exercised transitions and 2 cited states highlight ∧ exactly 1 verifies frame renders` |
| card_dangling_checked | unit | [[graph.views.layer.card_dangling_no_phantom]] | `phantom_on_citation()` | `a red-dashed element names f1.ghost ∧ zero edge lines and zero node declarations for f1.ghost, exit 0` |
| card_tiers_checked | unit | [[graph.views.layer.card_confidence_tiers]] | `draft_confirmed_and_attested_rows()` | `draft renders hatched [unconfirmed] ∧ confirmed renders plain [confirmed] ∧ attested renders [attested: permitted 1] with --oracle` |
| card_contract_layers_checked | unit | [[graph.views.layer.card_contract_layers_hh64]] | `contracts_bound_and_unbound_to_the_slug()` | `unbound slug renders no_archetype + no_test_bindings ∧ tests render under no_archetype when the archetype cell is absent ∧ root config.toml is excluded` |
| card_verdict_layer_checked | unit | [[graph.views.layer.card_verdict_layer_labeled]] | `no_oracle_invocation()` | `the verdict layer renders the labeled no_conform_records element without --oracle` |
| card_determinism_checked | unit | [[graph.views.layer.card_view_shape]] | `card_rendered_twice_in_three_formats()` | `render_1 == render_2 in edges, dot, and mermaid` |
| process_lifecycle_checked | unit | [[graph.views.layer.process_lifecycle]] | `lifecycle_model_present()` | `check(file) == passed` |
