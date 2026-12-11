---
id: specodelic
kind: intent
statement: "THE checker SHALL count total references"
---

## Constraints

| id         | kind      | expr                | traces_to       |
|------------|-----------|---------------------|-----------------|
| total_refs | invariant | `refs > 0`          | [[specodelic]]  |
