---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:plan]
---

Plan: kaya record gates (bd specodelic-47gw.5, epic specodelic-47gw).

Desired behavior:
- `just record-verify` runs `kaya check` (committed record vs projections).
- `just record-lag` runs scripts/record-lag.py (kaya check facts + git rev-list count vs bound 60).
- lefthook pre-push runs both (existing hook manager; .beads/hooks chain intact).
- ci.yml full-pipeline job: install kaya@0.4.1 (pinned), run both gates before `just ci`.
- record.yml: nightly record-capture, commit chore(record):, push with pull --rebase retry.
- scripts/test_record_lag.py (stdlib unittest, auto-discovered by sync-sections-test): RED first for record-lag core (bound validation, frontier counting via injected git, mode warn/fail exit codes).

Out of scope: ledger content changes (child 1 closed), publication tree (child 3), versions.ddl.toml pin edit (child 4 does it, but ci/record.yml install commands pin kaya@0.4.1 directly).

Test cases:
1. test_lag_exit_code_when_commits_exceed_bound (fail mode -> 1)
2. test_lag_warn_mode_exits_zero_above_bound
3. test_lag_passes_when_within_bound
4. test_negative_bound_rejected (exit 2)
5. test_check_failure_surfaces_kaya_error (exit 2)

Narrow test command: python3 -m unittest discover -s scripts -p 'test_record_lag.py' -v
Full verification: just ci plus record-verify/record-lag gates; negative test: corrupt ledger in /tmp clone -> kaya check fails; stale frontier -> record-lag fails.

Files touched: scripts/record-lag.py (written, test owed), scripts/test_record_lag.py (new), justfile, lefthook.yml, .github/workflows/ci.yml, .github/workflows/record.yml (new).

