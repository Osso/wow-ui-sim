# Forever gamepad Loot All

VERIFIED: Forever `LootFrameDocumentation.lua:11` declares `C_LootFrame.TryAutoLoot()`. `Blizzard_UIPanels_Game/Mainline/LootFrame.lua:338–352` binds the original gamepad footer prompt to it.

## What it must do

- [ ] INFERRED: Claim each eligible item through the normal inventory transaction. Retain a slot when its item cannot enter inventory.
- [ ] INFERRED: Report the removed slots and close the original loot window when the source is exhausted.

## How it works

- [Loot claim](loot-claim.md)

## Implementation inventory

- `crates/sim-items/src/c_api/c_loot.rs`: Shared slot transaction and Forever auto-loot request.

## Tests asserting this spec

- `tests/forever_gamepad_auto_loot.rs`: Original gamepad prompt, two distinct item grants and window closure.

## Known gaps (current cycle)

- VERIFIED (R88h169): the UI calls TryAutoLoot once and has independent slot-clear, slot-change, bind-confirm, inventory-full and close handlers. UNKNOWN: Native traversal order, failure policy, bind/roll behavior and the native close boundary.

## Out of scope

- Physical controller input and unsupported loot-slot transactions.
