## ADDED Requirements

### Requirement: Binding slugs name declared scenarios

The linter SHALL fire `scenario_binding_targets_declared_scenario` on
every binding row whose `id` is not the slug — under the one pinned
canonicalization (lowercase alphanumerics; every non-alphanumeric run
→ one hyphen; edge hyphens trimmed) — of exactly one `#### Scenario:`
heading in the binding row's own file, and SHALL pass a row whose id
matches exactly one such heading.

#### Scenario: Slug without a heading fires

- **WHEN** a spec file declares `#### Scenario: renders folded machines`
  and a binding row whose id is `renders-folded-machines-typo`
- **THEN** the lint reports one `scenario_binding_targets_declared_scenario`
  finding naming the file and the binding row id, and exits nonzero

#### Scenario: Exactly one match passes

- **WHEN** the file declares `#### Scenario: renders folded machines`
  and a binding row whose id is `renders-folded-machines`
- **THEN** the lint reports zero scenario-binding findings for that row

#### Scenario: Ambiguous slug fires once

- **WHEN** the file declares two `#### Scenario:` headings that slugify
  to the same slug, and a binding row whose id is that slug
- **THEN** the lint reports exactly one
  `scenario_binding_targets_declared_scenario` finding naming the
  binding row and both headings — never a silent double-bind

### Requirement: Binding references stay in the owning file

The linter SHALL fire `scenario_binding_refs_own_file` on every
`[[link]]` in a binding row's `given`/`on`/`asserts`/`verifies` cell
that resolves only in a file other than the binding row's own file, and
SHALL pass a cell whose targets all resolve in the owning file.

#### Scenario: Foreign frame fires

- **WHEN** a binding row's `on` cell cites `[[other.capability.row]]`
  and no row with that id exists in the binding row's own file
- **THEN** the lint reports one `scenario_binding_refs_own_file` finding
  naming the binding row, the column, and the foreign target

#### Scenario: Own-file citation passes

- **WHEN** a binding row's `verifies` cell cites
  `[[own.capability.constraint_row]]` and that row is declared in the
  same file
- **THEN** the lint reports zero own-file findings for that cell

### Requirement: Binding rows are walked only where the table lives

The linter SHALL walk binding rows only in files that carry a
`### Scenario bindings` table: a file without the table parses zero
binding rows and SHALL produce zero scenario-binding findings — a
table-less file has opted out, and adoption is per file.

#### Scenario: Table-less corpus stays silent

- **WHEN** the linter runs over the corpus's 52 spec files, none of
  which carries a `### Scenario bindings` table
- **THEN** zero `scenario_binding_targets_declared_scenario` and zero
  `scenario_binding_refs_own_file` findings are reported, exit 0

#### Scenario: Table-carrying file is fully walked

- **WHEN** one file carries the table with one slug violation and one
  foreign reference
- **THEN** exactly those two findings are reported for that file, and
  the other 51 files stay silent
