# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 27d)
- specodelic-3opi — adopt EGRP Phase-2 in specodelic: ddl gates (close-evidence, citation, provenance) + selftest green + spawned review lane (EGRP Q10 Phase 2) (status: blocked; priority: 2; age: 4d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 14d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 14d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 14d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 4d)
- specodelic-b3jf — native .ddl/specodelic/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 1d)
- specodelic-g69k — [bug] guard-espectacular flaky under parallel contract execution — identical worktree scored 29 then 83 test-failing, 0 on quiet rerun (830 passed) (status: open; priority: 2; age: 13d)
- specodelic-i9th — [change] add-kani-proof-harnesses: Kani proof harnesses for verdict-deciding internals (status: open; priority: 2; age: 18d)
- specodelic-iao8 — [bug] wai binary reinstalls pretender UNPINNED (cargo install pretender), clobbering the repo's 0.10.0 pin (status: open; priority: 2; age: 18d)
- specodelic-ibbx — verify/model-check scratch accumulates ~10G per full-suite run in /tmp/specodelic-verify (status: open; priority: 2; age: 14d)
- specodelic-pyah — Design: Kleisli-Maybe state transitions + explicit Heyting Ver lattice + initiality property test for MEL (status: open; priority: 2; age: 4d)
- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 21d; blocked by: specodelic-mmwd)
- specodelic-v64i — Fleet compliance: bd-hooks chaining in lefthook + root CHANGELOG.md (status: open; priority: 2; age: 29d)
- specodelic-xoz7 — pretender 0.12.0 gate: a new linted-language file makes the gate summary attribute the NEW verdict to an unrelated fingerprint (status: open; priority: 2; age: 15d)
(52 more omitted)

## Blocked / waiting

- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 21d; blocked by: specodelic-mmwd)
- specodelic-aby.1 — TypeScript predicates receive the shared declared value domains (status: deferred; priority: 3; age: 69d; blocked by: specodelic-l8l.10)
- specodelic-aby.2 — Keep TypeScript property manifests aligned with other languages (status: deferred; priority: 3; age: 69d; blocked by: specodelic-aby.1)
- specodelic-aby.3 — Mixed Rust Python and TypeScript runs verify only when complete (status: deferred; priority: 3; age: 69d; blocked by: specodelic-aby.2)
- specodelic-aby.4 — Keep mixed-language execution outcomes consistent during cleanup (status: deferred; priority: 3; age: 69d; blocked by: specodelic-aby.3)
(12 more omitted)

## Next / ready

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 27d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 14d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 14d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 14d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 4d)
(41 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 6f703d86dae85bfaae4f262720cc8aec5b62a3e8 chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11) (2026-12-12T14:21:01Z)
- f20523adba1f9699b06ee53431bc5077169459dd stamp: regenerate release.md + llm.txt for v0.16.0 (specodelic-lf4b.11) (2026-12-11T23:38:01Z)
- 87a4931d956578d9c8589a505963d89e0cd5c3b4 release: v0.16.0 — spk provenance, Revision 24 bindings status, genesis 0.17 (2026-12-11T23:31:39Z)
- 32b1a96da9d974d24b1ae7b19c170b69dd2cb1d9 beads: export closed state — specodelic-9g04 epic + 7 slices closed after add-requirement-provenance shipped (2026-12-11T23:15:21Z)
- 379c80843ace379fb7ba2c9346580e2ce2c7d158 chore: ship-close — corpus count 54, SUMMARY entry for the deployed capability, ledger + fmt (specodelic-9g04 close) (2026-12-11T23:09:03Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 38 commits in the 14-day window link no tracker id or open work-item path: 05017b752e5ef15b6ce9444843a35ee62571b779 (openspec: replace add-intent-decision-record with add-requirement-provenance); 0c434708311502e7aec78db584998c489fde4f6f (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 15ff2dfebe29981283d3c9a218b0e8b4325d82cc (chore: wai session close — scenario trio shipped (pxjn, a950, vkxv), handoff recorded); 2626b9c3718b33195a66093a262c3f6474135bd7 (docs(research): CT expression design — initial algebra, Heyting Ver, Kleisli state transitions); 2e089aa876f300f60c24f16909925d493e2bf79c (feat(specs): wlkt.1 wave-1 — graph-views hub scenarios annotated with bindings); 2e93e63d7d82ca4d453a51fd88d9e3db0c129ef5 (design: scenario bindings via structured spec tables, W3C-grounded (SCXML/SHACL/RDF)); 2f7cd840ff6225b1b0a716ef0bb31350105e8a1b (design revisions from Rule-of-5 review (scenario-bindings proposal)); 3ae2a98996901d9a98e2f9775d51b22035f573a9 (beads: investigation/design tickets from the 2026-12-11 corpus synthesis round); 4121725cc015a6f0e9eb94aefb0465b12deb2af4 (deps: genesis-vibes 0.17 — check_with user_agent, DetectedTool.installed()); 44ea97ef5a1cf774f6c2bc42255f9857b6d99a7b (chore(review): rule-of-5 follow-ups — archived tasks marked done, kinds row-shape wording clarified); 471d0ad188be4ce3866548e5747570b57755f7a4 (feat(lint,specs): Revision 24 — bindings status cell + h2 placement (ebdg, kbrg)); 54313c5a643010a945b4ea234f0a7aa9d89e6445 (feat(wiring): wlkt.2 — scenario-view recipe, byte-stable RED gate, binding-on-touch meter); 5517476f1505f0b2bcb8b2a7ab356349223c1a00 (docs(kaya): capture-gap margin (--limit 200), unblock note, install hint); 5ce8e255a5bfd075b7901c4b996a967cfa288890 (tickets + design: adversarial-evaluation improvements (scenario-bindings initiative)); 5fae2f1f35abead440cad7b7a57c348673afdc06 (chore: refresh model-check scope hashes after slice-6 ci + slice-6 design record); 6e1693cd4d172d93f69480fbcdea9a6ecce5a681 (chore(pins): versions.ddl.toml 0.12.0 → 0.13.0 — completes abcb0114 pin-move (guard script + ci.yml were moved; this file was missed); ddl s4 fleet matrix green); 6ebe5ce2e5840a3d93e7a8c630d71feba84da88d (beads: issue-review fixes for requirement-provenance tickets); 6f703d86dae85bfaae4f262720cc8aec5b62a3e8 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 74faa54145f6de177fca617fd11a7106e7ebd67f (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 7e9b3c07512f0bbdbd76268952d5898a0580756a (chore: wai close — Revision 24 session end handoff); 87a4931d956578d9c8589a505963d89e0cd5c3b4 (release: v0.16.0 — spk provenance, Revision 24 bindings status, genesis 0.17); 8af69a69d361cf2d321fa96a0a3a5d0f3492f095 (research: reconcile intent-context protocols verification (catitas dr-intent-context-protocols) — revised decision-event design); 8b729d9ede003896ff20515c09c4c9a80b773ca8 (chore(openspec): archive add-scenario-bindings via the companion recipe); 937ec3dcb434fad1880365db403a7ca080cc0f28 (research: intent-context addenda — 87% context-dependence, agenda control, professional-protocol tiers (unverified, catitas job 52b7a41f)); 9a8eb20fd4c5389deafd7105ea64b29701de3860 (chore: archive add-binding-status-and-h2 — close ebdg/kbrg, wai run artifacts, model-check report refresh); 9e7269ccaf21bcf828c715f0c3c6b4ce31948b2f (beads: issue-review fixes — files/base_commit/estimate/lane/complexity metadata + content fixes); a6df06868caedfc5b19596de9743cd5d13dcdd04 (research: spk usage across pi/omp/codex traces — intent-recording grounding (5179 invocations, 853 sessions)); aaf6e5fe7e7c92a5e2107b70f1fbf6e31b7f3add (tickets: spec-audit fixes — stale bodies rewritten, vkxv join identity pinned); abcb0114ad7d19baf19f1d3a8b945d2bb26ca8ec (chore(pretender): move the pin to 0.13.0 — latest release, identical counting); bd2eb90e3c8eda4d9802f41c6941580ccfeac537 (tickets: scenario-conformance visualization initiative (lksd, a950, pxjn, wlkt, hh64)); c38d3f29741d185d46574829a4ad7362cb6f1009 (openspec: slim add-intent-decision-record to spk scope, withdraw add-intent-cold-read-gate); ca931d347f36ace22faceb35e41a5efcc097d80f (feat(lint,graph): scenario coverage gate, scenario card, conform reconciliation); cedc5fcbaaf6c5429fe4b6db1f015d37acb7d826 (openspec: propose add-intent-decision-record + add-intent-cold-read-gate — decision-event intent records, blind backbrief, consequence tiers (research 8af69a69)); d4c9079343dae882ed5d843a5762a42f6c2f26bc (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); e5edaa83c295f150b3343c8447810da470119c95 (fix(test): stale envelope_version literal — genesis 0.17 tracks its own version); ebaa619100a1f31d6096b8b2954df5a741266742 (tickets: apply issue-review fixes to scenario-conformance initiative); f54274f6f3b136506e39691a04400ed3bfef3afa (chore: wai session close — tdd-ro5 run complete, handoff recorded); fa33f5eae4ef3c2c7bf795bc46096624b687511a (feat(kaya): backfill git history — record now covers all 1207 commits)
- signal: orphan commits — 38 commits in the 14-day window link no tracker id or open work-item path: 05017b752e5ef15b6ce9444843a35ee62571b779 (openspec: replace add-intent-decision-record with add-requirement-provenance); 0c434708311502e7aec78db584998c489fde4f6f (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 15ff2dfebe29981283d3c9a218b0e8b4325d82cc (chore: wai session close — scenario trio shipped (pxjn, a950, vkxv), handoff recorded); 2626b9c3718b33195a66093a262c3f6474135bd7 (docs(research): CT expression design — initial algebra, Heyting Ver, Kleisli state transitions); 2e089aa876f300f60c24f16909925d493e2bf79c (feat(specs): wlkt.1 wave-1 — graph-views hub scenarios annotated with bindings); 2e93e63d7d82ca4d453a51fd88d9e3db0c129ef5 (design: scenario bindings via structured spec tables, W3C-grounded (SCXML/SHACL/RDF)); 2f7cd840ff6225b1b0a716ef0bb31350105e8a1b (design revisions from Rule-of-5 review (scenario-bindings proposal)); 3ae2a98996901d9a98e2f9775d51b22035f573a9 (beads: investigation/design tickets from the 2026-12-11 corpus synthesis round); 4121725cc015a6f0e9eb94aefb0465b12deb2af4 (deps: genesis-vibes 0.17 — check_with user_agent, DetectedTool.installed()); 44ea97ef5a1cf774f6c2bc42255f9857b6d99a7b (chore(review): rule-of-5 follow-ups — archived tasks marked done, kinds row-shape wording clarified); 471d0ad188be4ce3866548e5747570b57755f7a4 (feat(lint,specs): Revision 24 — bindings status cell + h2 placement (ebdg, kbrg)); 54313c5a643010a945b4ea234f0a7aa9d89e6445 (feat(wiring): wlkt.2 — scenario-view recipe, byte-stable RED gate, binding-on-touch meter); 5517476f1505f0b2bcb8b2a7ab356349223c1a00 (docs(kaya): capture-gap margin (--limit 200), unblock note, install hint); 5ce8e255a5bfd075b7901c4b996a967cfa288890 (tickets + design: adversarial-evaluation improvements (scenario-bindings initiative)); 5fae2f1f35abead440cad7b7a57c348673afdc06 (chore: refresh model-check scope hashes after slice-6 ci + slice-6 design record); 6e1693cd4d172d93f69480fbcdea9a6ecce5a681 (chore(pins): versions.ddl.toml 0.12.0 → 0.13.0 — completes abcb0114 pin-move (guard script + ci.yml were moved; this file was missed); ddl s4 fleet matrix green); 6ebe5ce2e5840a3d93e7a8c630d71feba84da88d (beads: issue-review fixes for requirement-provenance tickets); 6f703d86dae85bfaae4f262720cc8aec5b62a3e8 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 74faa54145f6de177fca617fd11a7106e7ebd67f (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 7e9b3c07512f0bbdbd76268952d5898a0580756a (chore: wai close — Revision 24 session end handoff); 87a4931d956578d9c8589a505963d89e0cd5c3b4 (release: v0.16.0 — spk provenance, Revision 24 bindings status, genesis 0.17); 8af69a69d361cf2d321fa96a0a3a5d0f3492f095 (research: reconcile intent-context protocols verification (catitas dr-intent-context-protocols) — revised decision-event design); 8b729d9ede003896ff20515c09c4c9a80b773ca8 (chore(openspec): archive add-scenario-bindings via the companion recipe); 937ec3dcb434fad1880365db403a7ca080cc0f28 (research: intent-context addenda — 87% context-dependence, agenda control, professional-protocol tiers (unverified, catitas job 52b7a41f)); 9a8eb20fd4c5389deafd7105ea64b29701de3860 (chore: archive add-binding-status-and-h2 — close ebdg/kbrg, wai run artifacts, model-check report refresh); 9e7269ccaf21bcf828c715f0c3c6b4ce31948b2f (beads: issue-review fixes — files/base_commit/estimate/lane/complexity metadata + content fixes); a6df06868caedfc5b19596de9743cd5d13dcdd04 (research: spk usage across pi/omp/codex traces — intent-recording grounding (5179 invocations, 853 sessions)); aaf6e5fe7e7c92a5e2107b70f1fbf6e31b7f3add (tickets: spec-audit fixes — stale bodies rewritten, vkxv join identity pinned); abcb0114ad7d19baf19f1d3a8b945d2bb26ca8ec (chore(pretender): move the pin to 0.13.0 — latest release, identical counting); bd2eb90e3c8eda4d9802f41c6941580ccfeac537 (tickets: scenario-conformance visualization initiative (lksd, a950, pxjn, wlkt, hh64)); c38d3f29741d185d46574829a4ad7362cb6f1009 (openspec: slim add-intent-decision-record to spk scope, withdraw add-intent-cold-read-gate); ca931d347f36ace22faceb35e41a5efcc097d80f (feat(lint,graph): scenario coverage gate, scenario card, conform reconciliation); cedc5fcbaaf6c5429fe4b6db1f015d37acb7d826 (openspec: propose add-intent-decision-record + add-intent-cold-read-gate — decision-event intent records, blind backbrief, consequence tiers (research 8af69a69)); d4c9079343dae882ed5d843a5762a42f6c2f26bc (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); e5edaa83c295f150b3343c8447810da470119c95 (fix(test): stale envelope_version literal — genesis 0.17 tracks its own version); ebaa619100a1f31d6096b8b2954df5a741266742 (tickets: apply issue-review fixes to scenario-conformance initiative); f54274f6f3b136506e39691a04400ed3bfef3afa (chore: wai session close — tdd-ro5 run complete, handoff recorded); fa33f5eae4ef3c2c7bf795bc46096624b687511a (feat(kaya): backfill git history — record now covers all 1207 commits)

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-14T15:46:15Z | fresh | none |
| git | present | 2026-12-12T14:21:01Z | fresh | none |
| openspec | present | 2026-12-11T22:29:21Z | fresh | none |
| whisper | present | 2026-12-11T19:28:13Z | fresh | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-15T02:39:01Z; per-source observed_at and staleness are listed above.
