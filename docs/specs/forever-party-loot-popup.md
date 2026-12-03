# Forever party loot popup

VERIFIED declaration: Forever `PartyInfoDocumentation.lua:562–576`. VERIFIED legacy consumer calls: `UnitPopupButtons.lua:797–815`, `UnitPopupSharedButtonMixins.lua:3407–3412,3439–3483`.

## What it must do

- [ ] INFERRED: the existing group loot state controls the method, quality threshold, and opt-out. The initial Forever method is Group Loot, preserving the existing scenario presentation.
- [ ] The original SELF menu shows distinct supplied loot methods and threshold quality labels.

## Implementation inventory

- `src/c_api/c_party_info/loot_method.rs`: shared getter and setter.
- `src/lua_api/globals/real/loot_method.rs`: legacy threshold and opt-out access.

## Tests asserting this spec

- `tests/forever_visible_ui_12.rs`: `original_self_popup_displays_distinct_party_loot_choices`.

## Out of scope

- UNKNOWN: native authorization and event order, including loot-master resolution.
