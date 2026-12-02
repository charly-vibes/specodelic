"""Scenario-view recipe RED gate — scripts/scenario_view_gate.py
(specodelic-wlkt.2).

Purpose: the `just scenario-view` recipe's acceptance gate. Renders a
fixture scenario card twice through the real binary and fails unless
both renders are byte-identical — the recipe is only as trustworthy as
the determinism it inherits (a950's card_view_shape).

Responsibilities: write a minimal fixture spec (intent + one Scenario
heading + a `### Scenario bindings` table with one resolver-clean row)
into a temp dir, invoke `target/debug/specodelic graph --format edges
--view scenario <slug>` and `--format mermaid` against it, compare the
two renders per format byte-for-byte, and clean up. Exit 0 only when
every format is byte-stable and the slug renders the real card (not
the no_projection element).

Rationale: never hand-edit captured output — this gate re-renders from
the binary on every run, the same discipline the docs-accuracy gate
enforces for docs.
"""

import pathlib
import subprocess
import sys
import tempfile

BIN = pathlib.Path("target/debug/specodelic")
SLUG = "renders-folded-machines"

FIXTURE = """---
id: gate.fixture
kind: intent
statement: "WHEN the gate runs, THE fixture SHALL render."
---

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| fixture_present | invariant | `the fixture machine renders` | [[gate.fixture]] |

## Model

### States

- `cold`
- `rendered`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| render | cold | rendered | [[gate.fixture.fixture_present]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| p_present | unit | [[gate.fixture.fixture_present]] | `g()` | `x` |

## Requirements

#### Scenario: Renders folded machines

- **WHEN** the card renders
- **THEN** the binding joins the machine

### Scenario bindings

| id | given | on | asserts | verifies |
|----|-------|----|---------|----------|
| renders-folded-machines | [[gate.fixture.cold]] | [[gate.fixture.render]] | [[gate.fixture.rendered]] | [[gate.fixture.fixture_present]] |
"""


def render(binary: pathlib.Path, spec: pathlib.Path, fmt: str) -> str:
    out = subprocess.run(
        [str(binary), "graph", "--format", fmt, "--view", "scenario", SLUG,
         str(spec)],
        capture_output=True, text=True,
    )
    if out.returncode != 0:
        print(f"scenario-view-gate: render ({fmt}) exited {out.returncode}: "
              f"{out.stdout}{out.stderr}", file=sys.stderr)
        sys.exit(1)
    if "no_projection" in out.stdout:
        print("scenario-view-gate: the fixture slug rendered no_projection — "
              "the binding did not resolve", file=sys.stderr)
        sys.exit(1)
    return out.stdout


def main() -> int:
    binary = BIN if BIN.is_file() else pathlib.Path("cargo")
    if binary.name == "cargo":
        subprocess.run(["cargo", "build", "-q"], check=True)
        binary = BIN
    with tempfile.TemporaryDirectory(prefix="scenario-view-gate-") as tmp:
        spec = pathlib.Path(tmp) / "fixture.md"
        spec.write_text(FIXTURE, encoding="utf-8")
        stable = True
        for fmt in ("edges", "mermaid"):
            first = render(binary, spec, fmt)
            second = render(binary, spec, fmt)
            if first != second:
                print(f"scenario-view-gate: DRIFT in {fmt} — the two renders "
                      f"differ; the card is not byte-stable", file=sys.stderr)
                stable = False
            else:
                print(f"scenario-view-gate: {fmt} byte-identical across two runs")
        if not stable:
            return 1
        print("scenario-view-gate: the recipe's render is byte-stable")
        return 0


if __name__ == "__main__":
    sys.exit(main())
