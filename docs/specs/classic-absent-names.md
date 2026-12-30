# Names that Classic does not have

Mists, Era, Anniversary and Wrath do not publish these Retail names, so that an
add-on that tests for one takes its Classic path:

- `AddonCompartmentFrame`, `AssistedCombatManager`, `ContentTrackingUtil`, `PVPUtil`
- `QuestCache`, `QuestUtil.CanCreateQuestGroup`, `QuestUtil.QuestShowsItemByIndex`, `GetTasksTable`
- `PingSystemInitializer`, `ClearCachedActivitiesForPlayer`
- `InterfaceOptions_AddCategory` (the stock `InterfaceOptionsFrame.lua` of Wrath defines it)
- `GetMerchantFilter`, `SetMerchantFilter`
- `GetPvpTalentSlotInfo`, `GetTalentInfoBySpecialization` and the PvP talent queries of `C_SpecializationInfo`

No client sets `UI_SPECIAL_FRAMES` or `GAME_LOCALE`. Add-ons can set `GAME_LOCALE`
to override `GetLocale()`.

Evidence: no selected stock file of the Classic clients defines these names, and
the client API lists of Mists, Era and Anniversary do not have them. For Wrath
there is no such list; absence there is INFERRED.

Test: `tests/global_frames.rs::classic_has_no_invented_retail_names`.
