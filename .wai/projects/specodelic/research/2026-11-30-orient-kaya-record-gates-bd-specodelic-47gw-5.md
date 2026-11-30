---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:orient]
---

ORIENT: kaya record gates (bd specodelic-47gw.5): add kaya check + record-lag as pre-push lefthook hooks and CI steps, nightly record.yml with rebase-retry; bootstrap child 47gw.1 already closed (ledger committed, kaya check green). scripts/record-lag.py written (adapted kaya v0.4.1) — RED test owed. Existing reference pattern: charly-vibes/kaya justfile record-verify/record-lag/record-capture @ v0.4.1. Existing hook manager: lefthook.yml, chained from .beads/hooks (core.hooksPath). CI parity target: .github/workflows/ci.yml full-pipeline job.

