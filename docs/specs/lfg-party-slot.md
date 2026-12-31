# LFG party slot

The Retail Queue Status menu uses the active LFG party slot to identify the associated category. See [queue availability](group-finder-queue-availability.md) for the separate queued-entry and service inputs.

## What it must do

- [x] The original Retail dropdown marks the supplied party category active and colors its title green. A replacement observation can select a different slot and category without joining a queue.
- [ ] **INFERRED:** `A_Admin.SetLfgPartySlot(slot, category, teleportAllowed?, complete?, serverBackfill?)` supplies a positive slot/category pair and marks the party as LFG. Nil clears the association. Leaving the party clears it as well. The observation does not set the player's current instance.
- [ ] `HasLFGRestrictions()` (all clients) is true for a group of the finder until the group ends. VERIFIED on Mists and Retail (answer 537): it reads a flag of the group, not the flag of `IsPartyLFG`. INFERRED: the server sets both together. Test: `tests/window_requests.rs`.
- [ ] **INFERRED:** the three optional flags are independent host observations; absent observations are false. The original `GetLFGMode` distinguishes teleport and completion based on these reads. The battlefield branch uses the active category `LE_LFG_CATEGORY_BATTLEFIELD`, not the current instance type.
- [ ] **INFERRED:** `GetPartyLFGID()` returns zero when there is no supplied party slot. `GetLFGCategoryForID` uses the active party association first, then a unique category in the supplied queue rows, and otherwise returns zero. Conflicting queue rows alone do not establish a category.

## Evidence and applicability

- **VERIFIED (Retail 70783 selection):** `Blizzard_QueueStatusFrame_Mainline.toc:4–8` loads `Mainline/QueueStatusFrame.lua`. Lines 810–832 add the party slot; lines 1433–1451 use `IsLFGModeActive` to mark the original title. `Blizzard_LFGUtil_Mainline.toc:5–8` loads `Shared/LFGUtilShared.lua:83–90`, which compares the slot's category. `Blizzard_LFGUtil/Mainline/LFGUtil.lua:20` defines `IsInLFDBattlefield` in Lua, so the simulator does not register it. These call sites describe the two legacy globals; the pinned generated declarations do not list them. The same active branch immediately reads `IsAllowedToUserTeleport`, `IsLFGComplete`, `IsServerControlledBackfill`, and conditionally `IsInLFDBattlefield` (`LFGUtilShared.lua:65–78`, `QueueStatusFrame.lua:1454–1495`). The Retail 70688 secure-publication ledger records the first three global names; their value semantics are not established by that ledger.
- **INFERRED:** A host-supplied association models what the selected consumer reads. The original temporary fallback's zero return shape remains for unsupplied state. No numeric category is guessed for an unknown slot.

## How it works

- [System model](../wiki/systems/lfg-party-slot.md)
- [Queue availability](group-finder-queue-availability.md)

## Implementation inventory

- `src/c_api/c_lfg_info.rs`: queries the active party association and supplied queue rows; registers the host input.
- `src/lua_api/globals/group_verbs.rs`: clears the association when the party is cleared.

## Tests asserting this spec

- `tests/lfg_queue_consumers.rs::supplied_party_slot_selects_original_queue_menu`: two slot/category pairs through the selected Queue Status title, followed by the distinct teleport and completion modes of the original `GetLFGMode`.

## Known gaps (current cycle)

- [ ] The native no-party shape and category lookup precedence remain unknown.

## Out of scope

LFG instance teleport, backfill, queue submission and other profiles' slot behavior.
