# Forever gamepad Loot All

VERIFIED: Forever `LootFrameDocumentation.lua:11` declares `C_LootFrame.TryAutoLoot()`. `Blizzard_UIPanels_Game/Mainline/LootFrame.lua:338–352` binds the original gamepad footer prompt to it.

## What it must do

- [ ] INFERRED: Claim each eligible item through the normal inventory transaction. Retain a slot when its item cannot enter inventory.
- [ ] INFERRED: Report the removed slots and close the original loot window when the source is exhausted.

## How it works

- [Loot claim](loot-claim.md)

## Implementation inventory

- `src/c_api/c_loot.rs`: Shared slot transaction and Forever auto-loot request.

## Tests asserting this spec

- `tests/forever_gamepad_auto_loot.rs`: Original gamepad prompt, two distinct item grants and window closure.

## Known gaps (current cycle)

- UNKNOWN: Native failure/notification order for full bags, roll/bind restrictions and currency settlement.

## Out of scope

- Physical controller input and unsupported loot-slot transactions.
