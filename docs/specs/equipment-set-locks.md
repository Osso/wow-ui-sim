# Locked items of an equipment set

`C_EquipmentSet.EquipmentSetContainsLockedItems` tells whether a saved equipment set has a locked item, on every client. The simulator derives the lock from its inventory models; a script can supply it. See the [model](../wiki/systems/equipment-set-locks.md).

## What it must do

- [ ] Publish the numeric saved-set-ID query on every client, from one model. INFERRED on Era and Anniversary: they use the Mists rule; their selected vendor files do not call it. Wrath 3.3.5 has no `C_EquipmentSet`; the namespace there is a simulator model.
- [ ] Return exactly one boolean and never raise an error for a numeric set ID. VERIFIED on Mists 5.5.4.70631 (clean room request 118): the lock test is that of `IsInventoryItemLocked` and the container `isLocked`; one locked item is enough; ignored slots and missing items do not count; an empty set gives false; combat has no effect. The simulator reads the lock from the cursor, the mail draft, the player's trade offer and the inventory slot. INFERRED: Retail does the same; its native helper is equal, but its link to the Lua function is UNKNOWN. INFERRED: PTR and Forever follow Retail. UNKNOWN: items in the bank while it is closed.
- [ ] INFERRED: an unknown set ID gives false.
- [ ] The original "Equip Set" button equips the set without any admin call, and refuses while an item of the set is on the cursor.
- [x] `A_Admin.SetEquipmentItemLock(itemID, locked)` supplies or replaces one explicit boolean observation, which wins over the derived state; missing/nil/non-boolean inputs error without mutation. `A_Admin.ClearEquipmentItemLock(itemID)` removes only that observation and returns to the derived state. Neither operation equips gear or sends events.
- [x] A lock outside the saved set does not affect the result; resaving changes membership immediately.
- [x] The original runtime-selected `EquipmentManager_EquipSet` rejects locked saved sets without changing equipment or starting a swap, equips unlocked sets, and follows replacements/relocking without leaking observations between environments.

Retail and Forever save the item instance, so another copy of the same item does not lock the set. The other clients save only the item ID: there, any held copy locks the set. Observations use item IDs on all clients. These are model limits, not native claims.

Declarations: pinned `Blizzard_APIDocumentationGenerated/EquipmentManagerDocumentation.lua:56–69` on Retail/PTR/Forever and `:53–65` on Mists. All require numeric `equipmentSetID` and return non-null boolean `hasLockedItems`. PTR line numbers were re-authenticated. Selected original consumers are Mainline `EquipmentManager.lua:259–266` on R/P/F and Wrath `EquipmentManager.lua:307–314` on Mists. FrameXML TOC selects `[Family]` at Retail `:99`, PTR/Forever `:105`; Mists selects `Wrath` at `:70`.

## How it works

- [Equipment-set state and original-consumer proof](../wiki/systems/equipment-set-locks.md).

## Implementation inventory

- `crates/sim-items/src/c_api/equipment_set_locks.rs` — derived lock state, supplied observations and query.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — observation map beside existing saved sets.
- `crates/sim-items/src/c_api/item_spell/c_equipment_set.rs` — namespace publication.
- `src/lua_api/globals/admin.rs` — host input publication.

## Tests asserting this spec

- `tests/api_shape_equipment_set.rs` — original-consumer equipment/swap transitions, the "Equip Set" button, cursor/mail/trade locks, saved-set changes, unknown sets and independent environments.

- `tests/c_item_api.rs` — on every client: a new set is not locked; an item on the cursor or in the mail draft locks it.

## Known gaps (current cycle)

The derived lock state (2026-12-23) is not compiled or tested yet. The proof below covers only the supplied observations; its missing-observation and unknown-set errors no longer exist.

## Out of scope

The Wrath global `EquipmentSetContainsLockedItems(name)`, item upgrades and `C_ItemUpgrade`, item-instance identity, combat/casting restrictions beyond the unchanged original consumer, native invalid-input wording, native secrecy and event-timing parity. Existing saved-set equip transitions are reused, not redesigned.

## Bounded proof — 2026-10-26

Runtime code/tests: GREEN `33b1723a0`, producer-only RED `7fea6a69f`, exact master baseline `503c63d27`. The sibling trees have byte-identical tests and differ only in `src/c_api/equipment_set_locks.rs`; RED returns constant false from the projection helper while preserving observation inputs.

| Profile | Exact GREEN cases | Original-consumer REDs | All-target compiler warnings | Raw stock before → after (unique/occurrences) |
|---|---|---|---|---|
| Retail | 6/6 | 3/3 intended failures | 0 | 8/10 → 8/10 |
| PTR | 6/6 | 3/3 intended failures | 0 | 214/280 → 214/280 |
| Forever | 6/6 | 3/3 intended failures | 0 | 26/26 → 26/26 |
| Mists | 6/6 | 3/3 intended failures | 0 | 6/12 → 6/12 |

Every case listed exactly one test before its isolated run. The original consumer is authenticated through the selected Game TOC and Lua source provenance. All four stock comparisons have zero added, removed or changed-count raw keys. Stock commands exit1 because unrelated residual Lua errors remain; this is not clean-startup or whole-client acceptance. Tests do not erase existing loader errors or patch vendor consumers.

Checks use `cargo check --all-targets --no-default-features --features sound,gui,casc,tools,client-<profile> --message-format=json-render-diagnostics -j1` through the canonical slot launcher; Cargo JSON and plain stderr both have zero compiler warnings. Formatting and manual Rust readability pass. Fresh child-only copies of current CVar bytes protect the original for every list/test/stock process. These are bounded simulator proofs, not native lock/default/secrecy parity.
