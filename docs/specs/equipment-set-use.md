# Equipment set use

Using a set moves items between the carried bags and the equipment slots. No item is made or lost. This applies to Wrath, Mists, PTR, Forever, Era and Anniversary. Retail has its own path, `retail_relocation.rs`.

## Requirements

- [ ] The old item takes the bag slot of the new item. An item in a slot that the set saves as empty goes to the first free slot of a general bag (bags 0-4). A profession bag gets no equipment.
- [ ] Without a free slot for each removed item, nothing moves, `UseEquipmentSet` reports failure and the bags-full error shows. INFERRED: the client stops the whole set.
- [ ] If the player does not carry a saved item, the worn item stays, the other items move and the missing-item error shows with the set name.
- [ ] Forever finds the saved instance (VERIFIED R88h218: a set loses an item with its instance). The other clients find a copy by item ID (INFERRED).

## Errors

| Client | Bags full | Missing item | `UI_ERROR_MESSAGE` |
|---|---|---|---|
| Wrath | `EQUIPMENT_MANAGER_BAGS_FULL` | `EQUIPMENT_MANAGER_MISSING_ITEM` | text |
| Others | `ERR_EQUIPMENT_MANAGER_BAGS_FULL` | `ERR_EQUIPMENT_MANAGER_MISSING_ITEM_S` | error number, text |

VERIFIED: the texts (client string tables) and the use of the bags-full text in `EquipmentManager.lua`. INFERRED: the client sends the event for both errors.

## Not done

- An enchant or gems of an item that goes to a bag: `BagItem` has no field for them.
- The combat limit (`ERR_EQUIPMENT_MANAGER_COMBAT_SWAP_S`).
- UNKNOWN: if `EQUIPMENT_SWAP_FINISHED` comes with false after a failure. The simulator does not send it.

## Code and tests

- `crates/sim-items/src/c_api/item_spell/c_equipment_set/carried_relocation.rs`
- `tests/equipment_set_carried_items.rs`, `tests/wrath_character_pane.rs`, `tests/c_item_api.rs`, `tests/api_shape_equipment_set.rs`, `tests/forever_ui63.rs`
