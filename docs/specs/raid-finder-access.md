# Modern raid-finder access

Retail and Forever `Blizzard_APIDocumentationGenerated/LFGInfoDocumentation.lua:46–53` declare `C_LFGInfo.CanPlayerUseLFR`: a boolean and a non-nil string. Retail `Blizzard_GroupFinder_Mainline.toc:10` selects `Mainline/PVEFrame.lua`; its lines 228–235 use the result to enable the raid-finder button and select its tooltip. Forever's `Blizzard_GroupFinder.toc:10` excludes Camelot.

## What it must do

- [ ] INFERRED: Return the supplied eligibility and failure text, independently of other group-finder modes.
- [ ] The original Retail raid-finder button is disabled with the supplied failure tooltip, and enabled with no tooltip when eligible.
- [ ] INFERRED: The stock scenario is eligible with empty failure text, not a native default claim.

## Implementation inventory

- `src/c_api/c_lfg_info.rs`: query of supplied scenario access.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: eligibility and failure reason.

## Tests asserting this spec

- `tests/blizzard_group_finder_loads.rs`: `retail_original_raid_finder_button_tracks_supplied_access`.

## Out of scope

- Server eligibility calculations and the original UI on Camelot, which is excluded by its TOC.
