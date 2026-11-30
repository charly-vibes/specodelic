---
tags: [pipeline-run:tdd-ro5-2026-11-30-kaya-record-gates-specodelic-47gw-5-hooks-ci-parity-record-lag, pipeline-step:fix-review]
---

RO5U-FIXES: all 7 findings fixed (commit fix(kaya) RO5U review fixes). RED-first for the behavior-impacting ones: test_rev_list_has_no_path_filter + test_default_bound_is_60 failed before the record-lag.py edits (2 failures), pass after (19/19; scripts suite 240 OK). Critical/high config fixes (fetch-depth: 0 in ci.yml ci job and record.yml; record.yml job guard schedule-or-main; retry loop rebase --abort + no final sleep) are workflow YAML — covered by test_record_workflow_has_rebase_retry / test_ci_* wiring assertions which stay green. Medium: subprocess parsing tests added (malformed JSON, ok:false, non-string frontier, git failure, non-integer); KAYA_SKIP tautology removed. New pretender findings from the new test methods resolved with the sibling explicit non-void markers (35 known/0 new).

