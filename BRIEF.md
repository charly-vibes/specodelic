# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 36d)
- specodelic-3opi — adopt EGRP Phase-2 in specodelic: ddl gates (close-evidence, citation, provenance) + selftest green + spawned review lane (EGRP Q10 Phase 2) (status: blocked; priority: 2; age: 13d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 23d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 23d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 23d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 13d)
- specodelic-b3jf — native .ddl/specodelic/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 10d)
- specodelic-g69k — [bug] guard-espectacular flaky under parallel contract execution — identical worktree scored 29 then 83 test-failing, 0 on quiet rerun (830 passed) (status: open; priority: 2; age: 22d)
- specodelic-i9th — [change] add-kani-proof-harnesses: Kani proof harnesses for verdict-deciding internals (status: open; priority: 2; age: 27d)
- specodelic-iao8 — [bug] wai binary reinstalls pretender UNPINNED (cargo install pretender), clobbering the repo's 0.10.0 pin (status: open; priority: 2; age: 27d)
- specodelic-ibbx — verify/model-check scratch accumulates ~10G per full-suite run in /tmp/specodelic-verify (status: open; priority: 2; age: 23d)
- specodelic-pyah — Design: Kleisli-Maybe state transitions + explicit Heyting Ver lattice + initiality property test for MEL (status: open; priority: 2; age: 13d)
- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 30d; blocked by: specodelic-mmwd)
- specodelic-v64i — Fleet compliance: bd-hooks chaining in lefthook + root CHANGELOG.md (status: open; priority: 2; age: 38d)
- specodelic-xoz7 — pretender 0.12.0 gate: a new linted-language file makes the gate summary attribute the NEW verdict to an unrelated fingerprint (status: open; priority: 2; age: 24d)
(52 more omitted)

## Blocked / waiting

- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 30d; blocked by: specodelic-mmwd)
- specodelic-aby.1 — TypeScript predicates receive the shared declared value domains (status: deferred; priority: 3; age: 78d; blocked by: specodelic-l8l.10)
- specodelic-aby.2 — Keep TypeScript property manifests aligned with other languages (status: deferred; priority: 3; age: 78d; blocked by: specodelic-aby.1)
- specodelic-aby.3 — Mixed Rust Python and TypeScript runs verify only when complete (status: deferred; priority: 3; age: 78d; blocked by: specodelic-aby.2)
- specodelic-aby.4 — Keep mixed-language execution outcomes consistent during cleanup (status: deferred; priority: 3; age: 78d; blocked by: specodelic-aby.3)
(12 more omitted)

## Next / ready

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 36d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 23d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 23d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 23d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 13d)
(41 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- a27ff5acc5dc430f8b9d5608d72f88d05b518b21 beads: close specodelic-t61f (2026-12-24T20:49:42Z)
- 7c5d60344ac19cc5dc48cdfcec722dd05c826d0d Merge pull request #35 from charly-vibes/fix/t61f-relocated-hooks (2026-12-24T20:45:48Z)
- 0e9e0fbc8339fd547f2fc60071342b390cb9c95e chore(pretender): baseline the sibling-blockers test fixture (specodelic-t61f) (2026-12-24T20:16:27Z)
- bdb4f8de07e0dfdf9be0f01b766581ca1db25808 beads: claim specodelic-t61f (2026-12-24T19:43:20Z)
- 578c5c4e97bd09e0af2447180f96ceaf46fbac08 fix(guards): sibling-blockers resolves the beads hooks dir from the store file (specodelic-t61f) (2026-12-24T19:43:19Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 42 commits in the 14-day window link no tracker id or open work-item path: 05017b752e5ef15b6ce9444843a35ee62571b779 (openspec: replace add-intent-decision-record with add-requirement-provenance); 099ead9c153604e596b10f0a8e3f17bec25a1f69 (fix(ci): install pretender into the global default environment); 0c434708311502e7aec78db584998c489fde4f6f (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 1447c78c61c282101d832873d54d2d1fc63b0ab2 (fix(deps): update past RUSTSEC advisories and yanked serde); 1514144091e25e1c0691e78f097804ffb527199d (fix(ci): POSIX separators in the companion report; provision shims via ddl sync); 217b9395d1c14da7aa5efdaf4a0da84ec1fc8f4f (fix(ci): propagate the 0.16.0 bump; rustfmt on MSRV; unix-gate the archive guard); 24d56c358295dbac8a39c13fff5dd12ed8a974d1 (fix(ci): UTF-8 meter stdout; provision restores install after shim hygiene); 2626b9c3718b33195a66093a262c3f6474135bd7 (docs(research): CT expression design — initial algebra, Heyting Ver, Kleisli state transitions); 3ae2a98996901d9a98e2f9775d51b22035f573a9 (beads: investigation/design tickets from the 2026-12-11 corpus synthesis round); 4121725cc015a6f0e9eb94aefb0465b12deb2af4 (deps: genesis-vibes 0.17 — check_with user_agent, DetectedTool.installed()); 4afe55b4eed02a38bd5de1ce51c475982ddde279 (chore: fleet pin flip - ddl 0.14.1 (DULCE-DE-LECHE v0.14.1 pickup)); 5fae2f1f35abead440cad7b7a57c348673afdc06 (chore: refresh model-check scope hashes after slice-6 ci + slice-6 design record); 5fbdfdae61b89a0b342c126404ee6e50911d82af (fix(tests): kernel reference pins UTF-8 stdio); 6ae5071ea4b1e91c58589be7b15deb41791fb426 (fix(ci): remove image-borne pretender binaries; assert the resolved pin in provision); 6ebe5ce2e5840a3d93e7a8c630d71feba84da88d (beads: issue-review fixes for requirement-provenance tickets); 6f703d86dae85bfaae4f262720cc8aec5b62a3e8 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 74faa54145f6de177fca617fd11a7106e7ebd67f (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 79eaa5c2f9f017256eb0377dd827379a1f323aa7 (chore(record): capture frontier - pin-flip session); 87a4931d956578d9c8589a505963d89e0cd5c3b4 (release: v0.16.0 — spk provenance, Revision 24 bindings status, genesis 0.17); 8af69a69d361cf2d321fa96a0a3a5d0f3492f095 (research: reconcile intent-context protocols verification (catitas dr-intent-context-protocols) — revised decision-event design); 8c03fd95e331a8209d3ecd0ce89d067493231da4 (chore(ddl): relocate tool state into .ddl/); 937ec3dcb434fad1880365db403a7ca080cc0f28 (research: intent-context addenda — 87% context-dependence, agenda control, professional-protocol tiers (unverified, catitas job 52b7a41f)); 9ca1b2316df25555c582ac01981f6a09631bd2d4 (fix(ci): rebuild the runner's ~/.ddl from the lock in provision); 9e7269ccaf21bcf828c715f0c3c6b4ce31948b2f (beads: issue-review fixes — files/base_commit/estimate/lane/complexity metadata + content fixes); a3c61583a9d44772ea495a2fd6bd3fa6e2b7aa74 (fix(ci): cross-platform job timeout 20 -> 40 minutes); a6df06868caedfc5b19596de9743cd5d13dcdd04 (research: spk usage across pi/omp/codex traces — intent-recording grounding (5179 invocations, 853 sessions)); aa652830e88c741b0ebc0f5447e209c813cf5708 (chore: relock the ddl entry at 0.14.1 (sync --locked refuses drifted locks)); ad9e82431d346fa90c37f898a09b9b73d55be015 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); c38d3f29741d185d46574829a4ad7362cb6f1009 (openspec: slim add-intent-decision-record to spk scope, withdraw add-intent-cold-read-gate); c71a4f4cb8d39a64e3a43224075dd7a78978574c (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); cd8930429e770ca972703e84a35b75504754978f (fix(ci): assert the provisioned pretender through the shim path); cedc5fcbaaf6c5429fe4b6db1f015d37acb7d826 (openspec: propose add-intent-decision-record + add-intent-cold-read-gate — decision-event intent records, blind backbrief, consequence tiers (research 8af69a69)); d4c9079343dae882ed5d843a5762a42f6c2f26bc (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); d734cdf8a4975c358cc18022995beadea10a8998 (chore(pretender): re-baseline under 0.13.0 counting); e213352cb5671eded0e0ff8b3174b633607846c7 (chore: micro-pass follow-up - add .wai symlink for released wai); e3bde19ca91346d378091e71e06070ea005be037 (chore: declare the tool environment (DDL-5e98.1.13 canary)); e5edaa83c295f150b3343c8447810da470119c95 (fix(test): stale envelope_version literal — genesis 0.17 tracks its own version); ebc0f39753d323e86af0d4627562d9f03a9d5ced (chore: retrigger CI (the previous attempt checked out a stale merge ref computed before the rebase)); ef6188da09e0234b8af89100a1c06d7622ceaab8 (chore: convert CI to the lock and retire the cargo-run gate workaround (DDL-5f0m)); f7c566e57648307a211d1d2e31f026e018cf7574 (fix(contracts): model-check goes through cargo --bin spk; kaya pin reads the lock); f9e82dccd107c4cb82a32f39468f027e5c806f32 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); fb7255ee6678321690a933854899ca60518819eb (fix(ci): bootstrap artifact name must match the release version)
- signal: orphan commits — 42 commits in the 14-day window link no tracker id or open work-item path: 05017b752e5ef15b6ce9444843a35ee62571b779 (openspec: replace add-intent-decision-record with add-requirement-provenance); 099ead9c153604e596b10f0a8e3f17bec25a1f69 (fix(ci): install pretender into the global default environment); 0c434708311502e7aec78db584998c489fde4f6f (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 1447c78c61c282101d832873d54d2d1fc63b0ab2 (fix(deps): update past RUSTSEC advisories and yanked serde); 1514144091e25e1c0691e78f097804ffb527199d (fix(ci): POSIX separators in the companion report; provision shims via ddl sync); 217b9395d1c14da7aa5efdaf4a0da84ec1fc8f4f (fix(ci): propagate the 0.16.0 bump; rustfmt on MSRV; unix-gate the archive guard); 24d56c358295dbac8a39c13fff5dd12ed8a974d1 (fix(ci): UTF-8 meter stdout; provision restores install after shim hygiene); 2626b9c3718b33195a66093a262c3f6474135bd7 (docs(research): CT expression design — initial algebra, Heyting Ver, Kleisli state transitions); 3ae2a98996901d9a98e2f9775d51b22035f573a9 (beads: investigation/design tickets from the 2026-12-11 corpus synthesis round); 4121725cc015a6f0e9eb94aefb0465b12deb2af4 (deps: genesis-vibes 0.17 — check_with user_agent, DetectedTool.installed()); 4afe55b4eed02a38bd5de1ce51c475982ddde279 (chore: fleet pin flip - ddl 0.14.1 (DULCE-DE-LECHE v0.14.1 pickup)); 5fae2f1f35abead440cad7b7a57c348673afdc06 (chore: refresh model-check scope hashes after slice-6 ci + slice-6 design record); 5fbdfdae61b89a0b342c126404ee6e50911d82af (fix(tests): kernel reference pins UTF-8 stdio); 6ae5071ea4b1e91c58589be7b15deb41791fb426 (fix(ci): remove image-borne pretender binaries; assert the resolved pin in provision); 6ebe5ce2e5840a3d93e7a8c630d71feba84da88d (beads: issue-review fixes for requirement-provenance tickets); 6f703d86dae85bfaae4f262720cc8aec5b62a3e8 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 74faa54145f6de177fca617fd11a7106e7ebd67f (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 79eaa5c2f9f017256eb0377dd827379a1f323aa7 (chore(record): capture frontier - pin-flip session); 87a4931d956578d9c8589a505963d89e0cd5c3b4 (release: v0.16.0 — spk provenance, Revision 24 bindings status, genesis 0.17); 8af69a69d361cf2d321fa96a0a3a5d0f3492f095 (research: reconcile intent-context protocols verification (catitas dr-intent-context-protocols) — revised decision-event design); 8c03fd95e331a8209d3ecd0ce89d067493231da4 (chore(ddl): relocate tool state into .ddl/); 937ec3dcb434fad1880365db403a7ca080cc0f28 (research: intent-context addenda — 87% context-dependence, agenda control, professional-protocol tiers (unverified, catitas job 52b7a41f)); 9ca1b2316df25555c582ac01981f6a09631bd2d4 (fix(ci): rebuild the runner's ~/.ddl from the lock in provision); 9e7269ccaf21bcf828c715f0c3c6b4ce31948b2f (beads: issue-review fixes — files/base_commit/estimate/lane/complexity metadata + content fixes); a3c61583a9d44772ea495a2fd6bd3fa6e2b7aa74 (fix(ci): cross-platform job timeout 20 -> 40 minutes); a6df06868caedfc5b19596de9743cd5d13dcdd04 (research: spk usage across pi/omp/codex traces — intent-recording grounding (5179 invocations, 853 sessions)); aa652830e88c741b0ebc0f5447e209c813cf5708 (chore: relock the ddl entry at 0.14.1 (sync --locked refuses drifted locks)); ad9e82431d346fa90c37f898a09b9b73d55be015 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); c38d3f29741d185d46574829a4ad7362cb6f1009 (openspec: slim add-intent-decision-record to spk scope, withdraw add-intent-cold-read-gate); c71a4f4cb8d39a64e3a43224075dd7a78978574c (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); cd8930429e770ca972703e84a35b75504754978f (fix(ci): assert the provisioned pretender through the shim path); cedc5fcbaaf6c5429fe4b6db1f015d37acb7d826 (openspec: propose add-intent-decision-record + add-intent-cold-read-gate — decision-event intent records, blind backbrief, consequence tiers (research 8af69a69)); d4c9079343dae882ed5d843a5762a42f6c2f26bc (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); d734cdf8a4975c358cc18022995beadea10a8998 (chore(pretender): re-baseline under 0.13.0 counting); e213352cb5671eded0e0ff8b3174b633607846c7 (chore: micro-pass follow-up - add .wai symlink for released wai); e3bde19ca91346d378091e71e06070ea005be037 (chore: declare the tool environment (DDL-5e98.1.13 canary)); e5edaa83c295f150b3343c8447810da470119c95 (fix(test): stale envelope_version literal — genesis 0.17 tracks its own version); ebc0f39753d323e86af0d4627562d9f03a9d5ced (chore: retrigger CI (the previous attempt checked out a stale merge ref computed before the rebase)); ef6188da09e0234b8af89100a1c06d7622ceaab8 (chore: convert CI to the lock and retire the cargo-run gate workaround (DDL-5f0m)); f7c566e57648307a211d1d2e31f026e018cf7574 (fix(contracts): model-check goes through cargo --bin spk; kaya pin reads the lock); f9e82dccd107c4cb82a32f39468f027e5c806f32 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); fb7255ee6678321690a933854899ca60518819eb (fix(ci): bootstrap artifact name must match the release version)

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-24T20:49:41Z | fresh | none |
| git | present | 2026-12-24T20:49:42Z | fresh | none |
| openspec | present | 2026-12-11T22:29:21Z | fresh | none |
| whisper | present | 2026-12-11T19:28:13Z | fresh | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-24T20:52:50Z; per-source observed_at and staleness are listed above.
