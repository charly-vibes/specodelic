# Design: add-scenario-bindings

Decisions this change pins (each with the alternative it rejects).

## D1 — The slug column is `id`, not `scenario`

The pre-proposal sketch wrote the table as
`| scenario | given | on | asserts | verifies |`. This change pins the
first column as **`id`** (value = the scenario slug). Rejected
alternative: a literal `scenario` header with parser aliasing to `id`.

Why: every structured row in the format carries an `id` cell — it is the
join key for `unique_id`, the rename/writer span machinery (`id_span`,
`cell_spans`), link source anchoring, and `row_shape_closed`'s base-field
contract. A `scenario` header would need a parser special case on one
table, and the writer/rename tooling would silently not cover the one
cell the binding row exists to key on. With `id`, a binding row is a
first-class row under every existing generic consumer, and the
Schema-as-data (`kinds.md`'s new `scenario_binding_row_shape` +
`BASE_ROW_FIELDS`) stays the only place the field set is declared.
The table therefore renders:

```markdown
### Scenario bindings

| id                                               | given                       | on                            | asserts          | verifies                          |
|--------------------------------------------------|-----------------------------|-------------------------------|------------------|-----------------------------------|
| states-view-renders-folded-machines              |                             | [[graph.views.render_states]] |                  | [[graph.views.transitions_fold_to_edges]] |
```

## D2 — Slug canonicalization is espectacular's `slugify`, verbatim

Pinned in the format (Revision 23 prose) as the ONLY slug algorithm:
lowercase every alphanumeric character; map every run of
non-alphanumeric characters to a single `-`; trim leading and trailing
hyphens. This is byte-for-byte the algorithm espectacular's
`src/openspec.rs::slugify` applies to `#### Scenario:` headings today
(verified in the espectacular repo), so contract-TOML names, spec
headings, and binding ids cannot drift. The rule
`scenario_binding_targets_declared_scenario` compares each binding row's
`id` against the slugified `#### Scenario:` headings of the SAME file and
requires exactly one match.

`#### Scenario:` headings are structural (headings, not prose): the
parser records each heading's slug at parse time
(`Spec.scenario_slugs`), the same discipline as `revision_headings` —
the linter never re-walks markdown, and prose remains unparsed.

## D3 — Own-file enforcement is its own rule, not prose

The design note's v1 restriction (binding cells cite own-file rows only)
is enforced, not stated: `scenario_binding_refs_own_file` fires on any
binding-row `[[link]]` whose target resolves only in another file. It is
a separate rule id from the slug rule because the findings are disjoint
(a typo'd slug vs a foreign frame) and the remediations differ (fix the
slug vs cite the file-qualified own row). Both rules live in the new
`linter-scenario_bindings` checker; `total_refs` and
`ref_kind_compatible` keep enforcing resolution + target-kind
corpus-wide for the same cells (generic Schema-as-data consumers — no
new resolution code).

## D4 — Binding rows are leaves: no reachability, no acyclicity

`single_root_reachable`'s scope stays the four classic row kinds; a
binding row is a claim ABOUT the file's machine, not a node of it, and
nothing targets a binding row (no inbound edges), so including it in the
reachability scope would demand a `traces_to` that serves no consumer.
The four binding fields join no acyclic edge set (an exercise claim is
not a dependency), mirroring the `satisfies`/`observes`/`uses`
precedent. The Reference Typing table's own-file wording + the extended
outbound-leaf paragraph are the single normative statement; other files
point there instead of restating it.

## D5 — Lazy walking is inherent, and stated as a constraint

A file without a `### Scenario bindings` table parses zero binding rows
and zero binding links, so every binding rule has nothing to walk — no
checker needs an opt-out flag. The checker spec states this as a
constraint (`lazy_resolution`) with a deriving property (a corpus-day-0
run over all 52 table-less files reports zero binding-rule findings),
because an invariant nobody can observe is not a constraint.

## D6 — Doc-sync by construction

`acset::doc` extracts the Reference Typing table from the format doc's
verbatim body; `schema_matches_typing_table` compares it row-for-row
with `acset::schema::canonical`. The four new doc cells are worded for
the extractor (source object `scenario_binding`; targets State /
Transition / State / Constraint — no compound `/` cells, no refinement
adjectives), and `canonical()` gains exactly the four morphisms, so the
gate stays green in the same commit that teaches the code the rows.
`CLOSED_OBJECTS` grows to six under Revision 23 (`append_only_variants`);
`kinds.md`'s statement and Model guards grow in the same revision.

## D7 — What deliberately stays out (v1)

- Coverage (`verifies ∩ own-file Constraints ≠ ∅`), the unbound-scenario
  hint, and binding status cells (`draft|confirmed`) — specodelic-pxjn /
  the adoption tickets, not here.
- The scenario card view (`spk graph --view scenario`) — specodelic-a950.
- Cross-file bindings, an event/trigger column, initial-state
  declaration (SCXML alignment) — named future, not specced.
- W3C projections (SCXML compile target, Turtle graph emission) —
  specodelic-3x5l.1/.2.
