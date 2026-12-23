# Wrath loot window, group loot and party frames

## What it must do

A loot window and a group loot roll open without a Lua error, and their actions change the loot state.

- [x] VERIFIED (FrameXML `LootFrame.lua:96-99`): `GetLootSlotInfo` returns texture, name, quantity, quality, locked; `LootSlotIsItem` gives 1 for an item slot.
- [x] VERIFIED (FrameXML `LootFrame.lua:339`): `GetLootRollItemInfo` returns three ineligibility reasons and the enchanting skill after `canDisenchant`.
- [x] INFERRED: a roll type without a supplied reason gives the reason string that names it.

## Not modeled

- Coin slots, master loot (`GiveMasterLoot`), keyring keys.
- The window stays open when its last item is taken.

## Implementation inventory

- `src/lua_api/globals/state_backed_queries.rs`, `real/wrath_globals/loot.rs`.
- `src/wrath/compat_bootstrap.lua`.

## Tests asserting this spec

- `tests/wrath_social_frame.rs`, `tests/admin_encounter_api.rs`.
