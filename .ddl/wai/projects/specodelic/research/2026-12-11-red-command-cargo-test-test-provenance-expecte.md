---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:red]
---

RED: command=cargo test --test provenance; expected failure=8/8 tests fail because the  subcommand does not exist (empty stdout — clap unknown-subcommand usage error; tests unwrap stdout JSON and panic with EOF). Confirmed 2026-12-11 after one test-helper compile fix (findings() Vec<Value>, test-file-only). Fixtures clean+7 mutants in place.
