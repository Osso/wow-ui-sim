# Spell diminishing returns support

VERIFIED: The selected Retail and Forever `AdvancedOptions.lua` registers both PvP diminishing returns settings only when `C_SpellDiminish.IsSystemSupported()` is true. `SpellDiminishUIDocumentation.lua:43–49` declares one Boolean result in both profiles.

## What it must do

- [ ] INFERRED (R88h173 pending): Retail and Forever return the host-supplied client support decision. Before settings registration, `A_Admin.SetSpellDiminishSupported(false)` suppresses both options; `true` registers both.
- [ ] INFERRED: Keep the existing stock supported scenario when no decision was supplied. The decision does not overwrite either CVar.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/c_api/c_spell_diminish.rs` publishes the capability and its host input.

## Tests asserting this spec

- `tests/blizzard_settings_definitions_frame_loads.rs`: `original_advanced_options_follow_spell_diminish_support`.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native source of the capability and whether it changes after settings registration.

## Out of scope

Spell category data, diminishing-return calculations, and settings re-registration.
