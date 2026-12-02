# LFG ready checks

Retail exposes an LFG ready check and its independent battleground list. The LFG **role** check is a different prompt and state.

## What it must do

- [x] VERIFIED (R88h155, native 70688): the name query reads the first battleground entry, not a later entry.
- [ ] VERIFIED (R88h155, native 70688), without a simulator test here: the first result of `GetLFGReadyCheckUpdate()` is the active flag. The second result is whether the battleground list is nonempty, even when the active flag is false. The name query returns one nil when the first entry cannot be resolved.
- [x] VERIFIED (pinned 70783 UI): the original prompt displays the supplied battleground name on `LFG_READY_CHECK_SHOW`. The original Ready button submits `true` and hides the frame. The source also uses `UNKNOWN` for non-battleground checks; the test does not exercise that branch.
- [x] INFERRED: `CompleteLFGReadyCheck` records the outgoing local response without changing the supplied check, changing its battleground list, or publishing a server event. Native immediate state changes and server acknowledgments are UNKNOWN.

## How it works

- [LFG ready-check model](../wiki/systems/lfg-ready-check.md)

## Implementation inventory

- `src/lua_api/globals/real/lfg_ready_check.rs` — host observation, queries and outgoing response.

## Tests asserting this spec

- `tests/social_restriction_consumers.rs::original_lfg_ready_check_names_the_supplied_battleground` — two first names, hide event and original Ready button.

## Known gaps (current cycle)

- [ ] UNKNOWN: native inactive list retention and response arbitration.

## Out of scope

- The Forever Camelot TOC does not select this popup. Other profiles retain their previous behavior. Queue settlement remains host-owned.
