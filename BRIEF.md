# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 41d)
- specodelic-3opi — adopt EGRP Phase-2 in specodelic: ddl gates (close-evidence, citation, provenance) + selftest green + spawned review lane (EGRP Q10 Phase 2) (status: blocked; priority: 2; age: 18d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 28d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 28d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 28d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 18d)
- specodelic-b3jf — native .ddl/specodelic/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 15d)
- specodelic-g69k — [bug] guard-espectacular flaky under parallel contract execution — identical worktree scored 29 then 83 test-failing, 0 on quiet rerun (830 passed) (status: open; priority: 2; age: 27d)
- specodelic-i9th — [change] add-kani-proof-harnesses: Kani proof harnesses for verdict-deciding internals (status: open; priority: 2; age: 32d)
- specodelic-iao8 — [bug] wai binary reinstalls pretender UNPINNED (cargo install pretender), clobbering the repo's 0.10.0 pin (status: open; priority: 2; age: 32d)
- specodelic-ibbx — verify/model-check scratch accumulates ~10G per full-suite run in /tmp/specodelic-verify (status: open; priority: 2; age: 28d)
- specodelic-pyah — Design: Kleisli-Maybe state transitions + explicit Heyting Ver lattice + initiality property test for MEL (status: open; priority: 2; age: 18d)
- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 35d; blocked by: specodelic-mmwd)
- specodelic-v64i — Fleet compliance: bd-hooks chaining in lefthook + root CHANGELOG.md (status: open; priority: 2; age: 43d)
- specodelic-x2r4 — release v0.16.1: upload darwin_amd64/darwin_arm64 archives once macOS runners recover (status: open; priority: 2; age: 0d)
(54 more omitted)

## Blocked / waiting

- specodelic-tf84 — decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint (status: open; priority: 2; age: 35d; blocked by: specodelic-mmwd)
- specodelic-aby.1 — TypeScript predicates receive the shared declared value domains (status: deferred; priority: 3; age: 83d; blocked by: specodelic-l8l.10)
- specodelic-aby.2 — Keep TypeScript property manifests aligned with other languages (status: deferred; priority: 3; age: 83d; blocked by: specodelic-aby.1)
- specodelic-aby.3 — Mixed Rust Python and TypeScript runs verify only when complete (status: deferred; priority: 3; age: 83d; blocked by: specodelic-aby.2)
- specodelic-aby.4 — Keep mixed-language execution outcomes consistent during cleanup (status: deferred; priority: 3; age: 83d; blocked by: specodelic-aby.3)
(12 more omitted)

## Next / ready

- specodelic-an79 — Research: shift-left ledger — does spec-first discipline reduce back/forth? (status: open; priority: 1; age: 41d)
- specodelic-3x5l.1 — Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples (status: open; priority: 2; age: 28d)
- specodelic-3x5l.2 — SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section (status: open; priority: 2; age: 28d)
- specodelic-3x5l.3 — SHACL severity vocabulary + asserts/verifies predicate emission (status: open; priority: 2; age: 28d)
- specodelic-ay64 — x-repo (wai): show the human only spk provenance's provenance.assumed list at change review (status: open; priority: 2; age: 18d)
(43 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 5284477d5615c5cc06c424fb54cc2526da9fed73 feat: agents-doc command (genesis-ucv8) (2026-12-29T19:29:21Z)
- 76de68cc5d352afb62b647126867678c1f7959fb chore: seed dependabot config (2026-12-29T18:59:26Z)
- a018e6bd4ca94a5670de82b61740e418d0e08f85 doctor: accept the relocated .ddl/beads layout (DDL-pq37) (2026-12-29T18:12:25Z)
- 3c500a6b2be6c52bd28436d6a00f001ffc3a4c68 feat: growth check (lint --base), row-level merge diff, prose-only reliance warning (hcud,ruev,uwwh); re-baseline run() fingerprint (2026-12-27T21:24:25Z)
- 543bb85907a48c4471fbc8ffb4c863a30de9ecad chore(beads): file 3 audit tickets — growth check, row-level merge diff, prose-reliance warning (hcud,ruev,uwwh) (2026-12-27T18:07:35Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 29 commits in the 14-day window link no tracker id or open work-item path: 099ead9c153604e596b10f0a8e3f17bec25a1f69 (fix(ci): install pretender into the global default environment); 1447c78c61c282101d832873d54d2d1fc63b0ab2 (fix(deps): update past RUSTSEC advisories and yanked serde); 1514144091e25e1c0691e78f097804ffb527199d (fix(ci): POSIX separators in the companion report; provision shims via ddl sync); 217b9395d1c14da7aa5efdaf4a0da84ec1fc8f4f (fix(ci): propagate the 0.16.0 bump; rustfmt on MSRV; unix-gate the archive guard); 24d56c358295dbac8a39c13fff5dd12ed8a974d1 (fix(ci): UTF-8 meter stdout; provision restores install after shim hygiene); 3c500a6b2be6c52bd28436d6a00f001ffc3a4c68 (feat: growth check (lint --base), row-level merge diff, prose-only reliance warning (hcud,ruev,uwwh); re-baseline run() fingerprint); 4afe55b4eed02a38bd5de1ce51c475982ddde279 (chore: fleet pin flip - ddl 0.14.1 (DULCE-DE-LECHE v0.14.1 pickup)); 5284477d5615c5cc06c424fb54cc2526da9fed73 (feat: agents-doc command (genesis-ucv8)); 543bb85907a48c4471fbc8ffb4c863a30de9ecad (chore(beads): file 3 audit tickets — growth check, row-level merge diff, prose-reliance warning (hcud,ruev,uwwh)); 5fbdfdae61b89a0b342c126404ee6e50911d82af (fix(tests): kernel reference pins UTF-8 stdio); 6ae5071ea4b1e91c58589be7b15deb41791fb426 (fix(ci): remove image-borne pretender binaries; assert the resolved pin in provision); 76de68cc5d352afb62b647126867678c1f7959fb (chore: seed dependabot config); 79eaa5c2f9f017256eb0377dd827379a1f323aa7 (chore(record): capture frontier - pin-flip session); 8c03fd95e331a8209d3ecd0ce89d067493231da4 (chore(ddl): relocate tool state into .ddl/); 9ca1b2316df25555c582ac01981f6a09631bd2d4 (fix(ci): rebuild the runner's ~/.ddl from the lock in provision); a018e6bd4ca94a5670de82b61740e418d0e08f85 (doctor: accept the relocated .ddl/beads layout (DDL-pq37)); a3c61583a9d44772ea495a2fd6bd3fa6e2b7aa74 (fix(ci): cross-platform job timeout 20 -> 40 minutes); aa652830e88c741b0ebc0f5447e209c813cf5708 (chore: relock the ddl entry at 0.14.1 (sync --locked refuses drifted locks)); ad9e82431d346fa90c37f898a09b9b73d55be015 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); c71a4f4cb8d39a64e3a43224075dd7a78978574c (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); cd8930429e770ca972703e84a35b75504754978f (fix(ci): assert the provisioned pretender through the shim path); d734cdf8a4975c358cc18022995beadea10a8998 (chore(pretender): re-baseline under 0.13.0 counting); e213352cb5671eded0e0ff8b3174b633607846c7 (chore: micro-pass follow-up - add .wai symlink for released wai); e3bde19ca91346d378091e71e06070ea005be037 (chore: declare the tool environment (DDL-5e98.1.13 canary)); ebc0f39753d323e86af0d4627562d9f03a9d5ced (chore: retrigger CI (the previous attempt checked out a stale merge ref computed before the rebase)); ef6188da09e0234b8af89100a1c06d7622ceaab8 (chore: convert CI to the lock and retire the cargo-run gate workaround (DDL-5f0m)); f7c566e57648307a211d1d2e31f026e018cf7574 (fix(contracts): model-check goes through cargo --bin spk; kaya pin reads the lock); f9e82dccd107c4cb82a32f39468f027e5c806f32 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); fb7255ee6678321690a933854899ca60518819eb (fix(ci): bootstrap artifact name must match the release version)
- signal: orphan commits — 29 commits in the 14-day window link no tracker id or open work-item path: 099ead9c153604e596b10f0a8e3f17bec25a1f69 (fix(ci): install pretender into the global default environment); 1447c78c61c282101d832873d54d2d1fc63b0ab2 (fix(deps): update past RUSTSEC advisories and yanked serde); 1514144091e25e1c0691e78f097804ffb527199d (fix(ci): POSIX separators in the companion report; provision shims via ddl sync); 217b9395d1c14da7aa5efdaf4a0da84ec1fc8f4f (fix(ci): propagate the 0.16.0 bump; rustfmt on MSRV; unix-gate the archive guard); 24d56c358295dbac8a39c13fff5dd12ed8a974d1 (fix(ci): UTF-8 meter stdout; provision restores install after shim hygiene); 3c500a6b2be6c52bd28436d6a00f001ffc3a4c68 (feat: growth check (lint --base), row-level merge diff, prose-only reliance warning (hcud,ruev,uwwh); re-baseline run() fingerprint); 4afe55b4eed02a38bd5de1ce51c475982ddde279 (chore: fleet pin flip - ddl 0.14.1 (DULCE-DE-LECHE v0.14.1 pickup)); 5284477d5615c5cc06c424fb54cc2526da9fed73 (feat: agents-doc command (genesis-ucv8)); 543bb85907a48c4471fbc8ffb4c863a30de9ecad (chore(beads): file 3 audit tickets — growth check, row-level merge diff, prose-reliance warning (hcud,ruev,uwwh)); 5fbdfdae61b89a0b342c126404ee6e50911d82af (fix(tests): kernel reference pins UTF-8 stdio); 6ae5071ea4b1e91c58589be7b15deb41791fb426 (fix(ci): remove image-borne pretender binaries; assert the resolved pin in provision); 76de68cc5d352afb62b647126867678c1f7959fb (chore: seed dependabot config); 79eaa5c2f9f017256eb0377dd827379a1f323aa7 (chore(record): capture frontier - pin-flip session); 8c03fd95e331a8209d3ecd0ce89d067493231da4 (chore(ddl): relocate tool state into .ddl/); 9ca1b2316df25555c582ac01981f6a09631bd2d4 (fix(ci): rebuild the runner's ~/.ddl from the lock in provision); a018e6bd4ca94a5670de82b61740e418d0e08f85 (doctor: accept the relocated .ddl/beads layout (DDL-pq37)); a3c61583a9d44772ea495a2fd6bd3fa6e2b7aa74 (fix(ci): cross-platform job timeout 20 -> 40 minutes); aa652830e88c741b0ebc0f5447e209c813cf5708 (chore: relock the ddl entry at 0.14.1 (sync --locked refuses drifted locks)); ad9e82431d346fa90c37f898a09b9b73d55be015 (chore: pin ddl 0.14.3 - the npm launcher-in-place bind fix); c71a4f4cb8d39a64e3a43224075dd7a78978574c (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); cd8930429e770ca972703e84a35b75504754978f (fix(ci): assert the provisioned pretender through the shim path); d734cdf8a4975c358cc18022995beadea10a8998 (chore(pretender): re-baseline under 0.13.0 counting); e213352cb5671eded0e0ff8b3174b633607846c7 (chore: micro-pass follow-up - add .wai symlink for released wai); e3bde19ca91346d378091e71e06070ea005be037 (chore: declare the tool environment (DDL-5e98.1.13 canary)); ebc0f39753d323e86af0d4627562d9f03a9d5ced (chore: retrigger CI (the previous attempt checked out a stale merge ref computed before the rebase)); ef6188da09e0234b8af89100a1c06d7622ceaab8 (chore: convert CI to the lock and retire the cargo-run gate workaround (DDL-5f0m)); f7c566e57648307a211d1d2e31f026e018cf7574 (fix(contracts): model-check goes through cargo --bin spk; kaya pin reads the lock); f9e82dccd107c4cb82a32f39468f027e5c806f32 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); fb7255ee6678321690a933854899ca60518819eb (fix(ci): bootstrap artifact name must match the release version)

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-29T20:11:03Z | fresh | none |
| git | present | 2026-12-29T19:29:21Z | fresh | none |
| openspec | present | 2026-12-27T21:24:25Z | fresh | none |
| whisper | present | 2026-12-11T19:28:13Z | stale | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-29T20:12:23Z; per-source observed_at and staleness are listed above.
