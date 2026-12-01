# Change: Add scenario bindings — a structured scenario→model table (Revision 23)

## Why

687 scenarios are EARS-shaped prose (`#### Scenario:` + WHEN/THEN bullets).
The Model layer (States, Transitions+guards) and Constraints are structured.
Nothing links them, so "does this scenario comply with the constraints?" is
answered by reading prose against tables. Matching prose to model elements
(NLP-style) is fragile and violates the format's own rule: views derive
from artifacts, never from prose. The lexicon already exists — entities are
State/Constraint rows, actions are Transition rows; what is missing is the
scenario→model binding **as data** (design note:
`.wai/resources/research/2026-12-01-scenario-bindings-w3c-design.md`,
ticket specodelic-lksd).

## What Changes

- **Format Revision 23** (`openspec/specs/specodelic/spec.md`, edited in
  place per the format-revision precedent):
  - The closed object set grows 5 → 6: a new `scenario_binding` row kind
    (one row per bound scenario, `id` cell = the scenario slug).
  - The Reference Typing table gains four rows, all own-file scoped:
    `given` → State, `on` → Transition, `asserts` → State, `verifies` →
    Constraint. All four are optional cells; a binding row may bind any
    subset.
  - The slug canonicalization is pinned in ONE place: the algorithm
    espectacular's `slugify` already applies (lowercase alphanumerics
    kept; every run of non-alphanumeric characters → one hyphen; leading
    and trailing hyphens trimmed) — spk and espectacular cannot drift.
  - The outbound-leaf paragraph extends: the four binding fields are
    outbound leaves joining no reachability path and no acyclic edge set,
    and `single_root_reachable`'s scope stays the four classic row kinds —
    binding rows are claims ABOUT a file's machine, not nodes OF it.
- **`openspec/specs/kinds/spec.md`**: statement grows five → six schema
  objects; new `scenario_binding_row_shape` constraint (base fields
  exactly `{id}`, the rest the four typed reference columns) + its
  deriving properties, under the file's own Revision heading.
- **New checker capability** `linter-scenario_bindings` (lands through
  this change's delta + companion archive):
  - `scenario_binding_targets_declared_scenario`: every binding row's id
    must slugify-match exactly one `#### Scenario:` heading in the same
    file — no silent no-op bindings.
  - `scenario_binding_refs_own_file`: every `[[link]]` in a binding row's
    four reference cells must resolve in the binding row's own file —
    the view projects one file's machine; a foreign frame has no
    lifeline (cross-file stays future).
  - **Lazy resolution**: both rules (and every other checker) walk binding
    rows only in files that carry a `### Scenario bindings` table — a
    file without the table has opted out; zero new findings corpus day 0.
- **Parser**: `Spec` gains `scenario_bindings: Vec<Row>`; a
  `### Scenario bindings` markdown table parses under the same row
  discipline as the other tables; the parser also records each
  `#### Scenario:` heading's slug (a structural heading fact, the
  slug rule's join key — prose is still never parsed).
- **Schema-as-data**: `acset::schema::canonical` gains the four morphisms
  and the sixth object; `row_shape`'s base-field table gains
  `scenario_binding`; `schema_matches_typing_table` keeps the doc and the
  code in lockstep by construction.

## Impact

- Specs: `openspec/specs/specodelic/spec.md` (Revision 23, in place),
  `openspec/specs/kinds/spec.md` (in place), new
  `openspec/specs/linter-scenario_bindings/spec.md` (via this change's
  delta + `just archive-change id=add-scenario-bindings`).
- Code: `src/spec.rs` (IR + parse), `src/acset/schema.rs` (canonical),
  `src/acset/instance.rs` (sixth object), `src/acset/doc.rs` (doc reader
  accepts the new cells), `src/lint/row_shape.rs` (base fields),
  `src/lint/rules.rs` / `src/lint/mod.rs` (new rule family, lazy walk),
  `src/guide.rs` (schema export grows; revision constant → 23).
- Consumers unchanged: `total_refs`/`ref_kind_compatible` enforce the new
  cells generically through the Schema-as-data (zero new id-resolution
  code). Coverage and the unbound-scenario hint stay in
  specodelic-pxjn's scope. The scenario card view stays in a950's scope.
