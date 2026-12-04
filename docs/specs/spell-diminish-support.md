# Spell diminishing returns support

VERIFIED: Retail 70688 and Forever 70707 read different read-only image bytes, 1 and 0 respectively (R88h173). Both pinned `SpellDiminishUIDocumentation.lua:43–49` blocks declare one Boolean result. The selected `AdvancedOptions.lua` uses that result before it registers either PvP control.

## What it must do

- [ ] INFERRED from R88h173: `C_SpellDiminish.IsSystemSupported()` returns true on Retail and false on Forever. The original section registers both options on Retail and neither on Forever, independent of the saved PvP display preference.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/c_api/c_spell_diminish.rs` publishes the build capability.

## Tests asserting this spec

- `tests/blizzard_settings_definitions_frame_loads.rs`: `original_advanced_options_follow_spell_diminish_support`.

## Known gaps (current cycle)

- [ ] UNKNOWN: The earliest callable startup phase and the capability on later native builds.

## Out of scope

Spell category data and diminishing-return calculations.
