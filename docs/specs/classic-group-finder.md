# Classic Vanilla-style Group Finder

## What it must do

- [ ] Mists, Era and Anniversary register `C_LFGListRoles` and the listing creation-field methods of `C_LFGList`. VERIFIED: their `LFGListRolesDocumentation.lua` and `Blizzard_LFGVanilla_Listing.lua`.
- [ ] Mists: `C_LFGList.GetPremadeGroupFinderStyle` returns game rule 93, and Disabled (0) without the rule. VERIFIED (Mists 5.5.4).
- [ ] `Blizzard_GroupFinder_VanillaStyle` loads and switches between its two tabs without a Lua error.

## Implementation inventory

- `src/c_api/c_lfg_list_roles.rs`, `src/lua_api/globals/lfg_list.rs`

## Tests asserting this spec

- `tests/classic_group_finder_panel.rs`

## Known gaps

- [ ] `ToggleLFGParentFrame` does not show the panel: the simulator supplies no style. UNKNOWN: the value that a real realm sends; Era and Anniversary source of the value.
- [ ] `GetSearchResultLeaderInfo` and `GetSearchResultPlayerInfo` are not registered; the simulator supplies no search results.
