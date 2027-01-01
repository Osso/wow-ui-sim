# House exterior decor visibility

`C_HouseExterior.IsExteriorDecorHidden` and `SetExteriorDecorHidden` expose the exterior editor's visibility state. VERIFIED: Retail and Forever `HouseExteriorUIDocumentation.lua:141–147,182–189,217–225` declare the query, setter and synchronous `HOUSE_EXTERIOR_DECOR_HIDDEN_CHANGED` Boolean event. VERIFIED (R88h162, Retail 70688 and Forever 70707): the native getter reads an available setting or separate default byte; the setter parses the Boolean and writes when the setting is available. The selected Retail HouseEditor TOC loads ExteriorCustomizationMode Lua/XML; the original `OnShow`, event handler and checkbox callback read and write the state (`Blizzard_HouseEditorExteriorCustomizationMode.lua:75–102,178–184`).

## What it must do

- [ ] INFERRED: store a Boolean per environment, initially false; the setter returns no values.
- [ ] INFERRED: dispatch the documented Boolean notification synchronously after changing the state; identical values do not generate transitions.
- [ ] The original exterior-mode hide-decor checkbox reflects both values on event delivery, and clicking the original checkbox writes the new state.

## How it works

- [UI consumer-selection evidence](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `crates/sim-housing/src/c_api/c_housing/presentation.rs` — visibility query, mutation and event.
- `src/lua_api/state/support_types.rs` — visibility state.

## Tests asserting this spec

- `tests/visible_ui_defects.rs::exterior_hide_decor_checkbox_tracks_visibility_changes`

## Known gaps (current cycle)

- [ ] UNKNOWN: exact native default byte, setting availability, reset and persistence lifetime, setter-to-event timing, same-value write and argument/secret policy.

## Out of scope

3D exterior decor rendering and world geometry; no placed decor is deleted or changed.
