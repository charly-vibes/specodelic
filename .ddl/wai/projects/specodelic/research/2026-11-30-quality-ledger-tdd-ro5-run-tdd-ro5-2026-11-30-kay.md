---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:quality-ledger]
---

QUALITY LEDGER (tdd-ro5 run tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag)

Changed:
- scripts/record-lag.py — record-lag gate (kaya check facts + unfiltered git rev-list count vs bound; default 60)
- scripts/test_record_lag.py — 19 unittest cases (threshold/mode logic, subprocess parsing paths, justfile+lefthook+ci+record.yml wiring)
- justfile — record-capture / record-verify / record-lag recipes
- lefthook.yml — pre-push record-verify + record-lag (fail, bound 60)
- .github/workflows/ci.yml — kaya@0.4.1 pinned install; just record-verify + record-lag before just ci; fetch-depth: 0
- .github/workflows/record.yml — nightly capture, fetch-depth: 0, schedule-or-main guard, chore(record): commit prefix, pull --rebase retry with rebase --abort
- (later commits, same epic, adjacent tickets: .kaya/ ledger+seeds, docs/research + docs/public projections, scripts/build_publications.py, scripts/check_links.py, scripts/test_doc_publications.py, docs link fixes, versions.ddl.toml pin, README section)

Verified:
- python3 -m unittest discover -s scripts -p test_record_lag.py → OK (19)
- python3 -m unittest discover -s scripts -p test_*.py → OK (240)
- pretender check --mode gate → 35 known (baselined), 0 new
- just record-verify → exit 0; just record-lag fail 60 → "5 commits since bb6ed50439e9 (bound 60)"
- negative meter (fresh clone): corrupt ledger → kaya check exit 2; stale frontier → record-lag exit 1
- kaya check on committed record → exit 0 (1345 events)
- clean-tree kaya build twice → identical .kaya/build-state.json content_hash

Review:
- RO5U: 7 findings (1 critical, 2 high, 1 medium, 3 low) — ALL FIXED in the fix-review commit; zero remaining.

Risks:
- CI green-run meter (two consecutive green runs on main with the gates active) can only be observed after push.
- record.yml nightly capture untested in CI until first scheduled run; the retry loop is shell-reviewed but not yet exercised live.

