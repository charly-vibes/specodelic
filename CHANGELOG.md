# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> The detailed, ticket-referenced release history lives in
> [`openspec/CHANGELOG.md`](openspec/CHANGELOG.md) — this root file tracks
> user-facing release summaries.

## [0.17.0] — 2026-12-29

### Added

- **`spk agents-doc`**: prints the static version-locked agent guide
  (trigger line + always-on rule + spec-format pointers) per the fleet's
  agents-doc contract (genesis-ucv8) — `ddl agents sync` captures it into
  `.ddl/agents/specodelic.md` and re-homes the SPECODELIC root block onto
  its `always` section (genesis-vq50 tracks doctor's block-presence check
  catching up).

## [0.16.1] — 2026-12-29

### Fixed

- **`spk doctor` recognizes the relocated beads layout** (DDL-pq37) — repositories whose bd state moved into `.ddl/beads/` (the DDL-3jm9 relocation the ddl shims serve via `BEADS_DIR`) no longer warn "beads: bd init"; the check accepts `.ddl/beads/config.yaml` beside the legacy `.beads/config.yaml`, and the payload row names the layout found

## [0.16.0] — 2026-12-11

### Added

- **`spk provenance` — requirement authority grades** (`specodelic-9g04`, slices .1–.7) — one command reads a change's `## Intent` section and its optional `### Provenance` table and grades every row the change adds: `stated` (a whitespace-normalized verbatim quote from the Intent), `derived` (a deployed corpus row or an existing `openspec/decisions/` record — never a row the change itself defines), or `assumed` (unlisted — the default, and the human's review list). Findings `provenance.table_shape`, `row_unknown`, `ref_unresolved`, `self_derived`, `quote_not_verbatim`, `intent_not_stated`; advisories `provenance.assumed` (per-layer list + stated/derived/assumed counts) and `provenance.unresolved_reference` (the mechanical cold read: a closed deixis list over the Intent paragraphs and layer intent statements, `option <n>` included). Read-only, model-free; exits 0 clean (advisories allowed), 1 findings, 2 refusal (labeled error + remediation hint, zero partial findings)
- **`requirement-provenance` capability deployed** (add-requirement-provenance companion archive) — with 14 scenario contracts bound to the pinning tests; documented via `spk explain provenance`
- genesis-vibes 0.17 (`check_with` user_agent, `DetectedTool.installed()`) — `envelope_version` now tracks the genesis dependency and reads `0.17.0`

### Changed

- **Revision 24** (`specodelic-ebdg`, `specodelic-kbrg`) — Scenario bindings tables gain a `status` cell (`draft`/`confirmed`) between `id` and the four typed reference columns, and may sit as a trailing `##` section; deployed corpus rebound and model-check reports refreshed

## [0.15.0] — 2026-11-30

### Added

- **Graph views** (`specodelic-szen`, `specodelic-kl1o`, `specodelic-2jwb`) — `spk graph --view states` (folded per-file state-machine view, dangling references annotated, never silently cleaned) and `spk graph --view precedence` (cross-machine guard ordering)
- **`spk check` — the single judge verb** (`specodelic-8hjn`) — one command judges a spec against its evidence; the artifact gate lints the judged file within its corpus (`specodelic-qbox`)
- **Axis drift guard** (`evidence-axes`) — detects evidence-axis drift in audit artifacts
- **Contract bundles on releases** (`wild-5aj`) — release workflow attaches the wild contract bundle extracted from the exact release checkout

### Changed

- **Stripped release binaries** — `[profile.release] strip = "symbols"`; symbol metadata was ~2.7 MB of every download (see `docs/src/architecture.md` § Binary size)

### Fixed

- **merge** (`specodelic-1izc`) — contested add/add and both-edited paths are flagged; relint skips them
- **rename** (`specodelic-77mq`) — never rewrites kind/expr/generator/predicate cells
- **audit** (`specodelic-f1by`) — `--before` never retires a contradiction
- **acset** — tolerate `Dangling`'s kind field in the instance-walk destructure

## [0.14.0] — 2026-11-15

### Added

- **Oracle expectations for conform** (`specodelic-f4sx`, `specodelic-18mt`) — scenario records accept an optional `expect` field; forbidden verdicts matching the declaration are agreement-tier and exit 0, unmet expectations stay gating with an `expectation_unmet` reason prefix
- **Vacuity advisories** (`specodelic-h5ks`) — two advisory lint rules: `linter.fragment_binds_nothing` and `linter.vacuous_invariant`
- **Hardened tool edges** — archive-companion and CLI input validation hardening (Rule-of-5 reliability round)
- README front-door pass

## [0.13.0] — 2026-11-15

### Changed

- Format revision 22 — evidence audit, typed-reference enforcement, revision upgrades (see `openspec/CHANGELOG.md` § #135)

## [0.12.0] — and earlier

See [`openspec/CHANGELOG.md`](openspec/CHANGELOG.md) for the full history
(v0.12.0 plain deltas + layer.md sidecars; v0.11.0 archive-companion
end-to-end ownership; v0.10.0 single-tree corpus release; and earlier).
