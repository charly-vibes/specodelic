# Design: add-conform-reconciliation

Decisions this change pins (each with the alternative it rejects).

## D1 — The join is corpus-wide and EXACT

A record's `id` equals a declared `#### Scenario:` slug by exact string
equality — never fuzzy, prefix, suffix, or case-insensitive
(spec-audit GAP-1 is pinned: join-by-convention, not silence). The join
is corpus-wide, not per-file: a record binds the file that DECLARES its
slug, so the pass runs ONCE over the whole corpus (a per-file family
would double-report orphans — every table-less file would "not declare"
the same record). A record joining nothing is itself the finding
(`scenario_reconciliation_orphan_record`), attributed to the records
ledger (`<conform-records>`), because an orphan has no owning file.

Rejected alternative: normalizing ids before the join (lowercasing,
trimming) — any normalization is a hidden fuzzy match; the pinned
canonicalization belongs to SLUGS (heading → slug via `slugify`), not to
record ids, which the oracle wrote and conform keys verbatim.

## D2 — Records reach the lint path through a process-local carrier

`spk lint --conform-records <jsonl>` reads and parses the file through
conform's OWN `parse_corpus` — one parser, never a second; malformed
lines, unknown fields, and duplicate ids are conform's labeled
refusals, re-emitted by the lint CLI as an exit-2 invocation refusal
BEFORE anything is linted (a malformed ledger never half-reconciles).

The parsed records are installed via `lint::set_conform_records` and
cleared when `cmd_lint` returns (one CLI invocation = one process). The
carrier exists ONLY because `cmd_lint`'s signature lives in
`src/commands/corpus.rs` — a file concurrently edited by another
ticket — so widening the lint CLI's parameter list was not available;
the engine exposes the explicit `lint_corpus_records(specs, records)`
seam, which the carrier feeds and tests drive directly (no test ever
touches process state, so parallel test runs cannot bleed findings).

Rejected alternative: a lint_all signature change — it would break
every `cmd_lint`/`corpus_scoped_report` call site in the frozen file.

## D3 — Ledgers only: no conform verdict duplication

The comparison is SET arithmetic over the two ledgers: exercised =
the record's distinct trimmed `trace[].action` strings (the same trim
discipline as conform's action matching); claim = the binding row's
`on` cell resolved to own-file Transition ids (the shared
`cited_own_transitions` walk pxjn's guard already reads through). A
trace touching an UNDECLARED transition is already conform's
indictment (`undeclared_action`); this checker never re-reports
conform's verdicts — the divergence finding is about the CLAIM omitting
what the EVIDENCE touches, whatever the model thinks of the transition.

Rejected alternative: invoking conform's classifier inside lint — a
lint pass reading compiled artifacts would reorder the gate lattice
(lint runs before compile) and double-report verdicts lint must never
own.

## D4 — Advisory only, skipped when absent

All three rules ride the warnings channel (exit 0, never `issues`) —
the lint baseline gate reads `issues` only, so a divergent ledger can
never fail a stage. With no records the checker is SKIPPED entirely:
no records ⇒ no findings, never fabricated (pinned acceptance — an
absent ledger is absence of evidence, not evidence of cleanliness).
`RULE_TABLE` grows the three semantics with the "fires only when
`spk lint --conform-records` supplies records" qualifier; the catalog
fixture test exempts them the way it exempts the pack rules (rules
that cannot fire from a text-only corpus), with their coverage
contract owned by `tests::scenario_reconciliation`.

## D5 — Composition, not overlap, with pxjn's family

pxjn's `scenario_binding_unbound_scenario` hint speaks in the CLAIMS
ledger (a slug without a row, records or no records). This checker's
`scenario_reconciliation_missing_binding` speaks only when records
supply evidence for that slug — the two advisories name different
remediations (adopt the table vs. the evidence already exercises the
scenario). A record joining a slug WITH a row skips the pxjn surface
entirely; the divergence rule is the only voice for on-set coverage.

## D6 — What deliberately stays out (v1)

- NO prose-similarity checking between scenario text and bindings —
  drift is detected via evidence, not NLP (pinned anti-goal).
- NO status/tier coupling: a clean reconciliation on a
  `status=confirmed` binding is the scenario card's top confidence
  tier, but ticket specodelic-a950 computes its tier from the records
  directly; this checker only enforces, never couples.
- NO re-reporting of conform verdicts (D3), and NO auto-remediation —
  the finding names the scenario, the binding row, and the record; the
  fix belongs to the author.
- Cross-file binding rows stay a named future (Revision 23's own-file
  scope); reconciliation follows the same scoping.
