## ADDED Requirements

### Requirement: Cross-machine precedence view

`spk graph --view precedence` SHALL render every cross-file guard edge
whose target is a State as one precedence arrow from the target state's
owning file to the guarded transition's owning file, labeled with the
target state id and the guarded transition id, derived from the graph
artifact alone.

#### Scenario: State guards render as precedence arrows

- **WHEN** the corpus carries `orchestrate.start_lint` guarded by
  `[[specodelic.parsed]]` and `refactor.analyze` guarded by
  `[[graph.queryable]]`
- **THEN** the view renders lifelines for specodelic, orchestrate,
  graph, and refactor, with an arrow specodelic→orchestrate labeled
  `reaches parsed — start_lint may fire` and an arrow graph→refactor
  labeled `reaches queryable — analyze may fire`

#### Scenario: Raw edge flip is auditable

- **WHEN** the precedence view is rendered next to `--format edges`
- **THEN** every arrow's label names the guarded transition id and the
  target state id of exactly one recorded `transitions.guard` edge row

### Requirement: Constraint-target guards render as frames, never arrows

A cross-file guard whose target is a Constraint SHALL render as a labeled
precondition frame on the guarded file's lifeline, never as a precedence
arrow — a Constraint citation asserts an invariant holds, which has no
position in time.

#### Scenario: Rename's checker citations are frames

- **WHEN** the view renders over the live corpus (rename's accept/reject
  transitions guard on `linter.graph_shape.acyclic` and
  `linter.referential_integrity.ref_resolves`)
- **THEN** rename's lifeline carries two precondition frames naming the
  checker constraints, and no arrow between rename and either linter file

### Requirement: Dangling guards annotate, never silently clean

A cross-file guard whose target does not resolve in the rendered corpus
SHALL render as a red-dashed annotation element naming the unresolved
target (specodelic-szen contract class) — a slice render never reads as
if a guard were absent.

#### Scenario: Slice render annotates the missing target

- **WHEN** the view runs over a slice containing `refactor` but not
  `graph`
- **THEN** the output carries a red-dashed dangling element naming
  `graph.queryable`, and refactor's lifeline shows no precedence arrow
  for the unresolvable guard

### Requirement: Deterministic precedence projection

A corpus with zero cross-file guards SHALL render the labeled
`no_precedence` element and exit 0; re-running over an unchanged corpus
SHALL be byte-identical. The view otherwise inherits the projection
exit-code mapping (openspec/specs/errors/spec.md `exit_code_mapping`):
typing violations are findings (exit 1) riding along as annotation rows,
a nonexistent path is an invocation error (exit 2).

#### Scenario: Guard-free corpus

- **WHEN** the view runs over a corpus whose guard edges are all
  same-file
- **THEN** the output is the labeled `no_precedence` element and the
  command exits 0

#### Scenario: Precedence byte-stable re-runs

- **WHEN** the view runs twice over an unchanged corpus
- **THEN** both outputs are byte-identical
