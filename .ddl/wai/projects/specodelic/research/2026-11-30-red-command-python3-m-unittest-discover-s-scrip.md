---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:red]
---

RED: command=python3 -m unittest discover -s scripts -p 'test_record_lag.py' result=FAILED (failures=3, errors=1, 12 tests). Expected failures: the three wiring-integration tests (justfile record recipes missing, lefthook pre-push lacks record gates, ci.yml lacks pinned kaya install + gate steps) plus one FileNotFoundError for .github/workflows/record.yml (not yet created). The 8 unit tests of the lag logic pass — record-lag.py was authored before the tdd-ro5 gate engaged (deviation recorded); the RED step is therefore carried by the wiring tests, which the upcoming config edits turn green.

