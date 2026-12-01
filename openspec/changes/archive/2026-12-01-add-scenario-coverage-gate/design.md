# Design: the scenario coverage gate (specodelic-pxjn)

## Context

The scenario-bindings family (`lint_scenario_bindings_family`) already
walks binding rows lazily — only in files carrying the
`### Scenario bindings` table — and owns two labeled rules on the
issues channel. pxjn adds three ADVISORY rules to the same family.
`Report.warnings` is rendered on the success envelope's warnings
channel (exit 0, never counted by `Report::failures`), so all three
push onto `report.warnings` directly inside the family.

## Goals / Non-Goals

- Goals: per-file coverage signal, an adoption meter, a saturation
  guard; zero hard failures; zero double-reporting with the generic
  reference rules.
- Non-Goals (pinned): requirement-scoped constraint matching (ticket
  specodelic-dsyk); cross-file bindings; any change to the issues
  channel; widening coverage beyond the binding row's own file.

## Decisions

### D1. One shared citation walk

`cites_own_row(spec, target, id)` is the only join: bare `id`,
`<intent-id>.id`, or a member of either. `cited_own_constraints` /
`cited_own_transitions` return the DISTINCT cited row ids per binding
cell. Coverage reads `cited_own_constraints(row, "verifies").is_empty()`;
the saturation guard reads its size against the file's Constraint row
count and `cited_own_transitions(row, "on")` against the declared
Transition count.

### D2. The 40% threshold as named integer arithmetic

`UNINFORMATIVE_VERIFIES_NUMERATOR = 5`, `UNINFORMATIVE_VERIFIES_DENOMINATOR
= 2`; the comparison is `distinct_cited * 5 > total * 2` (strictly
MORE than 40%, exact at 40%). Integer-only, so the semantics line can
pin it verbatim. Small-file behavior is derived, not special-cased:
total ∈ {1, 2} makes any citation saturating; total = 3 makes one
citation clean; the boundary stays one comparison.

### D3. The rollout meter replaces the zero-findings day 0

lksd's lazy walk returned early on a table-less file. pxjn keeps the
early return but emits exactly ONE file-level `scenario_binding_table_absent`
hint first. Files WITH the table get per-scenario
`scenario_binding_unbound_scenario` hints instead — never both. The
hints warn on every spec file until adoption, so every test surface
whose contract was "zero warnings" exempts the two hint rule ids
through one classifier, `lint::is_scenario_coverage_hint`. The
coverage and saturation advisories are NOT hints and are never exempt —
they only fire where a table lives.

### D4. Warnings channel placement

The family runs per file inside `lint_one` (the envelope path) —
warnings survive. The engine-side `referential_findings` entry point
returns `issues` only; the hints and advisories deliberately do not
appear there, matching the checker-verdict contract: advisories never
gate, so they never belong in a checker's issue list.

## Risks / Trade-offs

- File-scope precision (accepted v1 weakness): an unrelated own
  constraint silences coverage. Pinned as the anti-goal; dsyk owns the
  fix.
- Hint volume: one warning per table-less file is deliberate — it is
  the meter. Baseline and gates stay green because they read `issues`.

## Migration Plan

None — additive rules on an advisory channel.

## Open Questions

None; threshold and comparison are pinned by ticket.
