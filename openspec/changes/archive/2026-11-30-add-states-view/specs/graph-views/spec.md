## ADDED Requirements

### Requirement: Folded per-file state-machine view

`spk graph --view states` SHALL render per owning file one state-machine
subgraph in which each transition's `transitions.from`, `transitions.to`,
and `transitions.guard` edge rows collapse onto ONE solid labeled edge
(`transition id (guard citations)`), with canonical node ids throughout
and no raw field edges exposed.

#### Scenario: Transitions fold to labeled edges

- **WHEN** the corpus carries a transition `f1.t1` from `f1.s1` to
  `f1.s2` guarded by `[[f1.c1]]`
- **THEN** the view renders one solid edge
  `f1.s1 -->|"f1.t1 (f1.c1)"| f1.s2` and no `transitions.from` field
  edge

#### Scenario: One subgraph per owning file

- **WHEN** two files each carry transitions
- **THEN** the view renders two subgraphs, each grouping its own file's
  transitions, with cross-file state references still resolving to the
  same node

### Requirement: Distinct-source fan-in

A state's `(fan-in N)` node suffix SHALL count DISTINCT source
transitions (specodelic-3xc): a transition whose from- and to-edges land
on the same state counts once.

#### Scenario: Self-loop counts once

- **WHEN** one transition's from- and to-edges both target the same
  state, and a second transition also enters it
- **THEN** the state renders `(fan-in 2)`, not 3

### Requirement: Violations and dangling references annotate, never silently clean

Typing violations SHALL render as red-dashed annotated elements;
dangling references (an unresolvable guard or from/to cell) SHALL render
as red-dashed dangling elements naming the unresolved target, and a
half-folded transition SHALL draw no solid edge and no phantom state node
(specodelic-szen).

#### Scenario: Slice render annotates the dangling guard

- **WHEN** the view runs over a slice where a transition's guard citation
  does not resolve
- **THEN** the output carries a red-dashed dangling element naming the
  unresolved target, and the folded edge draws no unguarded arrow

#### Scenario: Undeclared target state draws no phantom

- **WHEN** a transition's `to` cell names a state the file never declares
- **THEN** the machine renders no blank-named state node and no
  pass-through edge; the dangling element carries the event

### Requirement: Empty and deterministic projection

A corpus with no transition edges SHALL render the labeled `no_states`
element and exit 0; re-running over an unchanged corpus SHALL be
byte-identical; exit codes otherwise inherit the projection mapping
(openspec/specs/errors/spec.md `exit_code_mapping`).

#### Scenario: Transition-free corpus

- **WHEN** the view runs over a corpus whose artifact carries no
  transition edges
- **THEN** the output is the labeled `no_states` element and the command
  exits 0

#### Scenario: Byte-stable re-runs

- **WHEN** the view runs twice over an unchanged corpus
- **THEN** both outputs are byte-identical
