"""Contract-binding topology renderer — scripts/binding_topology.py
(specodelic-hh64).

Purpose: render the scenario→test bipartite projection over the
.espectacular contract TOMLs — the one structure no other view shows:
loose binding concentrates blast radius on shared mechanism tests
(corpus_passes_reference_oracle alone carries 30 scenarios), and a
vacuous oracle (specodelic-20q3's gap) silently deconforms every
scenario bound to it.

Responsibilities: read every *.toml contract (the root config.toml
excluded), refuse out-of-scope corpora and malformed contracts BEFORE
any output (D3/D7), build the graph over DISTINCT (contract-file,
test) pairs — duplicate entries within one contract draw one edge and
count one binding (view_common.fan_in's distinct-source rule) — and
render deterministically (sorted everywhere): scenario nodes, hub
tests annotated `(fan-out N)`, and the sorted hub table both as a
comment block in the render and as the `hub_tests` list in the --json
envelope — that sorted list IS the specodelic-20q3 probe order (probe
the highest fan-in oracle first; one probe buys confidence across N
scenarios).

Rationale: a prototype in scripts/ per the add-graph-views D1
precedent; the implementation home (espectacular upstream vs spk
consuming an export) stays open — the projection consumes the contract
files directly, so that decision cannot change the semantics. Only
ACTIVE contracts contribute bindings; a non-active or superseded
contract (or one with no tests table) renders as a dangling node —
never silently omitted, never refused.

Usage: python3 scripts/graph_views.py bindings <contracts_dir> [--json]
"""

import tomllib
from pathlib import Path

from view_common import (
    ArtifactInvalid,
    OutOfScopeRefused,
    mermaid_escape,
    mermaid_names,
)

CONFIG_NAME = "config.toml"

# Hub threshold (design note revision 2 §4, "hub scenarios (>=10)"): a
# test bound by >= HUB_MIN_FANOUT distinct scenarios is a hub.
HUB_MIN_FANOUT = 10


def _checked_scalar(path, field, value):
    """A structured field that must be a string (or absent/None)."""
    if value is not None and not isinstance(value, str):
        raise ArtifactInvalid(f"{path}: contract {field} is not a string")
    return value


def _checked_entry(path, runner, row):
    """One [[tests.<runner>]] entry → its (runner, payload) pair; a
    table carrying a non-empty command or flags string."""
    if not isinstance(row, dict):
        raise ArtifactInvalid(f"{path}: tests.{runner} entry is not a table")
    payload = row.get("command", row.get("flags"))
    if not isinstance(payload, str) or not payload:
        raise ArtifactInvalid(
            f"{path}: tests.{runner} entry carries neither a "
            "command nor a flags string"
        )
    return runner, payload


def _contract_entries(path, tests_table):
    """Flatten the tests table into sorted, shape-checked pairs."""
    entries = []
    for runner in sorted(tests_table):
        rows = tests_table[runner]
        if not isinstance(rows, list):
            raise ArtifactInvalid(f"{path}: tests.{runner} is not an array of tables")
        entries.extend(_checked_entry(path, runner, row) for row in rows)
    return entries


def load_contract(path):
    """One contract TOML, shape-checked: id (required non-empty str),
    optional status/superseded_by/archetype, tests table of
    runner -> array of entries each carrying a non-empty command or
    flags string. Malformed files refuse as artifact_invalid, naming
    the file; validation lives in the _checked_* helpers."""
    try:
        data = tomllib.loads(path.read_text())
    except (
        tomllib.TOMLDecodeError,
        UnicodeDecodeError,
        OSError,
    ) as error:
        raise ArtifactInvalid(f"{path}: unreadable contract TOML — {error}") from error
    if not isinstance(data, dict):
        raise ArtifactInvalid(f"{path}: contract is not a TOML table")
    cid = data.get("id")
    if not isinstance(cid, str) or not cid:
        raise ArtifactInvalid(f"{path}: contract carries no id")
    status = _checked_scalar(path, "status", data.get("status"))
    superseded_by = _checked_scalar(path, "superseded_by", data.get("superseded_by"))
    tests_table = data.get("tests", {})
    if not isinstance(tests_table, dict):
        raise ArtifactInvalid(f"{path}: contract tests is not a table")
    return cid, status, superseded_by, _contract_entries(path, tests_table)


def _absorb_contract(scenarios, tests, pairs, rel, data):
    """Fold one parsed contract into the projection state. Non-active
    contracts contribute their node but no bindings (status
    inheritance). The scenario node identity is the contract FILE
    (rel): the same slug legitimately recurs across domains (15 live
    slugs are shared) — slug identity would silently merge them."""
    cid, status, superseded_by, entries = data
    active = (status or "active") == "active" and not superseded_by
    scenarios.append(
        {
            "id": cid,
            "node": rel,
            "status": status or "active",
            "superseded_by": superseded_by or "",
            "active": active,
            "bindings": len(entries) if active else 0,
        }
    )
    if not active:
        return 0
    for runner, payload in entries:
        key = (runner, payload)
        tests[key] = f"{runner}: {payload}"
        pairs.add((rel, key))
    return len(entries)


def project(contracts_dir):
    """The bipartite projection: read the contracts, refuse out-of-scope
    or malformed input, return the view data — scenario dicts, the test
    map, DISTINCT (contract-file, test) pairs and the counts."""
    root = Path(contracts_dir)
    if not root.is_dir():
        raise OutOfScopeRefused(
            f"{contracts_dir} is not a directory — point bindings at the "
            "contracts dir (e.g. .espectacular)"
        )
    paths = sorted(p for p in root.rglob("*.toml") if p != root / CONFIG_NAME)
    if not paths:
        raise OutOfScopeRefused(
            f"no contract files under {contracts_dir} — the binding "
            "topology needs at least one contract TOML"
        )
    scenarios = []
    tests = {}
    pairs = set()
    raw_entries = 0
    for path in paths:
        rel = str(path.relative_to(root))
        raw_entries += _absorb_contract(
            scenarios, tests, pairs, rel, load_contract(path)
        )
    fanout = {}
    for node, key in pairs:
        fanout.setdefault(key, set()).add(node)
    return {
        "dir": str(root),
        "scenarios": scenarios,
        "tests": tests,
        "pairs": pairs,
        "fanout": fanout,
        "scenario_count": len(scenarios),
        "active_scenarios": sum(1 for s in scenarios if s["active"]),
        "dangling_scenarios": sum(1 for s in scenarios if not s["active"]),
        "test_count": len(tests),
        "raw_binding_entries": raw_entries,
        "binding_count": len(pairs),
        "duplicate_entries": raw_entries - len(pairs),
    }


def _hub_keys(proj):
    """Hub test keys — fan-out >= HUB_MIN_FANOUT, sorted fan-out
    descending, ties by test id. The single source of the threshold and
    order shared by the render's table, node annotations and envelope's
    hub_tests (CLRT-001); the rank order IS the probe order."""
    return sorted(
        (
            key
            for key in proj["tests"]
            if len(proj["fanout"][key]) >= HUB_MIN_FANOUT
        ),
        key=lambda key: (-len(proj["fanout"][key]), proj["tests"][key]),
    )


def _hub_table_lines(proj):
    """The sorted hub table as Mermaid comment lines — the rendered
    copy of the envelope's hub_tests list (CLRT-001)."""
    hubs = _hub_keys(proj)
    lines = [
        f"%% hub tests by fan-out (distinct scenarios bound, threshold "
        f">= {HUB_MIN_FANOUT}) — probe order for specodelic-20q3:"
    ]
    width = max((len(mermaid_escape(proj["tests"][key])) for key in hubs), default=0)
    for rank, key in enumerate(hubs, 1):
        lines.append(
            f"%%  {rank:>3}. {mermaid_escape(proj['tests'][key]):<{width}}  "
            f"{len(proj['fanout'][key]):>3}"
        )
    return lines


def _node_lines(proj, names, id_counts):
    """Scenario and test node declarations — scenarios as rectangles,
    tests as rounded nodes; hub tests carry the (fan-out N) annotation,
    dangling scenarios the dangling class; a slug shared by several
    contracts disambiguates its label with its contract path. Sorted
    everywhere (D8)."""
    lines = ["  subgraph scenarios", "    direction LR"]
    for s in sorted(proj["scenarios"], key=lambda s: s["node"]):
        label = s["id"] if id_counts[s["id"]] == 1 else f'{s["id"]} ({s["node"]})'
        cls = "" if s["active"] else " :::dangling"
        lines.append(f'    {names[f"s_{s['node']}"]}["{mermaid_escape(label)}"]{cls}')
    lines.append("  end")
    lines.append("  subgraph tests")
    lines.append("    direction LR")
    hubs = set(_hub_keys(proj))
    for key in sorted(proj["tests"]):
        # Labels embed arbitrary contract text (shell commands!) — the
        # src/graph.rs escape contract; annotation appends after.
        label = mermaid_escape(proj["tests"][key])
        cls = ""
        if key in hubs:
            label = f"{label} (fan-out {len(proj['fanout'][key])})"
            cls = " :::hub"
        lines.append(f'    {names[f"t_{key[0]}:{key[1]}"]}("{label}"){cls}')
    lines.append("  end")
    return lines


def render_binding_topology(contracts_dir):
    """Render the Mermaid bipartite projection — refusal raises before
    any output is written (D3/D7)."""
    proj = project(contracts_dir)
    all_ids = [s["id"] for s in proj["scenarios"]]
    id_counts = {cid: all_ids.count(cid) for cid in sorted(set(all_ids))}
    name_ids = {f"s_{s['node']}" for s in proj["scenarios"]}
    name_ids |= {f"t_{key[0]}:{key[1]}" for key in proj["tests"]}
    name_ids.add("no_bindings")
    names = mermaid_names(name_ids)
    lines = [
        "%% binding topology — scenario → test projection over the "
        f"contract TOMLs in {proj['dir']}",
        f"%% scenarios: {proj['scenario_count']} "
        f"(active {proj['active_scenarios']}, dangling "
        f"{proj['dangling_scenarios']}) · tests: {proj['test_count']}"
        f" · distinct bindings: {proj['binding_count']} "
        f"(raw {proj['raw_binding_entries']}, duplicates "
        f"{proj['duplicate_entries']})",
        "flowchart LR",
    ]
    lines.extend(_hub_table_lines(proj))
    lines.extend(_node_lines(proj, names, id_counts))
    if not proj["pairs"]:
        note = ("no_bindings: no active contract binds a test — the "
                "topology is derived from the contract files alone")
        lines.append(f'  {names["no_bindings"]}["{note}"]:::violation')
    for node, key in sorted(proj["pairs"]):
        lines.append(f'  {names[f"s_{node}"]} --> {names[f"t_{key[0]}:{key[1]}"]}')
    lines.append("  classDef violation stroke:red,stroke-dasharray:5 5")
    lines.append("  classDef dangling stroke:brown,stroke-dasharray:5 5")
    lines.append("  classDef hub stroke:darkgreen,stroke-width:2px")
    return "\n".join(lines) + "\n"


def binding_topology_envelope(contracts_dir):
    """The genesis-style JSON envelope (CLRT-001): `data.hub_tests` is
    the machine-readable hub list in _hub_keys order — the 20q3
    probe order. Refusals raise; the CLI maps them to labels."""
    proj = project(contracts_dir)
    hubs = [
        {"test": proj["tests"][key], "fanout": len(proj["fanout"][key])}
        for key in _hub_keys(proj)
    ]
    return {
        "ok": True,
        "envelope_version": "0.1",
        "data": {
            "contracts_dir": proj["dir"],
            "hub_min_fanout": HUB_MIN_FANOUT,
            "scenario_count": proj["scenario_count"],
            "active_scenarios": proj["active_scenarios"],
            "dangling_scenarios": proj["dangling_scenarios"],
            "test_count": proj["test_count"],
            "raw_binding_entries": proj["raw_binding_entries"],
            "binding_count": proj["binding_count"],
            "duplicate_entries": proj["duplicate_entries"],
            "hub_tests": hubs,
        },
    }
