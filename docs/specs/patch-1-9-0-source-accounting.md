# Patch 1.9.0 frozen SOURCE accounting

Bounded accounting of page278324/revision2690597/timestamp2020-04-05T21:06:37Z from `data/third-party/warcraft-wiki/patch-api/source-cache/legacy-2026-10-09/manifest.json`. Revision date is not release date. [Audit](../wiki/investigations/patch-1-9-0-api-audit.md) records proof epochs.

## What it must do

- [x] Validate exact body/response/manifest/pin/manifest-linked101-page registry before deriving every literal occurrence and count.
- [x] Reject populated-boundary omissions, count mutations, invented inventory/signatures/defaults/prose/headers/templates and model/runtime/native claims; reject source mutations.
- [x] Preserve unexpanded redirect and precise UNPROVEN contracts; zero meaningful modeled/runtime/native subset.
- [x] Keep original Retail, Era and Forever histories separate; newer1.10.0 separately queued unapplied.
- [x] Retain own SOURCE RED/GREEN, own-base default-byte/error replay and copied archive replay without Git/target/current tools/network.
- [x] Reject serialized ledger/log tampering and exactly restore bytes/seal map; preserve immutable original seals/archive separately from later actual revision/cwd/argv/env-key/time/fullstream/hash receipts.

## How it works

- [SOURCE audit](../wiki/investigations/patch-1-9-0-api-audit.md)

## Implementation inventory

- `data/patch-api/evidence/1.9.0-session-2026-10-09/audit.py`: literal ledger, frozen identity and historical replay.
- Evidence `capture_defaults.py`: own-base capture, refusing overwrite.
- Evidence `historical-tools/`: unchanged own-base tools; shared tools untouched.

## Tests asserting this spec

- Evidence `test_source_accounting.py`: exact occurrences/counts, omissions/inventions, source mutations, histories/default replay.
- Evidence `test_portable.py`: copied replay and serialized ledger/log rejection/restoration.

## Known gaps (current cycle)

- [ ] Target revision/content, patch-specific deltas, callable identities, arguments/returns/defaults, event payloads, transitions, security and native equivalence remain absent/UNPROVEN; main owns separate target research.

## Out of scope

Target expansion, guessed aliases/defaults/shims, runtime/vendor/shared-tool/cache edits, broad/check/final gates and operations. Main owns integration, independent acceptance and parent meaningful-behavior/native closure.
