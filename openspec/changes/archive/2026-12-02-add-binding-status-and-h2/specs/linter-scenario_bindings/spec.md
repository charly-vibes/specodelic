# Change: add-binding-status-and-h2

## ADDED Requirements

### Requirement: Binding status stays in the closed vocabulary

The linter SHALL fire `scenario_binding_status_closed` on every
binding row whose optional `status` cell carries a value outside the
closed vocabulary {`draft`, `confirmed`} — the absent cell is
`draft` — and SHALL pass every row whose status is `draft`,
`confirmed`, or absent. The finding names the file, the binding row,
and the offending value; like the other closed vocabularies it is an
Issue on the failure channel, not an advisory.

#### Scenario: A status outside the vocabulary fires

- **WHEN** a binding row carries `status` = `confrimed`
- **THEN** the lint reports one `scenario_binding_status_closed`
  finding naming the file, the binding row id, and the value, and
  exits nonzero

#### Scenario: The closed statuses pass

- **WHEN** one binding row carries `status` = `draft` and another
  carries `status` = `confirmed`, in a table whose declared columns
  include `status`
- **THEN** the lint reports zero `scenario_binding_status_closed`
  findings and zero row-shape findings for both rows

#### Scenario: An absent status passes as draft

- **WHEN** a binding row carries no `status` cell at all
- **THEN** the lint reports zero `scenario_binding_status_closed`
  findings for that row
