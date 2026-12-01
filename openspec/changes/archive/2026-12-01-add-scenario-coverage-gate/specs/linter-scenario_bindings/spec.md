## ADDED Requirements

### Requirement: Every binding verifies a constraint of its own file

The linter SHALL warn `scenario_binding_covers_constraint` on every
binding row whose `verifies` cell cites no Constraint row of the
binding row's own file, and SHALL pass a row whose `verifies` cell
cites at least one such row. The scope is FILE-level (v1, pinned):
citing an unrelated own constraint passes the check by construction;
the linter SHALL NOT attempt requirement-scoped matching (ticket
specodelic-dsyk). The finding is advisory: the warnings channel, exit
0, never an Issue.

#### Scenario: States-only binding warns

- **WHEN** a spec file declares Constraint rows and a binding row whose
  only populated cells are `given`/`asserts`
- **THEN** the lint reports exactly one
  `scenario_binding_covers_constraint` warning naming the scenario
  slug, and exits 0

#### Scenario: A real verifies citation passes

- **WHEN** a binding row's `verifies` cell cites one Constraint row of
  its own file
- **THEN** the lint reports zero coverage warnings for that row

### Requirement: Unbound scenarios are metered as advisory hints

The linter SHALL warn `scenario_binding_unbound_scenario` once for
every `#### Scenario:` heading of a table-carrying file whose slug has
no binding row, and SHALL warn `scenario_binding_table_absent` exactly
once on any file that declares no `### Scenario bindings` table. A file
WITH the table SHALL NOT receive the file-level hint, and a file
WITHOUT the table SHALL NOT receive per-scenario hints. Both are
advisory: the warnings channel, exit 0, never an Issue.

#### Scenario: One bound row for two headings hints once

- **WHEN** a file carries the table with one binding row and declares
  two `#### Scenario:` headings
- **THEN** the lint reports exactly one `scenario_binding_unbound_scenario`
  hint naming the unbound slug and zero file-level hints

#### Scenario: A table-less file hints once

- **WHEN** the linter runs over a corpus of table-less spec files
- **THEN** each file gets exactly one `scenario_binding_table_absent`
  warning and zero per-scenario hints, and the lint exits 0

### Requirement: A binding that claims everything is uninformative

The linter SHALL warn `scenario_binding_uninformative` on a binding
row whose `verifies` cell cites MORE than 40% of the file's Constraint
rows — the pinned comparison is `distinct_cited * 5 > total * 2`, in
integer arithmetic — or whose `on` cell cites EVERY declared
Transition of a non-empty Model; an empty `on` cell never fires. Both
arms together SHALL fire ONE warning naming the scenario. The finding
is advisory: the warnings channel, exit 0, never an Issue.

#### Scenario: Saturated verifies warns

- **WHEN** a file declares one Constraint row and a binding row's
  `verifies` cell cites it
- **THEN** the lint reports exactly one `scenario_binding_uninformative`
  warning naming the scenario

#### Scenario: Every transition cited warns

- **WHEN** a file declares two Transitions and a binding row's `on`
  cell cites both, while `verifies` stays proportionate
- **THEN** the lint reports exactly one `scenario_binding_uninformative`
  warning naming the scenario

#### Scenario: A proportionate binding passes

- **WHEN** a file declares three Constraints and two Transitions, and a
  binding row cites one Constraint in `verifies` and one Transition in
  `on`
- **THEN** the lint reports zero saturation warnings

### Requirement: Coverage findings never gate

None of `scenario_binding_covers_constraint`,
`scenario_binding_unbound_scenario`, `scenario_binding_table_absent`,
or `scenario_binding_uninformative` SHALL ever appear on the issues
channel, SHALL never be counted by `Report::failures`, and SHALL never
trip the strict lint baseline gate or a checker verdict.

#### Scenario: The advisories stay on the warnings channel

- **WHEN** the lint runs a corpus that fires every coverage-gate rule
- **THEN** `issues` carries no scenario-binding finding, `failures()`
  is 0, and every fired rule appears on the warnings channel with exit 0
