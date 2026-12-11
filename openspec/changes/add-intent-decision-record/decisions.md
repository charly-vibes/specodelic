# Decisions — add-intent-decision-record

Decision record for this change. It is the format's first use, written by
hand; the hashes were computed from the transcript. Sources point into the pi
session store (`pi:<session-id>:<message-id>`). `spk intent check` treats the
pointers as opaque; verifying them against the transcript is external
(decision d6).

This record is append-only history: d6 and d7 revise the plan that d4 and d5
produced (the cold-read gate is withdrawn), and the earlier rows stay as they
were decided. The d5 `push` option was added on review: the frame also asked
"Should I push them?", and the first draft of this record omitted it.

## Decision: d1-autonomous-requirements

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T15:02:00Z |
| source       | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:d95a8aa2 |
| said         | lets focus on the specification work, the idea of recording the human intention was ok and how we can move into a more autonomous definition of requirements |
| said_sha256  | b0f082e37c0dd5d3794524fb2b932eb1d5f4cb3866c929c896d30de22d4df7b2 |
| frame        | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:60852cb2 |
| frame_sha256 | 98b2c01b6153f9370f8339366ca97bf26fb8c0721845f2b987e51b602cae8469 |
| assent       | stated |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind      | text | quote | source | grade | grounds |
|-----|-----------|------|-------|--------|-------|---------|
| p1  | purpose   | Keep recording the human's intention as the root of requirements | recording the human intention was ok | said | stated | [[intent.record.layer]] |
| e1  | end_state | Requirements get defined with less human involvement than today | a more autonomous definition of requirements | said | stated | [[intent.record.layer]] |

## Decision: d2-provenance-sidecar

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T15:20:00Z |
| source       | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:42d2bfb1 |
| said         | 1. A, first lets do an investigation across all pi/omp/codex conversations to see how the tool is being used and ensure we're not missing anything and grounding against true traces |
| said_sha256  | 128f1f66f68ad9863dc0a75e566d5b7abb4efaeee25e8bd178b14c81866a2654 |
| frame        | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:41f21842 |
| frame_sha256 | 942016713475b079dd657df419c7c1969953d8ec7124ff3c9f0bd02a1f9a56e5 |
| assent       | selected |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| a | (a) A sidecar in `proposal.md`, no format change. This is my recommendation: start here and earn the format change. | yes | first lets do an investigation across all pi/omp/codex conversations |
| b | (b) A provenance cell on each row. That's a format revision, and `row_shape_closed` means every pack and checker has to move with it. | no | |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| c1  | constraint | No format Revision; provenance lives in a sidecar | A sidecar in `proposal.md`, no format change | option:a | ratified | none |
| c2  | constraint | Ground the design in real session traces before designing | grounding against true traces | said | stated | none |
| a1  | assumption | The sidecar is a separate `decisions.md` file, not a section inside `proposal.md`, so its fixed-schema tables stay separate from free proposal prose | none | none | assumed | none |

## Decision: d3-context-required

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T15:45:00Z |
| source       | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:72ff3bfe |
| said         | one things that the intent is missing is the context, a human frase does not make any sense without the context |
| said_sha256  | f688c96f14fe482b11f1e4f2d628ca70e3b3538e3964316d2f72679f106dbc81 |
| frame        | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:dbb73506 |
| frame_sha256 | 9370eade01ab3b48c0343c49f3262fc699f53a43da6f8b638b761cc182cddb32 |
| assent       | stated |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| c1  | constraint | A decision record carries the context the phrase needs, not the phrase alone | a human frase does not make any sense without the context | said | stated | [[intent.record.layer.shape_closed]] |
| a1  | assumption | The minimum context is the answered agent message (frame), content-hashed, plus its full option set | none | none | assumed | [[intent.record.layer.shape_closed]] |

## Decision: d4-protocols-and-presumption

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T16:05:00Z |
| source       | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:2c2e4e5e |
| said         | 1. lets investigate what protocols are in law, medicine, eng, etc to stratify the context needed (cold read with references should be a gate) 2. mmm maybe, we should follow some protocol that simplifies, most will be ok until proven wrong |
| said_sha256  | 5aee6cf5fe83eaec6884b54641dac219ce8203306a51578bd6a3bc3af898b988 |
| frame        | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:a7b22bfc |
| frame_sha256 | a4c5ffe10f46a0e8bc808e9a763c2e6814bb808042c20aa57d5e774aae7a9077 |
| assent       | stated |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| c1  | constraint | A cold read with resolvable references gates a decision record | cold read with references should be a gate | said | stated | none |
| c2  | constraint | Default acceptance: decisions stand until shown wrong | most will be ok until proven wrong | said | stated | none |
| a1  | assumption | The cold-read gate and the presumption lifecycle ship as the separate follow-up change add-intent-cold-read-gate | none | none | assumed | none |

Note on `said`: the transcript text has a newline between "gate)" and "2.";
the cell holds the normalized form (whitespace runs collapsed to one space,
trimmed), and `said_sha256` hashes that normalized form, as the Requirement
*Phrase integrity* pins.

## Decision: d5-create-proposals

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T16:40:00Z |
| source       | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:17e75997 |
| said         | ok create the change proposals |
| said_sha256  | 443e4e514f87cdda78c354f07ed0330c2ba9612733c824d630dc8b0f0061875d |
| frame        | pi:01a26584-5a66-76e8-a3d9-ed47bc59e208:cd8a8f26 |
| frame_sha256 | 693ff333b2d5d2b9d5cb3a1f1b6066e336a2e830879379c3dbfe78adfdf13882 |
| assent       | selected |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| next | draft the decision-event record and the cold-read gate as an openspec change proposal | yes | proposals |
| push | Should I push them? | no | |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| p1  | purpose    | Turn the decision-event design into openspec change proposals | create the change proposals | said | stated | none |
| e1  | end_state  | Change proposals exist for the decision record and the cold-read gate | the decision-event record and the cold-read gate | option:next | ratified | none |
| a1  | assumption | Two changes, split by concern: record plus integrity checks first, cold read plus acceptance second | none | none | assumed | none |

## Decision: d6-slim-to-spk-scope

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T17:31:25Z |
| source       | pi:01a2661c-8b7d-76e8-a3d9-ed487827ab82:b3d8a0ce |
| said         | good lets update all from this repo |
| said_sha256  | 882fb9b8c47e940d191a27734cfad687a6f9ac370ad4cb30d9b485c9b903dfd7 |
| frame        | pi:01a2661c-8b7d-76e8-a3d9-ed487827ab82:c692cd85 |
| frame_sha256 | 7ce78df33c923fb03731b35cbfba880f9ea3578a6f9520696f6fa3a6a3a11e0f |
| assent       | selected |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| recommended | Merge the two changes into one slimmer `intent-record` change: the shape, quote, grade and slot checks, plus the spec-row link. 2. Spin off a terapia ticket for capture and verification, and a wai ticket for the cold-read and acceptance gate. | yes | all from this repo |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| c1  | constraint | One slimmer intent-record change: shape, quote, grade and slot checks plus links from the record to spec rows | Merge the two changes into one slimmer `intent-record` change | option:recommended | ratified | [[intent.record.layer.grounds_resolve]], [[intent.record.layer.intent_rooted]] |
| c2  | constraint | Transcript capture and verification, and the cold-read and acceptance gate, leave specodelic and are tracked as tickets | Spin off a terapia ticket for capture and verification, and a wai ticket for the cold-read and acceptance gate | option:recommended | ratified | [[intent.record.layer.fidelity_not_claimed]] |
| c3  | constraint | Edits happen only in the specodelic repository; work for other tools becomes bd tickets in it | all from this repo | said | stated | none |
| a1  | assumption | The change add-intent-cold-read-gate is withdrawn (removed from openspec/changes), not kept as a stub | none | none | assumed | none |
| a2  | assumption | Spec rows grounded only by assumed rows are surfaced as an advisory, in place of the withdrawn read-back gate | none | none | assumed | [[intent.record.layer.assumption_surface]] |
| a3  | assumption | Tiers leave the event table, since only the withdrawn gate used them | none | none | assumed | [[intent.record.layer.shape_closed]] |

## Decision: d7-review-calls

| field        | value |
|--------------|-------|
| captured_at  | 2026-12-11T17:31:25Z |
| source       | pi:01a2661c-8b7d-76e8-a3d9-ed487827ab82:b3d8a0ce |
| said         | good lets update all from this repo |
| said_sha256  | 882fb9b8c47e940d191a27734cfad687a6f9ac370ad4cb30d9b485c9b903dfd7 |
| frame        | pi:01a2661c-8b7d-76e8-a3d9-ed487827ab82:c692cd85 |
| frame_sha256 | 7ce78df33c923fb03731b35cbfba880f9ea3578a6f9520696f6fa3a6a3a11e0f |
| assent       | selected |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| calls | Confirm or overturn **DRAFT-002** and **CORR-001**. | yes | |

### Interpretation

| id  | kind       | text | quote | source | grade | grounds |
|-----|------------|------|-------|--------|-------|---------|
| a1  | assumption | "good" confirms both review findings left below the confidence gate: DRAFT-002 (transcript readers do not belong in spk) and CORR-001 (the T0 dodge in the cold-read design) | none | none | assumed | none |

Note on d6 and d7: one human message answered two asks in the same frame. The
format records one chosen option per decision, so the message appears as two
decisions with the same `source`. The confirmation in d7 is graded `assumed`
because "good" does not name either finding.
