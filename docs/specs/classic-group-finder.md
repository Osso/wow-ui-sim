# Vanilla-style Group Finder

## What it must do

- [ ] Mists, Era and Anniversary register `C_LFGListRoles` and the listing creation-field methods of `C_LFGList`. VERIFIED: their `LFGListRolesDocumentation.lua` and `Blizzard_LFGVanilla_Listing.lua`.
- [ ] Mists: `C_LFGList.GetPremadeGroupFinderStyle` returns game rule 93, and Disabled (0) without the rule. VERIFIED (Mists 5.5.4).
- [ ] `Blizzard_GroupFinder_VanillaStyle` loads and switches between its two tabs without a Lua error.
- [ ] Era and Anniversary: after the addon loads, `TOGGLEGROUPFINDER` runs `ToggleLFGParentFrame()` and opens and closes `LFGParentFrame`. VERIFIED: `Blizzard_GroupFinder_VanillaStyle/Bindings.xml`.
- [ ] The three clients register the role check, ready check, vote to remove, single queue, completion reward, teleport, backfill, applicant, invite and listing-policy functions of the modern clients, with the same host inputs. VERIFIED: both classic captures have the names, and the stock files read the same return lists.
- [ ] `C_LFGInfo.GetLevelUpInstances(level, isRaid)` returns the finder rows whose first level is `level`, without the random queues, zones and battlegrounds. VERIFIED consumer: `LevelUpDisplay.lua:361-377`; the choice of the rows is INFERRED.
- [ ] `C_LFGInfo.GetDungeonInfo(id)` returns the name and the icon of the finder row. The link names the Dungeon Journal entry of its map; without an entry it is nil (VERIFIED consumer: `LevelUpDisplay.lua:365`; the form of the link is INFERRED). A row of `A_Admin.SetInteractionCatalog` replaces it.
- [ ] `C_ChallengeMode.IsChallengeModeResettable` and `Reset` follow `A_Admin.SetChallengeModeResettable`; `C_RaidLocks.GetRedirectedDifficultyID` follows `A_Admin.SetRaidDifficultyRedirects`.
- [ ] Forever registers the same functions, plus the scenario listing, the censored text and the cross-faction queue functions. VERIFIED: `LFGListInfoDocumentation.lua` and `LFGInfoDocumentation.lua` (70707) or the Forever capture name them. No stock Forever Lua calls or tests them: `Blizzard_GroupFinder` is excluded there. INFERRED: the queue flags mean the same as on Retail.
- [ ] On the classic clients `IsCrossFactionGroup`, `CreateScenarioListing`, `SetSearchToScenarioID` and `GetApplicantBestDungeonScore` stay nil. VERIFIED: neither classic capture has them.

## Implementation inventory

- `src/c_api/c_lfg_list_roles.rs`, `src/lua_api/globals/lfg_list.rs`, `src/loader/addon.rs`
- `build/modern_retail_api.rs` (`group_finder_api`), `src/c_api/{c_lfg_info,c_lfg_list_applicants,c_lfg_list_policy,challenge_run,c_raid_locks}.rs`, `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs`

## Tests asserting this spec

- `tests/classic_group_finder_panel.rs`
- `tests/classic_group_finder_requests.rs`
- `tests/lfg_legacy_defaults_retirement.rs`, `tests/mists_windows.rs` (level-up banner)
- `tests/forever_lfg_vanilla_style_apis.rs`
- `tests/test_keybindings_panels.rs`

## Known gaps

- [ ] `ToggleLFGParentFrame` does not show the panel at the default style (Disabled); `A_Admin.SetPremadeGroupFinderStyle` supplies one. UNKNOWN: the value that a real realm sends; Era and Anniversary source of the value.
- [ ] The simulator supplies no search results on these clients.
- [ ] `C_ChallengeMode.GetSpecificDungeonOverallScoreRarityColor` is nil: there is no classic score data.
