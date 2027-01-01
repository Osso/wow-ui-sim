# Forever party loot popup

VERIFIED declaration: Forever `PartyInfoDocumentation.lua:562–576`; `PvpInfoDocumentation.lua:1125–1131` declares the active War Mode query. VERIFIED legacy consumer calls: `UnitPopupButtons.lua:797–815`, `UnitPopupSharedButtonMixins.lua:3407–3412,3439–3483`.

## What it must do

- [x] VERIFIED (R88h166, native branches): with neither group slot populated, Forever 70707 stages `Enum.LootMethod.Group` (3) and Retail 70688 stages `Enum.LootMethod.Personal` (5); neither stages a master-looter index. INFERRED from the measured publishers: the normal Lua triples are `(3, nil, nil)` and `(5, nil, nil)`, respectively. Both pinned `LootConstantsDocumentation.lua:13–18` declarations confirm the enum values.
- [x] INFERRED: the existing shared loot state controls the method, quality threshold, and opt-out. In the simulator, the legacy token starts as `group` on Forever and `personalloot` on Retail; native legacy publication is UNKNOWN. The menu reads explicitly supplied method changes.
- [x] The original SELF menu shows distinct supplied loot methods and threshold quality labels.
- [x] The original PvP entry is disabled when supplied active War Mode is true and enabled otherwise.

## Implementation inventory

- `src/c_api/c_pvp/war_mode.rs`: active state shared with Retail.
- `crates/sim-items/src/c_api/c_party_info/loot_method.rs`: shared getter and setter.
- `crates/sim-items/src/lua_api/globals/real/loot_method.rs`: legacy threshold and opt-out access.

## Tests asserting this spec

- `tests/forever_visible_ui_13.rs`: `original_self_popup_displays_distinct_party_loot_choices`.
- `tests/loot_method.rs`: `get_loot_method_defaults_follow_client_profile` checks both getters and a supplied method.

## Out of scope

- UNKNOWN: the method assigned on group formation or raid conversion, native setter authorization, the event order, and the binding and results of legacy `_G.GetLootMethod`. The native solo literal is not evidence of the initial method of a formed group.
