# Decisions — add-intent-decision-record

Decision record for this change. It is the format's first use, written by
hand before `spk intent capture` exists; the hashes were computed from the
transcript. Sources point into the pi session store
(`pi:<session-id>:<message-id>`).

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
| tier         | T1 |
| tier_reason  | sets direction for a new capability; reversible, no public interface yet |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind      | text | quote | source | grade |
|-----|-----------|------|-------|--------|-------|
| p1  | purpose   | Keep recording the human's intention as the root of requirements | recording the human intention was ok | said | stated |
| e1  | end_state | Requirements get defined with less human involvement than today | a more autonomous definition of requirements | said | stated |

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
| tier         | T1 |
| tier_reason  | sidecar is reversible and avoids a format Revision |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| a | (a) A sidecar in `proposal.md`, no format change. This is my recommendation: start here and earn the format change. | yes | first lets do an investigation across all pi/omp/codex conversations |
| b | (b) A provenance cell on each row. That's a format revision, and `row_shape_closed` means every pack and checker has to move with it. | no | |

### Interpretation

| id  | kind       | text | quote | source | grade |
|-----|------------|------|-------|--------|-------|
| c1  | constraint | No format Revision; provenance lives in a sidecar | A sidecar in `proposal.md`, no format change | option:a | ratified |
| c2  | constraint | Ground the design in real session traces before designing | grounding against true traces | said | stated |
| a1  | assumption | The sidecar is a separate `decisions.md` file, not a section inside `proposal.md`, so its fixed-schema tables stay separate from free proposal prose | none | none | assumed |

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
| tier         | T1 |
| tier_reason  | widens the record shape; reversible before archive |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind       | text | quote | source | grade |
|-----|------------|------|-------|--------|-------|
| c1  | constraint | A decision record carries the context the phrase needs, not the phrase alone | a human frase does not make any sense without the context | said | stated |
| a1  | assumption | The minimum context is the answered agent message (frame), content-hashed, plus its full option set | none | none | assumed |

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
| tier         | T1 |
| tier_reason  | shapes the gate design; reversible before archive |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Interpretation

| id  | kind       | text | quote | source | grade |
|-----|------------|------|-------|--------|-------|
| c1  | constraint | A cold read with resolvable references gates a decision record | cold read with references should be a gate | said | stated |
| c2  | constraint | Default acceptance: decisions stand until shown wrong | most will be ok until proven wrong | said | stated |
| a1  | assumption | The cold-read gate and the presumption lifecycle ship as the separate follow-up change add-intent-cold-read-gate | none | none | assumed |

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
| tier         | T1 |
| tier_reason  | planning artifacts only; nothing is implemented |
| originator   | human |
| interpreter  | agent:pi/claude |
| verifier     | none |

### Options

| option | text | chosen | edits |
|--------|------|--------|-------|
| next | draft the decision-event record and the cold-read gate as an openspec change proposal | yes | proposals |

### Interpretation

| id  | kind       | text | quote | source | grade |
|-----|------------|------|-------|--------|-------|
| p1  | purpose    | Turn the decision-event design into openspec change proposals | create the change proposals | said | stated |
| e1  | end_state  | Change proposals exist for the decision record and the cold-read gate | the decision-event record and the cold-read gate | option:next | ratified |
| a1  | assumption | Two changes, split by concern: record plus integrity checks first, cold read plus acceptance second | none | none | assumed |
