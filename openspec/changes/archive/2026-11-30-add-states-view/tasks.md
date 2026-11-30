# Tasks: add-states-view

## 1. Delta

- [x] 1.1 Author the plain delta (4 ADDED requirement families mirroring
      shipped behavior) and the specodelic layer sidecar.
- [x] 1.2 Gates: `spk lint` layer 0 findings; `openspec validate
      --strict` valid.

## 2. Deploy

- [ ] 2.1 `just archive-change id=add-states-view` — the backfill's
      implementation already shipped; archive immediately after the
      prerequisite checks pass.
