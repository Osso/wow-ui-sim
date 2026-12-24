# Classic Vanilla-style Group Finder

## What it must do

- [ ] Mists, Era and Anniversary register `C_LFGListRoles` and the listing creation-field methods of `C_LFGList`. VERIFIED: their `LFGListRolesDocumentation.lua` and `Blizzard_LFGVanilla_Listing.lua`.
- [ ] Mists: `C_LFGList.GetPremadeGroupFinderStyle` returns game rule 93, and Disabled (0) without the rule. VERIFIED (Mists 5.5.4).
- [ ] `Blizzard_GroupFinder_VanillaStyle` loads and switches between its two tabs without a Lua error.
- [ ] Era and Anniversary: after the addon loads, `TOGGLEGROUPFINDER` runs `ToggleLFGParentFrame()` and opens and closes `LFGParentFrame`. VERIFIED: `Blizzard_GroupFinder_VanillaStyle/Bindings.xml`.

## Implementation inventory

- `src/c_api/c_lfg_list_roles.rs`, `src/lua_api/globals/lfg_list.rs`, `src/loader/addon.rs`

## Tests asserting this spec

- `tests/classic_group_finder_panel.rs`
- `tests/test_keybindings_panels.rs`

## Known gaps

- [ ] `ToggleLFGParentFrame` does not show the panel at the default style (Disabled); `A_Admin.SetPremadeGroupFinderStyle` supplies one. UNKNOWN: the value that a real realm sends; Era and Anniversary source of the value.
- [ ] `GetSearchResultLeaderInfo` and `GetSearchResultPlayerInfo` are not registered; the simulator supplies no search results.
