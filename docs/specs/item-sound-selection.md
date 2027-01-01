# Item sound selection

The original Professions customer-order flyout requests an item drop sound before it applies a selected recraft item. Retail and Forever declare `C_Sound.PlayItemSound` in `SoundDocumentation.lua:41`; `Blizzard_ProfessionsCustomerOrders.toc:6` selects the form XML, which loads the Lua handler at `Blizzard_ProfessionsCustomerOrdersForm.lua:97–116`.

## What it must do

- [ ] INFERRED: Supply ordinary sound-kit slots by owned item ID and `Enum.ItemSoundType`; resolve the location at the time of each call and submit the selected kit to the shared sound playback path. A missing item or missing slot submits nothing. Do not replay a kit from a different slot.
- [ ] VERIFIED (R88h195, Retail 70688): the four ordinary slots select Pickup, Drop, Use and Close independently; even a selected zero is forwarded. The simulator does not infer an item group from item type.

## How it works

- [Sound and scenario consumer evidence](../wiki/investigations/consumer-selection-and-red-proof.md#scenario-areas-anima-requests-and-recraft-sound).

## Implementation inventory

- `src/c_api/c_sound.rs` resolves the item and submits the kit.
- `crates/sim-base/src/lua_api/state/sim_state.rs` owns the supplied ordinary item sound kits.

## Tests asserting this spec

- `tests/player_requests.rs::original_recraft_flyout_requests_item_specific_drop_sounds` (Retail; Forever has no [crafting orders](crafting-order-lifecycle.md)) exercises the selected original Drop handler with two owned items.

## Known gaps (current cycle)

- [ ] UNKNOWN: the item condition for the fixed-kit branch and Lua-facing errors for malformed arguments.

## Out of scope

Native ItemGroupSounds catalog import and audio backend behavior for kit zero.
