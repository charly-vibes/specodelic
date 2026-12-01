## ADDED Requirements

### Requirement: The scenario card view

`spk graph --view scenario <slug>` SHALL render ONE parse-level
projection joining the folded machine with citations highlighted, the
binding's confidence tier, the contract TOML's archetype and test
bindings, and the conform verdict records — derived from the parsed
Spec and graph artifact alone. A slug bound by more than one row SHALL
refuse with a labeled ambiguity error naming every binding file; an
unbound slug SHALL render the labeled `no_projection` element and exit
0.

#### Scenario: One projection per binding row

- **WHEN** the view runs over a corpus whose `### Scenario bindings`
  table binds `renders-card` to a machine with states `s1`/`s2`/`s3`,
  transitions `t1`/`t2`/`t3`, and constraint `c1` — the row claims
  given `s1`, on `t1` and `t2`, asserts `s3`, verifies `c1`
- **THEN** exactly the two exercised transitions and exactly the two
  cited states render highlighted, `t3` and `s2` stay unhighlighted,
  and exactly one precondition frame renders for `c1`

#### Scenario: An unbound slug is labeled, not clean

- **WHEN** the view runs for a slug no binding row carries
- **THEN** the output is the labeled `no_projection` element and the
  command exits 0 — in every format, and regardless of the contracts
  dir (the join key fires before any other input loads)

#### Scenario: An ambiguous slug refuses

- **WHEN** two files each carry a binding row with the same slug
- **THEN** the command exits 2 with a labeled refusal naming every
  binding file — the card projects exactly one binding row, and a
  silent first-pick would lie about which claim rendered

### Requirement: Binding citations highlight the machine; dangling citations draw nothing

A resolved binding cell (`given`/`on`/`asserts`) SHALL highlight its
cited machine element — cited states bold with a dotted claim edge,
exercised transitions' folded edges bold — reusing the states view's
folding conventions. A `verifies` cell SHALL render each cited
constraint as one labeled precondition frame attached to the binding
node, never a machine node. An unresolvable citation SHALL render as a
red-dashed dangling element and SHALL draw no edge and no node.

#### Scenario: A phantom transition id draws no phantom

- **WHEN** a binding row's `on` cell cites `[[f1.ghost]]`, which
  resolves in no file (the fixture may be lint-dirty — the card is
  parse-level)
- **THEN** the output carries a red-dashed dangling element naming
  `f1.ghost` in all three formats, the command exits 0, and no edge
  line and no node declaration exist for `f1.ghost`

### Requirement: Confidence tiers grade every binding row

Each binding row's confidence SHALL grade into one of three pinned
tiers: `unconfirmed` (status absent or `draft`), `confirmed` (status
`confirmed` with no conform evidence for the slug), or `attested`
(status `confirmed` AND at least one conform verdict record for the
slug). The tier SHALL ride the binding row's annotation column in the
edges TSV and the binding node's label and class in dot/mermaid.

#### Scenario: Draft, confirmed, and attested rows grade apart

- **WHEN** one file binds three slugs — one with `status = draft`, one
  with `status = confirmed`, one with `status = confirmed` plus an
  oracle record whose trace walks the declared machine — and the view
  runs with `--oracle` naming that corpus
- **THEN** the draft row renders hatched `[unconfirmed]`, the
  confirmed row renders plain `[confirmed]`, and the attested row
  renders the strongest tier `[attested: permitted 1]`

### Requirement: The contract and verdict layers render or render their labeled absence

The card's contract layers SHALL join by exact contract `id` == slug
over the hh64 contract walk (every `*.toml` under the contracts dir,
root `config.toml` excluded): active contracts contribute the
`archetype` cell and their DISTINCT `[[tests.<runner>]]` entries; an
absent layer SHALL render the labeled `no_archetype` or
`no_test_bindings` element. The conform verdict layer SHALL grade
attestation off `--oracle`, rendering the labeled `no_conform_records`
element absent oracle records.

#### Scenario: Absent layers stay labeled

- **WHEN** the view runs for a slug whose contracts dir binds other
  scenarios only
- **THEN** the output carries the labeled `no_archetype` and
  `no_test_bindings` elements; a matching contract with tests but no
  archetype cell renders the test rows under a `no_archetype` element;
  and with no `--oracle` the verdict layer is the labeled
  `no_conform_records` element

#### Scenario: Broken contract input refuses before output

- **WHEN** `--contracts` names a path that is not a directory, a
  directory with zero contract TOMLs, or a directory holding a
  contract with no `id`
- **THEN** the command exits 2 with a labeled refusal and remediation
  hint, and no card bytes are written

### Requirement: Deterministic scenario card projection

Re-running the view over an unchanged corpus SHALL be byte-identical —
sorted everywhere (machines, claims, dangles, contract rows, verdict
counts), no timestamps, no iteration-order leakage — and nothing is
ever written to the worktree. Exit codes inherit the projection
`exit_code_mapping` (openspec/specs/errors/spec.md): typing violations
are findings (exit 1) riding along as annotation rows, invocation and
refusal errors are exit 2, and `no_projection` is exit 0.

#### Scenario: Byte-stable re-runs

- **WHEN** the view runs twice over an unchanged corpus, in each of
  the three formats
- **THEN** both outputs are byte-identical
