---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:green]
---

GREEN: command=python3 -m unittest discover -s scripts -p 'test_record_lag.py' result=OK (12 tests). Full script suite python3 -m unittest discover -s scripts -p 'test_*.py' result=OK (223 tests). Smallest correct change: justfile record-verify/record-lag recipes; lefthook pre-push record-verify + record-lag (no bypass env vars); ci.yml installs kaya@0.4.1 pinned in the existing ecosystem-tools step and runs just record-verify / just record-lag before just ci (fast-fail on stale record); new .github/workflows/record.yml nightly capture with git pull --rebase retry loop and chore(record): commit prefix (excluded by the git adapter). CI steps call the recipes, not raw commands, for local/CI parity.

