---
id: packs
kind: intent
checked_against_core: clear
statement: "WHEN a workspace enables a domain pack, THE format SHALL make the extension mechanism first-class — a kind: profile spec file whose six per-facet manifest tables declare exactly the sections, namespaced kinds, reference fields, checkers, floors, and requirements the pack introduces — and SHALL activate pack checking advisory-first by vocabulary use or a declared uses edge, never by config files, never by narrowing any base closed set, and never by changing how files without packs lint."
---

# Packs

Make specodelic's extension mechanism first-class: a domain pack is a
declared, discoverable, versioned artifact in the corpus itself — not a
convention followed by hand. Base closed sets stop growing; vocabulary is
pack-fiber-relative (the Grothendieck construction one level up, per
[[theory]] precedent); independent packs coexist namespaced instead of
colliding in the global kind sets.

## Purpose

Make specodelic's extension mechanism first-class: a domain pack is a
declared, discoverable, versioned artifact in the corpus itself — not a
convention followed by hand. Base closed sets stop growing; vocabulary is
pack-fiber-relative (the Grothendieck construction one level up, per
[[theory]] precedent); independent packs coexist namespaced instead of
colliding in the global kind sets.

## Constraints

| id                        | kind      | expr                                                                                                                                                                                                                                  | traces_to |
|---------------------------|-----------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------|
| pack_is_profile_file      | invariant | `a pack is a four-layer spec file with kind: profile in frontmatter — no separate artifact format, no external manifest, self-hosting preserved`                                                                                       | [[packs]]  |
| manifest_six_tables       | invariant | `a pack manifest is exactly six per-facet closed tables — ## Sections, ## Kinds, ## References, ## Checkers, ## Floors, ## Requires — each with a fixed row shape checked by the pack_shape lint rule`                                 | [[packs]]  |
| discovery_corpus_scan     | invariant | `every kind: profile file in the workspace is a candidate pack, found by corpus scan alone anchored at the git repository toplevel (the lint target directory when no git root exists) — no config file, no registry outside the corpus, and a subdirectory lint discovers packs living anywhere in the workspace` | [[packs]]  |
| namespaced_vocabulary     | invariant | `pack-declared kinds, sections, reference fields, and predicate names are pack-qualified in fiber scope; two packs claiming the same mechanism is legitimate, collision exists only at vocabulary level and resolves by pack-qualified naming` | [[packs]]  |
| base_closed_sets_frozen   | invariant | `base closed sets (constraint kinds, property kinds, intent kinds, reference typing) stop growing except by true format Revision; a pack can never narrow or retype an existing set entry`                                             | [[packs]]  |
| advisory_first_opt_in     | invariant | `pack checking activates advisory-first when a file uses the pack's declared vocabulary, upgradeable to a declared uses edge; activation is per-pack — identical vocabulary declared by two discovered packs activates both with findings attributed per pack — and vocabulary matching is longest-prefix; files without packs lint byte-identically to pre-mechanism behavior` | [[packs]]  |
| orphan_vocabulary_labeled | invariant | `declared vocabulary used with no pack discovered or declared produces a labeled failure finding (non-zero exit) naming the candidate pack — prefix-derived when only the namespace is known — and both remediations; never a generic dangling message, never silent` | [[packs]]  |
| uses_is_outbound_leaf     | invariant | `the uses reference field appears as a set-valued column on any Constraint row and resolves to the intent of a kind: profile file (the pack's frontmatter id); it is an outbound leaf per specodelic.md's Reference Typing carve-out — nothing targets it, single_root_reachable needs no carve-out, mutual pack use is well-formed` | [[packs]]  |
| pack_self_exempt          | invariant | `a pack file is never a consumer of declared vocabulary — its own manifest rows never trigger its or any pack's checkers and never produce orphan findings`                                                                            | [[packs]]  |
| lifecycle_labeled         | invariant | `pack states are draft, published, deprecated; pack_shape must pass at parse in every state and draft packs' checkers activate advisory-first naming the draft status; the pack-authored ## Requires table pins the base format_revision and pack deps; deprecated packs stay advisory with deprecation named in findings` | [[packs]]  |
| skew_advisory             | invariant | `revision skew between a pack's Requires base pin and the workspace corpus revision is a labeled advisory on the warnings channel — never silent, never failing`                                                                        | [[packs]]  |
| honest_empty              | invariant | `a pack checker with no workspace fixtures, data, or vocabulary instances reports an empty checked-set honestly — no fabricated discoveries`                                                                                            | [[packs]]  |
| append_only_packs         | invariant | `append_only_variants applies to packs themselves — a pack release may only add vocabulary, never remove or narrow previously declared entries`                                                                                          | [[packs]]  |

## Model

### States
- `draft`
- `published`
- `deprecated`

### Transitions

| id        | from     | to         | guard                                                                                      |
|-----------|----------|------------|--------------------------------------------------------------------------------------------|
| publish   | draft    | published  | `[[packs.pack_is_profile_file]] ∧ [[packs.manifest_six_tables]] — pack_shape reports zero findings over the pack's own declared vocabulary` |
| deprecate | published| deprecated | `[[packs.lifecycle_labeled]] — maintainer marks the pack deprecated; findings name the deprecation, vocabulary still checks` |

## Properties

| id                          | kind | derives_from                     | generator                                   | predicate                                                                    |
|-----------------------------|------|----------------------------------|---------------------------------------------|------------------------------------------------------------------------------|
| manifest_round_trips        | unit | [[packs.manifest_six_tables]]     | `pack_file_parsed_then_manifest_read()`     | `**rust:** { let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str())]); let spec = corpus.specs().first().expect("the corpus carries the pack file"); let m = specodelic::packs::parse_manifest(spec); m.id == "data.pack" && m.lifecycle == "published" && m.sections == vec!["Data".to_string()] && m.kinds == vec!["data.pack.tolerance".to_string()] && m.references == vec!["measures".to_string()] && m.checkers == vec!["data.pack.bound_present".to_string()] && m.floors == vec!["data.pack.tolerance".to_string()] && m.requires.len() == 1 && m.requires[0].0 == "base" && m.requires[0].1.contains("Revision 20") }` — `declared entries equal parsed manifest rows — no drift, no prose leakage` |
| discovery_finds_all_packs   | unit | [[packs.discovery_corpus_scan]]   | `corpus_with_n_profile_files()`             | `**rust:** { let beta = specodelic::fixtures::packs::pack_file("beta.pack", 20); let gamma = specodelic::fixtures::packs::pack_file("gamma.pack", 20); let corpus = specodelic::fixtures::packs::Corpus::new(&[("alpha.pack.md", v0.as_str()), ("beta.pack.md", beta.as_str()), ("gamma.pack.md", gamma.as_str())]); let mut ids: Vec<String> = vec![]; for p in corpus.discovered() { ids.push(p.id.clone()); } let mut reversed = corpus.specs().to_vec(); reversed.reverse(); let mut reversed_ids: Vec<String> = vec![]; for p in specodelic::packs::discover(&reversed) { reversed_ids.push(p.id.clone()); } ids == vec!["alpha.pack".to_string(), "beta.pack".to_string(), "gamma.pack".to_string()] && reversed_ids == ids }` — `scan reports exactly n packs, order-independent` |
| subdir_lint_discovers_workspace_packs | unit | [[packs.discovery_corpus_scan]] | `lint_subdirectory_with_pack_at_workspace_root()` | `**rust:** { let consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "data.pack.tolerance applies here"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("work/consumer.md", consumer.as_str())]); let packs = corpus.discovered(); let warnings = corpus.warning_messages(); let issues = corpus.issue_messages(); let mut activated = false; for w in &warnings { if w.contains("activated") && w.contains("data.pack.tolerance") { activated = true; } } let mut orphan = false; for i in &issues { if i.contains("orphan_vocabulary") { orphan = true; } } packs.len() == 1 && packs[0].id == "data.pack" && activated && !orphan }` — `pack discovered, its vocabulary checks run, zero orphan findings` |
| no_pack_no_change           | unit | [[packs.advisory_first_opt_in]]   | `corpus_linted_before_and_after_mechanism()`| `**rust:** { let unrelated = specodelic::fixtures::packs::pack_file("other.pack", 20); let before = specodelic::fixtures::packs::Corpus::new(&[("consumer.md", v0.as_str())]); let after = specodelic::fixtures::packs::Corpus::new(&[("consumer.md", v0.as_str()), ("other.pack.md", unrelated.as_str())]); let mut before_issues: Vec<String> = Vec::new(); let mut before_warnings: Vec<String> = Vec::new(); let rb = before.lint(); for w in &rb.issues { before_issues.push(w.message.clone()); } for w in &rb.warnings { if specodelic::lint::is_scenario_coverage_hint(&w.rule_id) { continue; } before_warnings.push(w.message.clone()); } let mut after_issues: Vec<String> = Vec::new(); let mut after_warnings: Vec<String> = Vec::new(); let ra = after.lint(); for w in &ra.issues { after_issues.push(w.message.clone()); } for w in &ra.warnings { if specodelic::lint::is_scenario_coverage_hint(&w.rule_id) { continue; } after_warnings.push(w.message.clone()); } before_issues == after_issues && before_warnings == after_warnings && before_issues.is_empty() && before_warnings.is_empty() }` — `pack-machinery findings byte-identical and empty for a corpus using no pack vocabulary; the scenario-bindings rollout-meter hints (tickets pxjn/wlkt) are exempt by rule id` |
| overlapping_vocabulary_activates_both | unit | [[packs.advisory_first_opt_in]] | `two_packs_declare_identical_vocabulary_and_a_file_uses_it()` | `**rust:** { let beta = specodelic::fixtures::packs::pack_file_with_kinds("beta", 20, &["shared.tolerance"]); let consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "shared.tolerance applies here"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("alpha.md", v0.as_str()), ("beta.md", beta.as_str()), ("consumer.md", consumer.as_str())]); let warnings = corpus.warning_messages(); let issues = corpus.issue_messages(); let mut alpha_on = false; let mut beta_on = false; for w in &warnings { if w.contains("activated") && w.contains("shared.tolerance") { if w.contains("alpha") { alpha_on = true; } if w.contains("beta") { beta_on = true; } } } let mut orphan = false; for i in &issues { if i.contains("orphan_vocabulary") { orphan = true; } } alpha_on && beta_on && !orphan }` — `both packs' checkers run; findings attributed per pack` |
| orphan_finding_names_pack   | unit | [[packs.orphan_vocabulary_labeled]] | `corpus_using_vocabulary_without_pack()`  | `**rust:** { let corpus = specodelic::fixtures::packs::Corpus::new(&[("consumer.md", v0.as_str())]); let report = corpus.lint(); let issues = corpus.issue_messages(); let mut orphan = String::new(); for i in &issues { if i.contains("orphan_vocabulary") { orphan = i.clone(); } } report.failures() > 0 && !orphan.is_empty() && orphan.contains("ghost.pack") && orphan.contains("kind: profile") && orphan.contains("add/enable") && orphan.contains("fix the vocabulary") }` — `failure finding names the candidate pack and both remediations, exit non-zero` |
| uses_edge_typing            | unit | [[packs.uses_is_outbound_leaf]]   | `file_with_uses_edge_to_profile_id()`       | `**rust:** { let schema = specodelic::acset::schema::canonical(); let mut uses_profile = false; for m in &schema.morphisms { if m.column == "uses" { for r in &m.refinements { if r.kind == "profile" { uses_profile = true; } } } } let pack = specodelic::fixtures::packs::pack_file("data.pack", 20); let consumer = specodelic::fixtures::packs::consumer_spec("consumer", &specodelic::fixtures::packs::uses_link("data.pack"), "plain prose only"); let wrong = specodelic::fixtures::packs::consumer_spec("wrong", &specodelic::fixtures::packs::uses_link("consumer"), "plain prose only"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", pack.as_str()), ("consumer.md", consumer.as_str()), ("wrong.md", wrong.as_str())]); let report = corpus.lint(); let issues = corpus.issue_messages(); let mut pack_kind = String::new(); for s in corpus.specs() { if s.intent.id == "data.pack" { pack_kind = s.intent.kind.clone(); } } let mut violation = String::new(); for i in &issues { if i.contains("ref_kind_compatible") { violation = i.clone(); } } uses_profile && pack_kind == "profile" && !violation.is_empty() && violation.contains("uses") && violation.contains("profile") && violation.contains("consumer") && !violation.contains("data.pack") }` — `graph edge typed uses resolves to the profile id; wrong-kind targets violate typing` |
| pack_self_activation_absent | unit | [[packs.pack_self_exempt]]        | `pack_file_linted_alone()`                  | `**rust:** { let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str())]); let report = corpus.lint(); let mut self_activated = false; let mut non_hint_warnings = 0; for w in &report.warnings { if w.message.contains("activated") { self_activated = true; } if !specodelic::lint::is_scenario_coverage_hint(&w.rule_id) { non_hint_warnings += 1; } } report.issues.is_empty() && non_hint_warnings == 0 && report.packs.len() == 1 && report.packs[0].id == "data.pack" && !self_activated }` — `its checkers report an empty checked-set; no pack-machinery findings from the pack's own manifest rows; the scenario-bindings rollout-meter hints are exempt by rule id` |
| skew_is_warning_not_failure | unit | [[packs.skew_advisory]]           | `pack_pinned_to_older_revision()`           | `**rust:** { let consumer = specodelic::fixtures::packs::consumer_spec("consumer", &specodelic::fixtures::packs::uses_link("data.pack"), "plain prose only"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("consumer.md", consumer.as_str())]); let report = corpus.lint(); let corpus_rev = specodelic::guide::revision_number(specodelic::guide::FORMAT_REVISION).expect("the embedded format revision parses"); let mut skew = String::new(); for w in &report.warnings { if w.rule_id == "linter.skew_advisory" { skew = w.message.clone(); } } report.issues.is_empty() && report.failures() == 0 && !skew.is_empty() && skew.contains("Revision 10") && skew.contains(&format!("Revision {corpus_rev}")) }` — `exit 0 with warning-channel advisory naming the pack's base pin and the corpus revision` |
| empty_vocabulary_honest     | unit | [[packs.honest_empty]]            | `pack_enabled_without_instances()`          | `**rust:** { let consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "data.pack.tolerance applies here"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("consumer.md", consumer.as_str())]); let report = corpus.lint(); let mut activated = String::new(); for w in &report.warnings { if w.message.contains("activated") { activated = w.message.clone(); } } report.issues.is_empty() && report.failures() == 0 && activated.contains("empty checked-set") && activated.contains("data.pack.tolerance") }` — `checker reports empty checked-set; no fabricated findings` |
| narrowing_rejected          | unit | [[packs.append_only_packs]]       | `pack_removing_previously_declared_kind()`  | `**rust:** { let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str())]); let report = corpus.lint(); let mut shape = String::new(); for i in &report.issues { if i.rule_id == "linter.pack_shape" && i.message.contains("narrowing rejected") { shape = i.message.clone(); } } report.failures() > 0 && shape.contains("invariant") && shape.contains("append_only_packs") }` — `pack_shape fails naming the removed entry and the append-only law` |
| profile_file_is_four_layer  | unit | [[packs.pack_is_profile_file]]    | `pack_parsed_as_standard_spec()`            | `**rust:** { let spec = specodelic::spec::parse_str(&v0).expect("the pack file parses"); spec.intent.kind == "profile" && !spec.intent.id.is_empty() && !spec.intent.statement.is_empty() && !spec.constraints.is_empty() && !spec.states.is_empty() && !spec.transitions.is_empty() && !spec.properties.is_empty() }` — `all four layers parse from the pack file alone — no sidecar artifact needed` |
| pack_vocabulary_qualified   | unit | [[packs.namespaced_vocabulary]]   | `two_packs_claim_same_mechanism()`          | `**rust:** { let beta = specodelic::fixtures::packs::pack_file_with_kinds("beta", 20, &["shared.tolerance"]); let consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "shared.tolerance applies here"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("alpha.md", v0.as_str()), ("beta.md", beta.as_str()), ("consumer.md", consumer.as_str())]); let report = corpus.lint(); let packs = corpus.discovered(); let mut alpha_vocab = false; let mut beta_vocab = false; let mut alpha_id = String::new(); let mut beta_id = String::new(); for p in &packs { if p.id == "alpha" { alpha_id = p.id.clone(); for v in &p.vocabulary { if v == "shared.tolerance" { alpha_vocab = true; } } } if p.id == "beta" { beta_id = p.id.clone(); for v in &p.vocabulary { if v == "shared.tolerance" { beta_vocab = true; } } } } alpha_vocab && beta_vocab && alpha_id != beta_id && report.issues.is_empty() }` — `both packs' declared vocabulary resolves without cross-pack collision` |
| base_sets_unchanged_by_packs| unit | [[packs.base_closed_sets_frozen]] | `guide_sets_compared_across_pack_enable()`  | `**rust:** { let consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "data.pack.tolerance applies here"); let corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("consumer.md", consumer.as_str())]); let report = corpus.lint(); let base_consumer = specodelic::fixtures::packs::consumer_spec("base_consumer", "", "a base vocabulary claim"); let base_corpus = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("base_consumer.md", base_consumer.as_str())]); let base_report = base_corpus.lint(); let mut pack_kind_in_base = false; for k in specodelic::guide::INTENT_KINDS { if *k == "data.pack.tolerance" { pack_kind_in_base = true; } } let mut uses_resolves_to = String::new(); for r in specodelic::guide::REFERENCE_TYPING { if r.field == "uses" { uses_resolves_to = r.resolves_to.to_string(); } } report.issues.is_empty() && base_report.issues.is_empty() && !pack_kind_in_base && uses_resolves_to.contains("profile") }` — `INTENT_KINDS and Reference Typing sets identical with and without packs discovered` |
| lifecycle_states_parsed     | unit | [[packs.lifecycle_labeled]]       | `pack_model_section_parsed()`               | `**rust:** { let draft_pack = specodelic::fixtures::packs::pack_file_in_state("draft.pack", 20, "draft"); let old_pack = specodelic::fixtures::packs::pack_file_in_state("old.pack", 20, "deprecated"); let published_consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "data.pack.tolerance applies here"); let draft_consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "draft.pack.tolerance applies here"); let old_consumer = specodelic::fixtures::packs::consumer_spec("consumer", "", "old.pack.tolerance applies here"); let published = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", v0.as_str()), ("consumer.md", published_consumer.as_str())]); let draft = specodelic::fixtures::packs::Corpus::new(&[("draft.pack.md", draft_pack.as_str()), ("consumer.md", draft_consumer.as_str())]); let old = specodelic::fixtures::packs::Corpus::new(&[("old.pack.md", old_pack.as_str()), ("consumer.md", old_consumer.as_str())]); let published_report = published.lint(); let draft_report = draft.lint(); let old_report = old.lint(); let mut draft_named = false; for w in &draft_report.warnings { if w.message.contains("draft status") { draft_named = true; } } let mut old_named = false; for w in &old_report.warnings { if w.message.contains("deprecated") { old_named = true; } } let mut published_clean = true; for w in &published_report.warnings { if w.message.contains("draft status") { published_clean = false; } if w.message.contains("deprecated") { published_clean = false; } } published_report.packs[0].lifecycle == "published" && draft_report.packs[0].lifecycle == "draft" && old_report.packs[0].lifecycle == "deprecated" && draft_named && old_named && published_clean }` — `each lifecycle state yields exactly its declared checking behavior` |
| fiber_kinds_typeable        | unit | [[packs.namespaced_vocabulary]]   | `base_table_kind_column_with_active_fiber_kind()` | `**rust:** { let pack = specodelic::fixtures::packs::pack_file_with_kinds("data.pack", 20, &["data.dataset"]); let with_pack = specodelic::fixtures::packs::Corpus::new(&[("data.pack.md", pack.as_str()), ("consumer.md", v0.as_str())]); let without_pack = specodelic::fixtures::packs::Corpus::new(&[("consumer.md", v0.as_str())]); let active = with_pack.lint(); let inactive = without_pack.lint(); let mut active_closed = false; for i in &active.issues { if i.rule_id == "linter.constraint_kind_closed" { active_closed = true; } } let mut inactive_closed = false; for i in &inactive.issues { if i.rule_id == "linter.constraint_kind_closed" { inactive_closed = true; } } !active_closed && inactive_closed }` — `the base closed-set walkers accept the pack-qualified kind when the pack is active; the same token without the pack fires the labeled finding (base ∪ active-pack-fiber, never narrower)` |

## Notes

**Fiber kinds in base-table kind columns (2026-10-03, beads
`specodelic-ung`):** mechanism v1's closed-set walkers
(`property_kind_closed` / `constraint_kind_closed`,
`openspec/specs/linter-schema_shape/spec.md`) walked the static base sets, so a
pack-declared fiber kind in a base-table `kind` column fired the
finding even with its pack discovered — the sibling packs never hit
this because their kinds live in pack-added sections. The walkers'
effective set is now base ∪ active-pack-fiber: the `## Kinds` tokens of
every pack active for the file (declared `uses` edge or vocabulary
match — the same advisory-first activation rule as everything else
here). This completes `namespaced_vocabulary`: a fiber kind is
*typeable* in fiber scope, per-file. The base sets themselves do not
grow (no format Revision; base pins stay valid) and a fiber kind with
no active declaring pack stays outside the closed set — the labeled
finding fires, never a silent pass. First consumer:
`empirical.registry`'s `empirical.statistic` (the
empirical-registry-pack capability spec's `fiber_kinds_typeable`
constraint and `kind_column_accepts_fiber_kinds` property).

## Requirements

### Requirement: Property coverage mirror

Every property row SHALL be verified by exactly one dedicated scenario;
`ah sync` SHALL derive one contract per VERIFIES link.

#### Scenario: manifest_round_trips

- **WHEN** `pack_file_parsed_then_manifest_read()`
- **THEN** `declared entries equal parsed manifest rows — no drift, no prose leakage`
- **VERIFIES** [[packs.manifest_round_trips]]

#### Scenario: discovery_finds_all_packs

- **WHEN** `corpus_with_n_profile_files()`
- **THEN** `scan reports exactly n packs, order-independent`
- **VERIFIES** [[packs.discovery_finds_all_packs]]

#### Scenario: subdir_lint_discovers_workspace_packs

- **WHEN** `lint_subdirectory_with_pack_at_workspace_root()`
- **THEN** `pack discovered, its vocabulary checks run, zero orphan findings`
- **VERIFIES** [[packs.subdir_lint_discovers_workspace_packs]]

#### Scenario: no_pack_no_change

- **WHEN** `corpus_linted_before_and_after_mechanism()`
- **THEN** `lint findings byte-identical for a corpus using no pack vocabulary`
- **VERIFIES** [[packs.no_pack_no_change]]

#### Scenario: overlapping_vocabulary_activates_both

- **WHEN** `two_packs_declare_identical_vocabulary_and_a_file_uses_it()`
- **THEN** `both packs' checkers run; findings attributed per pack`
- **VERIFIES** [[packs.overlapping_vocabulary_activates_both]]

#### Scenario: orphan_finding_names_pack

- **WHEN** `corpus_using_vocabulary_without_pack()`
- **THEN** `failure finding names the candidate pack and both remediations, exit non-zero`
- **VERIFIES** [[packs.orphan_finding_names_pack]]

#### Scenario: uses_edge_typing

- **WHEN** `file_with_uses_edge_to_profile_id()`
- **THEN** `graph edge typed uses resolves to the profile id; wrong-kind targets violate typing`
- **VERIFIES** [[packs.uses_edge_typing]]

#### Scenario: pack_self_activation_absent

- **WHEN** `pack_file_linted_alone()`
- **THEN** `its checkers report an empty checked-set; no orphan findings from the pack's own manifest rows`
- **VERIFIES** [[packs.pack_self_activation_absent]]

#### Scenario: skew_is_warning_not_failure

- **WHEN** `pack_pinned_to_older_revision()`
- **THEN** `exit 0 with warning-channel advisory naming the pack's base pin and the corpus revision`
- **VERIFIES** [[packs.skew_is_warning_not_failure]]

#### Scenario: empty_vocabulary_honest

- **WHEN** `pack_enabled_without_instances()`
- **THEN** `checker reports empty checked-set; no fabricated findings`
- **VERIFIES** [[packs.empty_vocabulary_honest]]

#### Scenario: narrowing_rejected

- **WHEN** `pack_removing_previously_declared_kind()`
- **THEN** `pack_shape fails naming the removed entry and the append-only law`
- **VERIFIES** [[packs.narrowing_rejected]]

#### Scenario: profile_file_is_four_layer

- **WHEN** `pack_parsed_as_standard_spec()`
- **THEN** `all four layers parse from the pack file alone — no sidecar artifact needed`
- **VERIFIES** [[packs.profile_file_is_four_layer]]

#### Scenario: pack_vocabulary_qualified

- **WHEN** `two_packs_claim_same_mechanism()`
- **THEN** `both packs' declared vocabulary resolves without cross-pack collision`
- **VERIFIES** [[packs.pack_vocabulary_qualified]]

#### Scenario: base_sets_unchanged_by_packs

- **WHEN** `guide_sets_compared_across_pack_enable()`
- **THEN** `INTENT_KINDS and Reference Typing sets identical with and without packs discovered`
- **VERIFIES** [[packs.base_sets_unchanged_by_packs]]

#### Scenario: lifecycle_states_parsed

- **WHEN** `pack_model_section_parsed()`
- **THEN** `each lifecycle state yields exactly its declared checking behavior`
- **VERIFIES** [[packs.lifecycle_states_parsed]]

#### Scenario: fiber_kinds_typeable

- **WHEN** `base_table_kind_column_with_active_fiber_kind()`
- **THEN** `the base closed-set walkers accept the pack-qualified kind when the pack is active; the same token without the pack fires the labeled finding (base ∪ active-pack-fiber, never narrower)`
- **VERIFIES** [[packs.fiber_kinds_typeable]]

