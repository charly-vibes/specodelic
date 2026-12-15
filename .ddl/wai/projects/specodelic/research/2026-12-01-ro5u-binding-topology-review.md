# RO5U: binding topology view (hh64) — Rule-of-5 review

Scope: scripts/binding_topology.py, scripts/binding_topology_cases.py, scripts/binding_topology_cli_cases.py, scripts/graph_views.py bindings_cli, scripts/test_graph_views.py.
Validation: findings verified by executed probes against the code (Typesafe banner N/A — TYPESAFE_API_KEY unset; probe-based verification used in place of self-report).

## Stage summary
- STAGE 1 DRAFT: shape GOOD — follows the view-family contract (refuse-before-output, D8 sorted, split modules). One structural note (DRAFT-001, folded into Medium).
- STAGE 2 CORRECTNESS: 1 CRITICAL, 1 HIGH (verified).
- STAGE 3 CLARITY: minor (LOW).
- STAGE 4 EDGE CASES: 2 MEDIUM (verified).
- STAGE 5 EXCELLENCE: 1 MEDIUM dedup, production-ready WITH_NOTES.
Convergence: Stage 2 CRITICAL 1 / new 2 → CONTINUE; Stage 3–4: no new CRITICAL, new-issue rate < 10% → CONVERGED at Stage 4.

## Findings

### Critical
- [CORR-001] scripts/binding_topology.py _node_lines (also _hub_table_lines) — labels are NOT mermaid-escaped; scenario ids and test payloads (arbitrary TOML strings, shell commands) are embedded raw inside quoted mermaid labels.
  Evidence (probe): flags/command containing `"` renders `t_shell_...("shell: grep "docs" wf.yml")` — the double quote terminates the label string and the diagram is invalid; a `%`/newline payload can start a diagram line (mermaid_escape's documented threat list, view_common.py mirrors src/graph.rs).
  Fix: apply view_common.mermaid_escape to the scenario id and the test label in _node_lines and to the hub-table rows in _hub_table_lines (escape base payload first, then append the (fan-out N) annotation); byte-preserving for the current corpus (escape is identity on already-safe text).

### High
- [CORR-002] scripts/binding_topology.py project()/render_binding_topology — duplicate contract ids (two contracts, same scenario slug, different dirs) silently merge: both node declarations share one mermaid name and edges collapse (probe: 2 scenarios → 2 node lines, 1 edge, envelope binding_count 1).
  Evidence (probe): rendered `count('"same"') == 2` with a single edge; name_ids is a set, so the second id dedupes away.
  Fix: refuse duplicate ids as ArtifactInvalid in project() (a scenario slug is the contract's join key — duplicates are a data error, loud > silent).

### Medium
- [EDGE-001] scripts/binding_topology.py project() — `p.name != CONFIG_NAME` excludes a file named config.toml at ANY depth; a legitimate contract named config.toml in a subdirectory is silently omitted.
  Evidence: code path (rglob walk; only the root config is intended to be skipped).
  Fix: skip config.toml only at the root (`p == root / CONFIG_NAME` or `p.parent == root`).
- [EDGE-002] scripts/binding_topology.py load_contract — unreadable/non-UTF8 contract files raise raw UnicodeDecodeError/OSError; bindings_cli catches only OutOfScopeRefused/ArtifactInvalid, so the CLI dies with a traceback instead of the labeled artifact_invalid failure (probe: byte-0xff file → UnicodeDecodeError).
  Evidence (probe): executed.
  Fix: widen load_contract's except to `(tomllib.TOMLDecodeError, UnicodeDecodeError, OSError)` — refusal stays labeled, naming the file.
- [EXCL-001] hub predicate + sort order are written out three times (_hub_table_lines, _node_lines annotation branch, binding_topology_envelope) — three copies can drift.
  Evidence: read of the three sites.
  Fix: extract `_hub_keys(proj)` (filter + sort) used by all three; single source of the threshold/order.

### Low
- [CLAR-001] proj is a string-keyed dict consumed across four functions — a small dataclass would type the contract, but the file sits at the 300-line script ratchet; only do this if the dedup refactor (EXCL-001) frees lines.
  Fix: optional; skip rather than fight the ratchet.

## Verdict
NEEDS_REVISION — fix CORR-001 (Critical) and CORR-002 (High) plus the two verified Mediums before considering the artifact done; the Low is optional.
