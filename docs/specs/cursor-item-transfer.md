# Cursor item transfer

`src/c_api/container_inventory.rs` owns the shared bag/cursor/equipment transfer operations exposed by `C_Container.PickupContainerItem` and the legacy pickup/equip globals. This bounded correction follows the [cached addon comparison](../forever-addon-comparison.md), not a full inventory redesign.

## What it must do

- [x] Execute EasyFishing's exact sequence: `C_Container.PickupContainerItem(0, 5)`, `PickupInventoryItem(16)`, then `C_Container.PickupContainerItem(0, 5)` only when `CursorHasItem()` is true. A fishing pole (6256) moves to main hand; the displaced weapon (19019) returns to the original bag slot; cursor clears; item IDs/counts are conserved.
- [x] Equip the held pole into an empty equipment slot without creating a displaced item.
- [x] Both namespaced and legacy container pickup entry points pick up occupied slots, exchange incompatible held items with occupied bag slots, and drop held stacks into empty slots without losing stack counts.
- [x] INFERRED: merge compatible stacks up to the item catalog limit, leaving excess on the cursor. Identical item and payload data with no distinct owned identity are compatible.
- [x] INFERRED: after a successful ordinary pickup or drop, publish `BAG_UPDATE` for the changed bag followed by `BAG_UPDATE_DELAYED`, after the cursor state settles. Do not publish these events for an empty-slot no-op.
- [x] Empty-slot pickup with an empty cursor remains a no-op; existing equipment pickup and `EquipCursorItem` swap behavior remain available.

## How it works

- [Addon comparison investigation](../wiki/investigations/forever-addon-comparison.md).
- The existing equipment swap operation serves both `EquipCursorItem` and a cursor-holding `PickupInventoryItem`; the addon sequence does not acquire an extra API call.

## Implementation inventory

- `src/c_api/container_inventory.rs` — shared transfer operations and namespaced registration.
- `src/c_api/item_spell/c_container.rs` — owning namespace registrar installs the transfer operation alongside container queries.
- `src/lua_api/globals/inventory_verbs.rs` — legacy registrations route to the same operations.
- `src/lua_api/workarounds/temporary/container_default_shapes.rs` — superseded pickup no-op removed; later split/use and quest retirements are tracked by the [remaining workaround boundary](../wiki/systems/lua-api.md#remaining-container-default-shapes), not by this transfer proof.
- `src/c_api/mod.rs` — module declaration.

## Tests asserting this spec

`tests/inventory_verbs.rs`, in the existing grouped `integration` target:

- `fishing_cursor_transfer_preserves_both_items` — exact three-call sequence through both entry points.
- `fishing_cursor_transfer_equips_empty_destination` — no displaced item.
- `fishing_cursor_transfer_swaps_and_drops_bag_stacks` — occupied-slot exchange and empty-slot drop, seven-item stack conserved.
- `fishing_cursor_transfer_namespace_preserves_pickup_and_empty_slot_behavior` — namespace pickup and empty-slot behavior.
- Existing pickup and `equip_cursor_item_*` regressions preserve prior supported operations.

## Evidence

Cached EasyFishing `EasyFishing.lua`, `EquipBagPole`, from CurseForge project 1686925:

| Package | File ID | SHA-256 |
| --- | --- | --- |
| EasyFishing-1.6.0.zip | 8835476 | `2780b0ff58d551ecae721f0c8ccb32103ee48a82601c83f939abcbab733cacb3` |
| EasyFishing-1.7.6.zip | 8935539 | `1fa9c16cead0ca611d3e7348a13a409719def1aaec3def7733e29be51308ebcd` |

Local Forever 1.60.1.69913 authored evidence:

- `Blizzard_APIDocumentationGenerated/ContainerDocumentation.lua:419–429` declares namespaced pickup with bag and slot arguments.
- `Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua:2044–2067` passes cursor-held items to `PickupInventoryItem` for auto-equip.
- `Blizzard_UIPanels_Game/Camelot/BankFrame.lua:382` and Mainline `ContainerFrame.lua` use namespaced bag pickup.

These sources and focused tests establish the bounded transfer contract, not complete native inventory conformance or full EasyFishing compatibility.

Development proof: exact-transfer RED 0/4 at `0f236b638` plus tests; focused inventory-module GREEN 25/25 at `215a4080a`, including four new regressions and existing pickup/equip tests. No full-addon runtime proof is claimed.

## Known gaps (current cycle)

None for the bounded transfer contract. Independent verification at `d40397025` passed all 25 inventory regressions, the existing C_Container shape test, formatting/readability, default/Forever compilation, and Forever startup with `[]` Lua errors. See the [comparison verification record](../forever-addon-comparison.md#independent-verification).

## Out of scope

- Existing `CursorInfo::Item` stores ID/count/origin, not item hyperlinks, enchants, or gems. Transfers do not preserve those unsupported metadata fields; this change does not expand `BagItem`, `EquippedItem`, or `CursorInfo`.
- Equipment retains the existing one-item, unvalidated slot model. Stack splitting/merging, item eligibility, bag capacity, bank state, security/combat restrictions, and event-lifecycle fidelity are not introduced.
- No `EquipItemByName`, addon fallback, vendor edit, alternate-slot return, or new inventory subsystem.

## Cancel and replacement

The rules hold on all clients.

- [ ] VERIFIED (Retail 70688, Mists 70631, clean room 122): `ClearCursor()` uses one path for a bag item, a worn item and a split part. It releases the lock and clears the cursor. INFERRED there: the item does not move, no stack merges, and no `BAG_UPDATE` or `PLAYER_EQUIPMENT_CHANGED` follows. The other clients are INFERRED.
- [ ] `ClearCursor()` returns a bag item, worn item, bank item, equipped bag or split part to its source, and held copper to the wallet. Nothing is lost or doubled.
- [ ] INFERRED: a new pickup first returns the held payload in the same way.
- [ ] INFERRED: an item that a drop displaces belongs in the bag slot that the dropped item left; `ClearCursor()` puts it there.
- [ ] If another item has the source slot, the cursor keeps its item and a new pickup is refused.
- [ ] `DeleteCursorItem()` destroys only the held units (VERIFIED for the Retail delete dialog, R88h237). INFERRED: held copper stays on the cursor.
- [ ] INFERRED: `PickupPlayerMoney()` sends `PLAYER_MONEY` once, also when it replaces held copper.
- [ ] INFERRED: copper that `SetTradeCurrency` offered leaves the wallet when `PickupTradeMoney` takes it.
- [ ] A stack does not go into an equipment slot, because the slot holds one item.
- [ ] INFERRED: a merchant offer is not paid and an item that waits for the equip confirmation is still in its slot. So a drop into a bag, a bag slot, an equipment slot, a trade or a guild bank stores no copy. `PutItemInBackpack()` and `PutItemInBag()` do not buy a held offer (native behavior UNKNOWN).
- [ ] `PutItemInBackpack()` keeps the link and the durability of the held item.
- [ ] INFERRED: the repair cursor, `C_ItemInteraction.SetPendingItem` and the Retail keystone slot return the held item before they clear the cursor. If another item has the source slot, they refuse and the cursor keeps its item.

Difference from the client: the simulator takes the item out of its slot at pickup. So a return changes the slot again and sends the bag events of that change. The native lock events of a drag (`ITEM_LOCK_CHANGED`, `ITEM_UNLOCKED`) are not modeled for ordinary pickups. A worn item returns without its enchant and gems, as in each transfer of this model.
