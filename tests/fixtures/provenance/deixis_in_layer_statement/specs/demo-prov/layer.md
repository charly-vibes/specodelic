---
id: demo.prov.layer
kind: intent
statement: "THE system SHALL keep the ledger consistent as above."
---

## Constraints

| id       | kind      | expr                        | traces_to                |
|----------|-----------|-----------------------------|--------------------------|
| locked   | invariant | `**rust:** status != "open"` | [[demo.prov.layer]]      |
| resolves | invariant | `**rust:** refs > 0`        | [[demo.prov.layer]]      |

## Model

### States

- held
- confirmed

### Transitions

| id      | from | to        | guard                       |
|---------|------|-----------|-----------------------------|
| confirm | held | confirmed | [[demo.prov.layer.locked]]  |

## Properties

| id | kind | derives_from               | generator | predicate           |
|----|------|----------------------------|-----------|---------------------|
| p1 | unit | [[demo.prov.layer.locked]] | `g()`     | `holds(confirmed)`  |
