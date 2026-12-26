# Item use

A use of an item casts its use spell, as `CastSpellByID` casts a spell. The clean room answer is 306. VERIFIED means Retail and Mists, unless a line says other. INFERRED for all lines: PTR and Forever do as Retail; Wrath, Era and Anniversary do as Mists.

## What it must do

### Entrances

- [ ] These entrances use the same code: `UseContainerItem`, `UseInventoryItem`, `UseItemByName`, `/use`, `UseHearthstone`, the prompts before a use, and an action button with an item. INFERRED: a button uses the item as its name does, and a confirmed prompt uses the current target.
- [ ] An item without a use spell does nothing and sends no event (VERIFIED on Mists).
- [ ] The unit of a use is a text or a number. Other types, as the `onSelf` flag of old callers, name no unit (INFERRED).
- [ ] An item can cast a spell that the player does not know.
- [ ] Retail, PTR and Forever: a toy of the player casts its use spell. INFERRED: as an item that is in no bag, without a check of level or class. On Mists a toy casts nothing.
- [ ] Era and Anniversary: an item with a mount spell goes through the same cast, so its end mounts the player if the mount data has a collected mount for the spell. On the other clients the use of such an item teaches the mount.

### Refusals

- [ ] The checks of the item come first and send `UI_ERROR_MESSAGE` only. VERIFIED: a level that is too low gives `ERR_SCALING_STAT_ITEM_LEVEL_TOO_LOW` on Retail and `ERR_CANT_USE_ITEM` on Mists; a wrong class gives `ERR_CANT_USE_ITEM` (the simulator has classes only for Retail and PTR).
- [ ] The checks of the cast come second and send `UI_ERROR_MESSAGE`, then `UNIT_SPELLCAST_FAILED`, without `UNIT_SPELLCAST_SENT` (VERIFIED).
- [ ] An item on cooldown gives `ERR_POTION_COOLDOWN`, `ERR_FOOD_COOLDOWN` or `ERR_ITEM_COOLDOWN`. VERIFIED: the spell category selects the text. INFERRED: 4 and 79 are potions, 11 and 59 are food and drink. An item does not wait in the queue window.
- [ ] A spell with bit 28 of `SpellMisc.Attributes_0` (`data/peaceful_spells/`) is refused in combat with `SPELL_FAILED_AFFECTING_COMBAT`, also without an item.
- [ ] A second use while the same spell is cast does nothing and sends no event (VERIFIED on Mists).

- [ ] An item with a positive `ItemEffect.Charges` and no charge left gives the text of `SPELL_FAILED_NO_CHARGES_REMAIN` in `UI_ERROR_MESSAGE` and no event of a cast (VERIFIED, answer 309).

### Cooldown

- [ ] The use starts only the global cooldown, if the use spell has one. The cooldown of the item starts when the cast succeeds (VERIFIED).
- [ ] The own time, the category time and the category come from `ItemEffect`; an absent value (a time below 0, a category of 0) comes from the spell. A time of 0 in `ItemEffect` replaces the time of the spell (VERIFIED).
- [ ] The own time belongs to the item, so two items with one use spell do not share it. The category time belongs to all items and spells of the category (VERIFIED).
- [ ] All queries of an item give one pair: the cooldown that ends last of the item, its category, the charges of its spell, and the global cooldown if the spell waits for it. VERIFIED on Mists; the choice of the last end is INFERRED on Retail. The tooltip does not count the global cooldown (INFERRED).
- [ ] Events of a success: `UNIT_SPELLCAST_SUCCEEDED`, `BAG_UPDATE`, `ACTIONBAR_UPDATE_COOLDOWN`, `BAG_UPDATE_COOLDOWN`, `BAG_UPDATE_DELAYED`, `SPELL_UPDATE_COOLDOWN`. VERIFIED from `BAG_UPDATE` on; the place of the first event is a choice of the simulator.
- [ ] On Retail, PTR and Forever the cooldown of a normal spell also sends `BAG_UPDATE_COOLDOWN` (VERIFIED on Retail). On Mists it does not (VERIFIED).

### Stack

- [ ] A cast that succeeds takes one charge. A negative `ItemEffect.Charges` takes one item from the stack with its last charge; an item with a positive value stays with 0 charges; 0 takes nothing. A stopped or refused cast takes nothing.
- [ ] The charges belong to the stack and move with it (VERIFIED, answer 309: one set of values for each stack). Choices of the simulator: a split copies the charges, stacks with different charges do not join, and after the last charge of a stack the other pieces are full again.
- [ ] A change of the charges sends `ACTIONBAR_SLOT_CHANGED` for each slot of the item, also of a macro, then `ACTIONBAR_UPDATE_COOLDOWN` and `BAG_UPDATE_COOLDOWN`, and no `BAG_UPDATE`. A change of the stack sends the slot events, `BAG_UPDATE` and `BAG_UPDATE_DELAYED`, and on Retail `ITEM_COUNT_CHANGED` (VERIFIED, answers 308 and 309).

### Tooltip

- [ ] The line `ITEM_SPELL_CHARGES` with the charges that are left comes directly after the `Use:` line, in white; with 0 left it is `ITEM_SPELL_CHARGES_NONE`. Full charges of 0 and -1 have no line. A link or an ID shows the full charges (VERIFIED on Retail and Mists, answer 309; INFERRED on the other clients). INFERRED: the line type, and that the line is there when the simulator shows no `Use:` line.

### Action bar

- [ ] `PlaceAction` puts an item from a bag or from the equipment on a button, and the item stays in its place (INFERRED on the original clients). See also [Forever placement](forever-bag-action-placement.md).
- [ ] The button has the cooldown of the item, and [its count](action-count-outputs.md#what-the-count-of-a-slot-reads). INFERRED: a toy is an item action and has the cooldown of its item. `IsItemAction`, `IsStackableAction` and `IsEquippedAction` read the item.

- [ ] After the last item the slot stays, with a count of 0. If the item teaches a spell that the player now knows, and is no weapon, the slot changes to that spell (VERIFIED, answer 308).

## Sources

- `tools/gen_item_use.py` writes `data/item_use/<client>.bin` from `ItemEffect`; `provenance.json` has the builds and hashes. Era and Anniversary share one file.
- `tools/gen_spell_recovery.py` also writes the use spells of the items of Retail, PTR and Forever.
- `tools/gen_cast_times.py` writes `data/peaceful_spells/`.

## Implementation inventory

- `src/c_api/item_spell/item_cast.rs`: checks of the item, times, query, stack.
- `src/c_api/item_spell/item_charges.rs`: the charges of owned items.
- `src/item_use_data.rs`, `src/peaceful_spells.rs`: the tables.
- `src/lua_api/globals/combat_verbs.rs`: the common cast and its refusals; `combat_verbs/recovery.rs`: the cooldowns and events.

## Tests asserting this spec

`tests/item_use.rs`; `tests/container_split_use.rs`, `tests/item_use_by_name_api.rs` and `tests/item_use_confirmation_api.rs` for the entrances.

## Known gaps

- A Hearthstone runs its cast and its cooldown, but the player does not travel.
- Only the use of an item sends the slot events and `ITEM_COUNT_CHANGED`. Loot, purchase, trade and mail also change stacks, and do not send them.
- PTR and the original clients have no `Use:` line in the tooltip of an item. The line of the charges is in its place.
- Food, drink and most potions have no effect on health, mana or auras.
- The error text of a normal spell on cooldown is UNKNOWN; it sends `UNIT_SPELLCAST_FAILED` only.
- No model: the check for movement, a cooldown that an event starts, auras that allow a spell in combat, the cooldown after a trinket is put on, a potion cooldown that waits for the end of combat.
- INFERRED: a second use of the item of the active mount casts again; the toggle test is known only for the entrances of spells.

## Out of scope

Quest log special items: they have their own requests.
