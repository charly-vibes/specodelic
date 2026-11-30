---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:orient]
---

ORIENT: fix specodelic-szen — the states view renderers consume only report.violations and drop report.dangling, so folded machines rendered over corpus slices render transitions with unannotated dangling guard citations (D3 never-silently-clean breach; raw projections annotate them as red-dashed dangling elements). Plan: add structured dangling refs to GraphReport (both dangling sites: transitions from/to walk and links loop), filter to machines' files in the states renderers, annotate as red-dashed elements anchored to the transition's from-state when the transition is in the fold, TSV annotation rows; raw projections byte-unchanged.
