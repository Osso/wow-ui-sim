# Patch 5.5.4 API page audit

Audit the pinned [5.5.4 source](../../data/third-party/warcraft-wiki/patch-api/sources/5.5.4-api-changes.wikitext) as Mists Classic, not the original retail MoP line. [Audit decision](../wiki/investigations/patch-5-5-4-api-audit.md) describes evidence boundaries.

## What it must do

- [x] Preserve the resources-only page's zero API inventory and four metadata rows; do not expand linked diffs.
- [x] Probe any inventory rows under `client-mists`, using the Mists cached UI and active interface `50504`.
- [x] Keep supersession within a register's explicit client line; legacy unlabeled registers remain retail.
- [x] Reject a sweep executed under the wrong client profile.
- [x] Preserve every existing retail sweep's observations and exact known-gap sets.
- [x] Reproduce all historical registers/extracts, retaining precisely the inherited extract failures.
- [x] Validate committed evidence from a clean relocated checkout and after unrelated later work.

## How it works

- [Audit](../wiki/investigations/patch-5-5-4-api-audit.md).
- [Profile selection](../wiki/systems/client-profiles.md).
- [Validator portability](../wiki/investigations/patch-audit-validator-portability.md).

## Implementation inventory

- `tools/gen_patch_wikitext_register.py`: opt-in `client_line` metadata.
- `tools/extract_patch_non_inventory.py`: opt-in positional navigation rendering.
- `tests/common/publication_sweep.rs`: client-line supersession boundary.
- `data/patch-api/evidence/5.5.4-session-2026-10-08/`: pinned source and proof artifacts.

## Tests asserting this spec

- `tools/test_gen_patch_wikitext_register.py`.
- `tools/test_extract_patch_non_inventory.py`.
- `tests/patch_5_5_4_publication_sweep.rs`: Mists cached SharedXML discovery and same-line controls.
- `tests/publication_sweep_client_lines.rs`: retail cross-line, ordering and wrong-profile controls.

## Known gaps (current cycle)

No unfinished page-inventory contracts. Full-Game preload and linked-diff/native parity remain explicit exclusions.

## Out of scope

Linked GitHub diffs are pointers, not an enumerated API contract. No native-client signature/output/behavior parity follows from an empty publication inventory. No runtime API implementation or retirement is justified by this source revision. Full-Game preload is blocked at a retained self-anchor error and is not a completion claim for this empty inventory.
