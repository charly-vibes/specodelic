#!/usr/bin/env bash
# sibling-blockers.sh — hook-enforced guard for the AGENTS.md sibling-tool
# constraints (hard blockers): pretender / espectacular / vampiro.
#
# Checks (each failure prints a remediation hint and exits 1):
#   1. No sibling tool claims core.hooksPath — beads owns the hooks dir of
#      its ticket store (.beads/hooks legacy, .ddl/beads/hooks relocated);
#      unset is unclaimed (compliant, with an informational note) — pretender
#      MUST NOT claim it (AGENTS.md "pretender" section).
#   2. .git/hooks contains only .sample files — no unguarded writes by any
#     tool that does not own hooks.
#   3. No vampiro wiring in .github/workflows — vampiro is blocked from CI
#      (no filed integration ticket). Espectacular wiring is ALLOWED since
#      specodelic-tlv (deferral overturned 2026-10-03) — but espectacular
#      stays READ-ONLY over openspec/ (AGENTS.md).
#
# Usage: sibling-blockers.sh [repo-dir]   (default: current directory)
# Exit 0 = compliant. Designed to run in pre-commit/pre-push (lefthook.yml)
# and `just ci` so the constraints hold locally and in CI.

set -u

repo="${1:-.}"
fail=0

die() {
  echo "sibling-blockers: VIOLATION: $1" >&2
  echo "sibling-blockers: remediation: $2" >&2
  fail=1
}

# --- Check 1: no sibling tool claims core.hooksPath -------------------------
# The sibling-tool constraint is about CLAIMS: unset = nothing claimed = no
# violation (a fresh CI clone never has hooks installed — that is not a
# defect, and .git/config is machine-local anyway). Only a value pointing
# somewhere other than the beads-owned hooks dir is a claim to reject.
# Which dir beads owns follows the ticket store (specodelic-t61f): relocated
# repos track the store in .ddl/beads — hooks live in .ddl/beads/hooks;
# legacy repos keep .beads. The store FILE decides, never the directory.
if [ -f "$repo/.ddl/beads/issues.jsonl" ]; then
  beads_hooks=".ddl/beads/hooks"
else
  beads_hooks=".beads/hooks"
fi
hooks_path="$(git -C "$repo" config --get core.hooksPath || true)"
case "$hooks_path" in
  "$beads_hooks"|*/"$beads_hooks")
    : ;;
  "")
    echo "sibling-blockers: note: core.hooksPath is unset — 'bd hooks install' enables the local pre-commit gate" >&2 ;;
  *)
    die "core.hooksPath is '$hooks_path' — beads ($beads_hooks) must own it; a sibling tool claimed the hooks" \
      "re-claim with 'bd hooks install'; sibling tools must chain to $beads_hooks, never replace it (marker-guarded claim-or-chain)" ;;
esac

# --- Check 2: .git/hooks purity ----------------------------------------------
git_hooks="$repo/.git/hooks"
if [ -d "$git_hooks" ]; then
  for f in "$git_hooks"/*; do
    [ -e "$f" ] || continue
    case "$(basename "$f")" in
      *.sample) ;;
      *) die "unguarded write in .git/hooks: $(basename "$f")" \
           "remove it or install via the marker-guarded chain (bd hooks install); no tool may write .git/hooks directly" ;;
    esac
  done
fi

# --- Check 3: no vampiro wiring in CI (espectacular allowed, specodelic-tlv)
# Prose mentions in YAML comments are fine (see publish.yml); only actual
# wiring (non-comment lines invoking the tool) is a violation.
workflows="$repo/.github/workflows"
if [ -d "$workflows" ]; then
  matches="$(grep -rilE 'vampiro' "$workflows" 2>/dev/null | while IFS= read -r f; do
    sed 's/#.*$//' "$f" | grep -qiE 'vampiro' && echo "$f"
  done || true)"
  if [ -n "$matches" ]; then
    die "blocked sibling tool wired into CI: $(echo "$matches" | tr '\n' ' ')" \
      "vampiro needs a filed integration ticket first (AGENTS.md vampiro section) — remove the wiring"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "sibling-blockers: pre-commit/pre-push blocked (see AGENTS.md sibling-tool constraints)" >&2
  exit 1
fi
exit 0
