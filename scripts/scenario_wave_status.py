"""Scenario rollout wave tracker — scripts/scenario_wave_status.py
(specodelic-wlkt.2).

Purpose: make the binding-on-touch adoption engine visible. The
scenario-bindings rollout does not run on schedule — a capability's
scenarios are annotated when its Model section changes — so the meter
that shows where the corpus stands is the lint's own advisory hints,
grouped per capability.

Responsibilities: run `spk lint openspec/specs --json`, collect the
scenario-bindings family's two rollout-meter hints
(scenario_binding_table_absent = a capability file with zero bindings,
scenario_binding_unbound_scenario = a declared scenario with no binding
row), group them by top-level capability directory, and print one line
per capability: fully-annotated, partially-annotated, or unstarted,
plus the corpus totals. Exit 0 always — this is a meter, not a gate.

Rationale: wlkt.1's graph-views pilot is the fully-annotated
exemplar; the linter-* family (largest, 18+ scenarios per file) is the
named second wave. Every row that lands shrinks this report.
"""

import json
import pathlib
import subprocess
import sys
import collections

# The meter renders em-dashes; on Windows the default stdout encoding is the
# locale charset and the bytes mangle before the drift-guard test reads them
# (tests/cli/scenario_rollout.rs pins `graph-views —`). Pin UTF-8.
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

SPECS = pathlib.Path("openspec/specs")
TABLE_ABSENT = "linter.scenario_binding_table_absent"
UNBOUND = "linter.scenario_binding_unbound_scenario"


def capability_of(rel_path: str) -> str:
    """Top-level capability dir: openspec/specs/<cap>/spec.md -> <cap>."""
    parts = pathlib.Path(rel_path).parts
    return parts[2] if len(parts) > 3 else "(root)"


def main() -> int:
    out = subprocess.run(
        ["cargo", "run", "-q", "--", "lint", str(SPECS)],
        capture_output=True, text=True,
    )
    line = next((l for l in out.stdout.splitlines() if l.startswith("{")), None)
    if line is None:
        print(f"scenario-waves: spk lint produced no envelope (exit {out.returncode})",
              file=sys.stderr)
        return 1
    data = json.loads(line).get("data") or {}
    warnings = data.get("warnings") or []

    unbound_by_cap: dict[str, int] = collections.Counter()
    absent_by_cap: set[str] = set()
    for w in warnings:
        rule = w.get("rule_id") if isinstance(w, dict) else ""
        file = w.get("file", "?") if isinstance(w, dict) else "?"
        cap = capability_of(file)
        if rule == UNBOUND:
            unbound_by_cap[cap] += 1
        elif rule == TABLE_ABSENT:
            absent_by_cap.add(cap)

    caps = sorted(set(unbound_by_cap) | absent_by_cap)
    print("scenario rollout waves (binding-on-touch meter, specodelic-wlkt.2):")
    for cap in caps:
        if cap in absent_by_cap and cap not in unbound_by_cap:
            print(f"  unstarted      {cap}")
        else:
            print(f"  partial        {cap} — {unbound_by_cap[cap]} scenario(s) unbound")
    total = sum(unbound_by_cap.values())
    print(f"  totals: {len(absent_by_cap)} capability file(s) unstarted, "
          f"{total} scenario(s) unbound — every row that lands shrinks this line")
    return 0


if __name__ == "__main__":
    sys.exit(main())
