---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:green]
---

GREEN slice 1: src/provenance.rs (parser: ## Intent section, ### Provenance pipe table, findings/Refusal types; Outcome::NoIntent|Parsed), src/commands/provenance.rs (cmd_provenance: exit 2 refusal failure-envelope / exit 0 no-intent with message / exit 1 findings via success envelope, mirroring cmd_lint), wiring in main.rs (Commands::Provenance + dispatch) + lib.rs + commands/mod.rs. Orchestrator corrective fixes during green verification: (1) blank line between ### Provenance heading and table broke take_while pipe-line scan — added skip_while blank; (2) Outcome::NoIntent was never constructed (parse_change mapped every Ok to Parsed) — explicit no-heading check before parse_proposal. Also two slice-2 test-helper borrow fixes (test-file-only, exempt).
