---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:green]
---

DOGFOOD 6.1: command=cargo run -q -- provenance openspec/changes/add-requirement-provenance --json; exit 0; envelope_kind ok; zero findings; exactly one provenance.assumed advisory for specs/requirement-provenance/layer.md: 22 of 32 rows assumed (stated 7, derived 3, assumed 22), the assumed list holds finding_effect, refusal_effect and every property, state and transition (model.unread/parsed/clean/flagged/refused, transitions parse/refuse/pass/flag, properties p_parse_or_refuse..p_refusal_exit) — the expected review list. Full envelope recorded at .wai/projects/specodelic/research/assets/2026-12-11-provenance-dogfood-run.json.
