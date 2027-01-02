# Native name gate

An add-on asks `if SomeFunction then` to find the client version. A function that the real client does not have gives a wrong answer and hides an error. Retail, PTR and Forever publish only native names. The older clients do not have the gate; a list of namespaces goes away there.

## What it must do

- [ ] Before the first stock Lua file, `_G`, `math`, `string`, `table` and each `C_*` table have only these functions: a name of the wowless list (`api_profile_<client>.rs`), a name of the keep list (`native_keep_<client>.rs`), or an internal name that starts with `__`. This applies to the login and character screens too.
- [ ] `data/project/native-screens.csv` says where each client registers a name that wowless does not list: `G` only on the login and character screens, `W` only in the game, `B` on both, `N` nowhere. Such a name is a native function on its screens and nil on the others, also after a change of the screen in one environment; an `N` name does not exist. VERIFIED for Retail 70688 and Forever 70707 (clean room answers 724 and, for `GetPlayersOnServer`, 729); the PTR column is INFERRED, except two names (the comment in `tools/gen_native_keep.py`). Test: `a_function_of_one_screen_is_native_there_and_absent_on_the_other`.
- [ ] A kept name that no client registers (a stock Lua file defines it) is a Lua closure until that file runs.
- [ ] A `C_*` table that is not in the wowless list and has no member left is removed.
- [ ] Retail, PTR and Forever have each function that the wowless list names for `C_CatalogShop`, `C_NeighborhoodInitiative` and the `C_Hous*` namespaces. Test: `housing_and_shop_namespaces_have_each_native_function`.
- [ ] Mists, Era, Anniversary and Wrath have no `C_TooltipInfo`, in `_G` or in the secure environment. VERIFIED for Mists (answer 492), INFERRED for the others. The `GameTooltip:Set...` methods work without it.
- [ ] Mists, Era and Anniversary do not have the 40 namespaces of `LATER_NAMESPACES` (`crates/sim-system/src/c_api/absent_namespaces.rs`), for example `C_Covenants` and `C_ClickBindings`. INFERRED: they are not in the readable registrations of Mists or the name strings of Era (answer 505), not in the wowless lists, and stock files use them only behind a nil test. Test: `tests/absent_namespaces.rs`.
- [ ] Mists also has no `C_ArtifactUI`: nil, not `false`. INFERRED: it is not in the readable registrations of Mists (answer 505). Its stock readers have no nil test, but they run only for an artifact event or an artifact reward. Test: `tests/absent_namespaces.rs`.
- [ ] Mists, Era and Anniversary have `C_AreaPoiInfo.GetAreaPOITimeLeft(areaPoiID)`, which their API documentation and the stock area POI pin have: the minutes left, or no value for a permanent area POI. INFERRED: full minutes. Test: `tests/patch_8_1_5_publication_fixes.rs`.
- [ ] Mists, Era and Anniversary have `C_AreaPoiInfo.IsAreaPOITimed(areaPoiID)` with one result, as their API documentation says. See [timed area POI](area-poi-timed.md#classic-clients).
- [ ] Ten more namespaces have the same evidence, but a selected stock file uses them without a nil test, so they stay: `C_AdventureJournal`, `C_Bank`, `C_ContentTracking`, `C_DelvesUI`, `C_HeirloomInfo`, `C_MajorFactions`, `C_QuestLine`, `C_SuperTrack`, `C_VignetteInfo`, `C_WowLabsDataManager`. Three are gone there, because no player action reaches their stock readers: `C_ContributionCollector` (the world map has its data provider commented out), `C_ProfSpecs` (no stock file sets `showProfessionSpellHighlights`) and `C_SocialQueue` (the friends tooltip reads it only if a group member is the friend of a player without a group).
- [ ] A name that a stock or add-on file defines later stays. The gate runs once for each Lua environment, before the first stock file, so it removes only simulator registrations. Stock `Blizzard_Deprecated*` files define some removed names again if the CVar `loadDeprecationFallbacks` is on (default): `GetSpecialization` on Retail and PTR, `GuildInvite` and five other guild functions on all three clients, and the two old weapon option functions of `C_TransmogOutfitInfo` on PTR. Test: `a_stock_file_defines_a_removed_name_again`.
- [ ] PTR and Forever publish `C_TransmogOutfitInfo.GetOptionsForSlot` and `SetViewedOptionForSlot`, with the row field `type` and the event `VIEWED_TRANSMOG_OUTFIT_SLOT_OPTION_CHANGED`. Retail has the older weapon option names.
- [ ] No simulator code publishes another name later, also not after `Blizzard_EnvironmentCleanup`. Such code is corrected at its source; there is no second gate.
- [x] The keep list gives a reason for each name: a stock file uses or defines it, the API documentation declares it, the wowless list of the exact build has it, the census of native registrations has it, a clean room answer names it for that client (`BUILD_NAMES`), or it is a simulator tool. `tools/gen_native_keep.py` generates it. The getter name that a stock file gives to `AddTooltipDataAccessor` as a string is a use of that `C_TooltipInfo` function.
- [ ] These names do not exist although the census has a row or a stock file uses them (clean room answer 311; `NOT_REGISTERED` in `tools/gen_native_keep.py`): the eight event members of `C_CombatLog` in [event filters](combat-log-event-filters.md), `C_CombatLogInternal` (only the documentation has it), `C_ReportSystem.InitiateReportPlayer` and `SendReportPlayer` (VERIFIED), `C_ArtifactRelicForgeUI.IsAtForge` (INFERRED).
- [ ] `math.mod`, `table.unpack`, `string.K_ReplaceVars`, `string.K_AddDefaultValueText`, `string.SetColorOrange`, `string.SetColorYellow` and `string.SetColorAddonBlue` exist on no client. VERIFIED for Retail, PTR, Forever and Mists, INFERRED for Era and Anniversary (clean room answer 344, which has the complete lists of the three tables). Wrath keeps `math.mod` and `table.unpack`: there is no evidence.
- [ ] Retail has the global `SetBarSlotFromIntro(slot)` and no `C_SpellBook.SetBarSlotFromIntro`; PTR and Forever have the opposite (VERIFIED, answer 344). The wowless product `wow` is build 71423 (12.1.7), later than the pinned Retail 12.1.5; `LATER_NAMES` in `tools/gen_api_profiles.py` corrects it.
- [ ] Simulator Lua sends events with `A_Admin.FireEvent`. No removed function stays available to add-on code.

`tests/native_name_gate.rs` examines both moments. `tests/native_housing_names.rs` tests the other direction for housing and the shop, also on Mists, Era and Anniversary. It also reads `tests/data/removed-names/<client>.txt`, a list that the gate does not use: the names that it removed when it was made must stay absent before the first stock file. The open points are not compiled yet.

## Limits

- The absence of a removed name is INFERRED, not VERIFIED: the name is in neither the wowless list nor the census, and neither source is proved complete.
- Retail keeps `AbandonSkill` in the game, although build 70688 does not register it: the wowless list of build 70783 has it, and the stock dialog calls it (`GameDialogDefs.lua:1015`).
- The census (`data/project/secure-publication`, Retail 70688) proves that the client image registers a name. It does not prove that a normal game session has the name. PTR and Forever use the same census (INFERRED). The census is wrong for the eight event members of `C_CombatLog`: these builds do not register them.
- The gate does not check the peer `C_*` tables that only the secure environment has, such as `C_CombatLogSecure`.
- Mists has no gate, but it also lost one name: `C_TooltipInfo.GetEquipmentSet` (commit b93ca4280c). Source: the wowless list of its build 70268 (wowless commit 3f355e4d) has 3065 `C_*` functions and none of `C_TooltipInfo`. So its absence is INFERRED. `GameTooltip:SetEquipmentSet` shows the same summary without it.
- Undeclared members of `string`, `table` and `math` are not removed.
- Outside Retail the secure environment shares the `C_*` tables with `_G`. A name that only a secure file uses is visible in both. Example: Forever keeps `C_TooltipInfo.GetUnitPrivateAura`, which the wowless list does not have, for `Blizzard_PrivateAurasUI/Mainline/PrivateAurasTooltip.lua:1`. Add-ons can see it there. On Retail and PTR the function is only in the secure table; for it, PTR has a secure `C_TooltipInfo` of its own with all public getters.

## Known stock faults

These stock lines call a function that the client does not have, so they raise an error in the client too (INFERRED; no client was run):

- `Blizzard_CombatLog.lua:1318`: `Blizzard_CombatLog_QuickButtonRightClick("EVERYTHING")` calls `C_CombatLog.AddEventFilter`. The stock comment says that no button calls this function.
- `Blizzard_ArtifactUI.lua:115`: `ARTIFACT_UPDATE` while the frame is hidden calls `C_ArtifactRelicForgeUI.IsAtForge`.
- `HelpFrame.lua:146`: `HelpFrame_ShowReportCheatingDialog` calls `C_ReportSystem.InitiateReportPlayer`.
- `HelpFrame.xml:385` and `GameDialogDefs.lua:123,126,139,142`: the report buttons call `C_ReportSystem.SendReportPlayer`.
- `Blizzard_BoostTutorial/Blizzard_TutorialLogic.lua:200,203,1255`: the boost tutorial scenario calls the globals `GetContainerNumSlots`, `GetContainerItemInfo` and `GetContainerItemID` on all three clients.
