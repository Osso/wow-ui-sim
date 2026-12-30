use crate::lua_api::WowLuaEnv;

fn run_scenario(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

const PLAYER_FEATURES_CASE: &str = r##"
        assert(C_PlayerInfo.CanPlayerUseAreaLoot() == false)
        assert(C_PlayerInfo.HasAccountInventoryLock() == false)
        assert(C_PlayerInfo.IsAccountBankEnabled() == false)
        assert(C_PlayerInfo.IsCharacterBankEnabled() == false)
        assert(C_PlayerInfo.IsPlayerInTimerunningHeroicWorldTier() == false)
        assert(C_PlayerInfo.IsSelfFoundActive() == false)
        A_Admin.SetPlayerFeatureState('{"areaLootAllowed":true,"accountInventoryLocked":false,"accountBankEnabled":true,"characterBankEnabled":false,"heroicWorldTier":true,"selfFoundActive":false}')
        assert(C_PlayerInfo.CanPlayerUseAreaLoot() == true)
        assert(C_PlayerInfo.HasAccountInventoryLock() == false)
        assert(C_PlayerInfo.IsAccountBankEnabled() == true)
        assert(C_PlayerInfo.IsCharacterBankEnabled() == false)
        assert(C_PlayerInfo.IsPlayerInTimerunningHeroicWorldTier() == true)
        assert(C_PlayerInfo.IsSelfFoundActive() == false)
        A_Admin.SetPlayerFeatureState('{"areaLootAllowed":false,"accountInventoryLocked":true,"accountBankEnabled":false,"characterBankEnabled":true,"heroicWorldTier":false,"selfFoundActive":true}')
        assert(C_PlayerInfo.CanPlayerUseAreaLoot() == false)
        assert(C_PlayerInfo.HasAccountInventoryLock() == true)
        assert(C_PlayerInfo.IsAccountBankEnabled() == false)
        assert(C_PlayerInfo.IsCharacterBankEnabled() == true)
        assert(C_PlayerInfo.IsPlayerInTimerunningHeroicWorldTier() == false)
        assert(C_PlayerInfo.IsSelfFoundActive() == true)
        assert(not pcall(A_Admin.SetPlayerFeatureState, '{"unknownInput":true}'))
        assert(C_PlayerInfo.CanPlayerUseAreaLoot() == false)
        assert(C_PlayerInfo.HasAccountInventoryLock() == true)
        assert(C_PlayerInfo.IsAccountBankEnabled() == false)
        assert(C_PlayerInfo.IsCharacterBankEnabled() == true)
        assert(C_PlayerInfo.IsPlayerInTimerunningHeroicWorldTier() == false)
        assert(C_PlayerInfo.IsSelfFoundActive() == true)
"##;

#[test]
fn player_features_reflects_replaced_observation() {
    run_scenario(PLAYER_FEATURES_CASE);
}

const GROUP_ACTIVITY_CASE: &str = r##"
        assert(C_PartyInfo.CanInvite() == false)
        assert(C_PartyInfo.IsDelveComplete() == false)
        A_Admin.SetGroupActivityState('{"invitationsAllowed":true,"delveComplete":false}')
        assert(C_PartyInfo.CanInvite() == true)
        assert(C_PartyInfo.IsDelveComplete() == false)
        A_Admin.SetGroupActivityState('{"invitationsAllowed":false,"delveComplete":true}')
        assert(C_PartyInfo.CanInvite() == false)
        assert(C_PartyInfo.IsDelveComplete() == true)
        assert(not pcall(A_Admin.SetGroupActivityState, '{"unknownInput":true}'))
        assert(C_PartyInfo.CanInvite() == false)
        assert(C_PartyInfo.IsDelveComplete() == true)
"##;

#[test]
fn group_activity_reflects_replaced_observation() {
    run_scenario(GROUP_ACTIVITY_CASE);
}

const PVP_PROGRESS_CASE: &str = r##"
        assert(C_PvP.HasArenaSkirmishWinToday() == false)
        assert(C_PvP.HasRandomTrainingGroundArenaWinToday() == false)
        assert(C_PvP.HasRandomTrainingGroundBGWinToday() == false)
        assert(C_PvP.IsActiveMatchRegistered() == false)
        assert(C_PvP.IsWarModeFeatureEnabled() == false)
        A_Admin.SetPvpProgressState('{"arenaSkirmishWonToday":true,"trainingArenaWonToday":false,"trainingBgWonToday":true,"activeMatchRegistered":false,"warModeEnabled":true}')
        assert(C_PvP.HasArenaSkirmishWinToday() == true)
        assert(C_PvP.HasRandomTrainingGroundArenaWinToday() == false)
        assert(C_PvP.HasRandomTrainingGroundBGWinToday() == true)
        assert(C_PvP.IsActiveMatchRegistered() == false)
        assert(C_PvP.IsWarModeFeatureEnabled() == true)
        A_Admin.SetPvpProgressState('{"arenaSkirmishWonToday":false,"trainingArenaWonToday":true,"trainingBgWonToday":false,"activeMatchRegistered":true,"warModeEnabled":false}')
        assert(C_PvP.HasArenaSkirmishWinToday() == false)
        assert(C_PvP.HasRandomTrainingGroundArenaWinToday() == true)
        assert(C_PvP.HasRandomTrainingGroundBGWinToday() == false)
        assert(C_PvP.IsActiveMatchRegistered() == true)
        assert(C_PvP.IsWarModeFeatureEnabled() == false)
        assert(not pcall(A_Admin.SetPvpProgressState, '{"unknownInput":true}'))
        assert(C_PvP.HasArenaSkirmishWinToday() == false)
        assert(C_PvP.HasRandomTrainingGroundArenaWinToday() == true)
        assert(C_PvP.HasRandomTrainingGroundBGWinToday() == false)
        assert(C_PvP.IsActiveMatchRegistered() == true)
        assert(C_PvP.IsWarModeFeatureEnabled() == false)
"##;

#[test]
fn pvp_progress_reflects_replaced_observation() {
    run_scenario(PVP_PROGRESS_CASE);
}

#[cfg(not(classic_client_api))]
const WEEKLY_REWARD_STATUS_CASE: &str = r##"
        assert(C_WeeklyRewards.HasGeneratedRewards() == false)
        assert(C_WeeklyRewards.IsWeeklyChestRetired() == false)
        A_Admin.SetWeeklyRewardStatus('{"rewardsGenerated":true,"weeklyChestRetired":false}')
        assert(C_WeeklyRewards.HasGeneratedRewards() == true)
        assert(C_WeeklyRewards.IsWeeklyChestRetired() == false)
        A_Admin.SetWeeklyRewardStatus('{"rewardsGenerated":false,"weeklyChestRetired":true}')
        assert(C_WeeklyRewards.HasGeneratedRewards() == false)
        assert(C_WeeklyRewards.IsWeeklyChestRetired() == true)
        assert(not pcall(A_Admin.SetWeeklyRewardStatus, '{"unknownInput":true}'))
        assert(C_WeeklyRewards.HasGeneratedRewards() == false)
        assert(C_WeeklyRewards.IsWeeklyChestRetired() == true)
"##;

#[cfg(not(classic_client_api))]
#[test]
fn weekly_reward_status_reflects_replaced_observation() {
    run_scenario(WEEKLY_REWARD_STATUS_CASE);
}

#[cfg(not(classic_client_api))]
const CONTENT_AVAILABILITY_CASE: &str = r##"
        assert(C_ClubFinder.ShouldShowClubFinder() == false)
        assert(C_CovenantSanctumUI.CanAccessReservoir() == false)
        assert(C_CovenantSanctumUI.GetSanctumType() == nil)
        assert(C_InvasionInfo.AreInvasionsAvailable() == false)
        assert(C_ImmersiveInteraction.HasImmersiveInteraction() == false)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == false)
        assert(#C_CampaignInfo.GetAvailableCampaigns() == 0)
        assert(C_CraftingOrders.GetDefaultOrdersSkillLine() == nil)
        assert(#C_DelvesUI.GetDelvesAffixSpellsForSeason() == 0)
        A_Admin.SetWorldContentAvailability('{"clubFinderShown":true,"reservoirAccessible":false,"sanctumType":3,"invasionsInPlayerArea":false,"immersiveInteractionActive":true,"raidLockExtensionEnabled":false,"availableCampaignIds":[838,1296],"defaultOrderSkillLineId":8,"delveSeasonAffixSpellIds":[840,1298]}')
        assert(C_ClubFinder.ShouldShowClubFinder() == true)
        assert(C_CovenantSanctumUI.CanAccessReservoir() == false)
        assert(C_CovenantSanctumUI.GetSanctumType() == 3)
        assert(C_InvasionInfo.AreInvasionsAvailable() == false)
        assert(C_ImmersiveInteraction.HasImmersiveInteraction() == true)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == false)
        assert(#C_CampaignInfo.GetAvailableCampaigns() == 2 and C_CampaignInfo.GetAvailableCampaigns()[1] == 838 and C_CampaignInfo.GetAvailableCampaigns()[2] == 1296)
        assert(C_CraftingOrders.GetDefaultOrdersSkillLine() == 8)
        assert(#C_DelvesUI.GetDelvesAffixSpellsForSeason() == 2 and C_DelvesUI.GetDelvesAffixSpellsForSeason()[1] == 840 and C_DelvesUI.GetDelvesAffixSpellsForSeason()[2] == 1298)
        A_Admin.SetWorldContentAvailability('{"clubFinderShown":false,"reservoirAccessible":true,"sanctumType":null,"invasionsInPlayerArea":true,"immersiveInteractionActive":false,"raidLockExtensionEnabled":true,"availableCampaignIds":[1297],"defaultOrderSkillLineId":null,"delveSeasonAffixSpellIds":[1299]}')
        assert(C_ClubFinder.ShouldShowClubFinder() == false)
        assert(C_CovenantSanctumUI.CanAccessReservoir() == true)
        assert(C_CovenantSanctumUI.GetSanctumType() == nil)
        assert(C_InvasionInfo.AreInvasionsAvailable() == true)
        assert(C_ImmersiveInteraction.HasImmersiveInteraction() == false)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == true)
        assert(#C_CampaignInfo.GetAvailableCampaigns() == 1 and C_CampaignInfo.GetAvailableCampaigns()[1] == 1297)
        assert(C_CraftingOrders.GetDefaultOrdersSkillLine() == nil)
        assert(#C_DelvesUI.GetDelvesAffixSpellsForSeason() == 1 and C_DelvesUI.GetDelvesAffixSpellsForSeason()[1] == 1299)
        assert(not pcall(A_Admin.SetWorldContentAvailability, '{"unknownInput":true}'))
        assert(C_ClubFinder.ShouldShowClubFinder() == false)
        assert(C_CovenantSanctumUI.CanAccessReservoir() == true)
        assert(C_CovenantSanctumUI.GetSanctumType() == nil)
        assert(C_InvasionInfo.AreInvasionsAvailable() == true)
        assert(C_ImmersiveInteraction.HasImmersiveInteraction() == false)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == true)
        assert(#C_CampaignInfo.GetAvailableCampaigns() == 1 and C_CampaignInfo.GetAvailableCampaigns()[1] == 1297)
        assert(C_CraftingOrders.GetDefaultOrdersSkillLine() == nil)
        assert(#C_DelvesUI.GetDelvesAffixSpellsForSeason() == 1 and C_DelvesUI.GetDelvesAffixSpellsForSeason()[1] == 1299)
"##;

#[cfg(not(classic_client_api))]
#[test]
fn content_availability_reflects_replaced_observation() {
    run_scenario(CONTENT_AVAILABILITY_CASE);
}

#[cfg(feature = "client-retail")]
#[test]
fn minimap_native_location_map_70688() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Minimap.GetUiMapID() == nil)
        for _, id in ipairs({84, 85}) do
            A_Admin.SetMinimapPresentationState(string.format('{"uiMapId":%d}', id))
            assert(C_Minimap.GetUiMapID() == id)
        end
        A_Admin.SetMinimapPresentationState('{"uiMapId":0}')
        assert(C_Minimap.GetUiMapID() == nil)
        A_Admin.SetMinimapPresentationState('{}')
        assert(C_Minimap.GetUiMapID() == nil)
    "#,
    )
    .unwrap();
}

const MINIMAP_PRESENTATION_CASE: &str = r##"
        assert(C_Minimap.IsRotateMinimapIgnored() == false)
        assert(C_Minimap.IsTrackingBattlePets() == false)
        assert(C_Minimap.GetNumQuestPOIWorldEffects() == 0)
        A_Admin.SetMinimapPresentationState('{"rotationIgnored":true,"trackingBattlePets":false,"questPoiWorldEffectCount":9}')
        assert(C_Minimap.IsRotateMinimapIgnored() == true)
        assert(C_Minimap.IsTrackingBattlePets() == false)
        assert(C_Minimap.GetNumQuestPOIWorldEffects() == 9)
        A_Admin.SetMinimapPresentationState('{"rotationIgnored":false,"trackingBattlePets":true,"questPoiWorldEffectCount":31}')
        assert(C_Minimap.IsRotateMinimapIgnored() == false)
        assert(C_Minimap.IsTrackingBattlePets() == true)
        assert(C_Minimap.GetNumQuestPOIWorldEffects() == 31)
        assert(not pcall(A_Admin.SetMinimapPresentationState, '{"unknownInput":true}'))
        assert(C_Minimap.IsRotateMinimapIgnored() == false)
        assert(C_Minimap.IsTrackingBattlePets() == true)
        assert(C_Minimap.GetNumQuestPOIWorldEffects() == 31)
"##;

#[test]
fn minimap_presentation_reflects_replaced_observation() {
    run_scenario(MINIMAP_PRESENTATION_CASE);
}

const HOUSING_OBSERVATION_CASE: &str = r##"
        assert(C_HousingBasicMode.IsHouseExteriorHovered() == false)
        assert(C_HousingBasicMode.IsHoveringDecor() == false)
        assert(C_HousingCleanupMode.IsHoveringDecor() == false)
        assert(C_HousingCustomizeMode.IsHoveringDecor() == false)
        assert(C_HousingExpertMode.IsHouseExteriorHovered() == false)
        assert(C_HousingExpertMode.IsHoveringDecor() == false)
        assert(select("#", C_HousingLayout.GetSelectedRoom()) == 0)
        assert(C_HousingLayout.GetSelectedStairwellRoomCount() == 0)
        assert(C_HousingCustomizeMode.GetNumDyesToSpendOnSelectedDecor() == 0)
        assert(C_HousingNeighborhood.IsPlayerInOtherPlayersPlot() == false)
        A_Admin.SetHousingEditorObservation('{"basicExteriorHovered":true,"basicHoveredDecorGuid":null,"cleanupHoveredDecorGuid":"HousingDecor-0-0-0-0-000000000067","customizeHoveredDecorGuid":null,"expertExteriorHovered":true,"expertHoveredDecorGuid":null,"selectedRoomGuid":"Housing-0-0-0-0-000000004001","selectedStairwellRoomCount":14,"previewDyeItemCount":15,"inOtherPlayersPlot":true}')
        assert(C_HousingBasicMode.IsHouseExteriorHovered() == true)
        assert(C_HousingBasicMode.IsHoveringDecor() == false)
        assert(C_HousingCleanupMode.IsHoveringDecor() == true)
        assert(C_HousingCustomizeMode.IsHoveringDecor() == false)
        assert(C_HousingExpertMode.IsHouseExteriorHovered() == true)
        assert(C_HousingExpertMode.IsHoveringDecor() == false)
        assert(C_HousingLayout.GetSelectedRoom() == "Housing-0-0-0-0-000000004001")
        assert(C_HousingLayout.GetSelectedStairwellRoomCount() == 14)
        assert(C_HousingCustomizeMode.GetNumDyesToSpendOnSelectedDecor() == 15)
        assert(C_HousingNeighborhood.IsPlayerInOtherPlayersPlot() == true)
        A_Admin.SetHousingEditorObservation('{"basicExteriorHovered":false,"basicHoveredDecorGuid":"HousingDecor-0-0-0-0-0000000000CA","cleanupHoveredDecorGuid":null,"customizeHoveredDecorGuid":"HousingDecor-0-0-0-0-0000000000CC","expertExteriorHovered":false,"expertHoveredDecorGuid":"HousingDecor-0-0-0-0-0000000000CE","selectedRoomGuid":null,"selectedStairwellRoomCount":36,"previewDyeItemCount":37,"inOtherPlayersPlot":false}')
        assert(C_HousingBasicMode.IsHouseExteriorHovered() == false)
        assert(C_HousingBasicMode.IsHoveringDecor() == true)
        assert(C_HousingCleanupMode.IsHoveringDecor() == false)
        assert(C_HousingCustomizeMode.IsHoveringDecor() == true)
        assert(C_HousingExpertMode.IsHouseExteriorHovered() == false)
        assert(C_HousingExpertMode.IsHoveringDecor() == true)
        assert(select("#", C_HousingLayout.GetSelectedRoom()) == 0)
        assert(C_HousingLayout.GetSelectedStairwellRoomCount() == 36)
        assert(C_HousingCustomizeMode.GetNumDyesToSpendOnSelectedDecor() == 37)
        assert(C_HousingNeighborhood.IsPlayerInOtherPlayersPlot() == false)
        assert(not pcall(A_Admin.SetHousingEditorObservation, '{"unknownInput":true}'))
        assert(C_HousingBasicMode.IsHouseExteriorHovered() == false)
        assert(C_HousingBasicMode.IsHoveringDecor() == true)
        assert(C_HousingCleanupMode.IsHoveringDecor() == false)
        assert(C_HousingCustomizeMode.IsHoveringDecor() == true)
        assert(C_HousingExpertMode.IsHouseExteriorHovered() == false)
        assert(C_HousingExpertMode.IsHoveringDecor() == true)
        assert(select("#", C_HousingLayout.GetSelectedRoom()) == 0)
        assert(C_HousingLayout.GetSelectedStairwellRoomCount() == 36)
        assert(C_HousingCustomizeMode.GetNumDyesToSpendOnSelectedDecor() == 37)
        assert(C_HousingNeighborhood.IsPlayerInOtherPlayersPlot() == false)
"##;

#[test]
fn housing_observation_reflects_replaced_observation() {
    run_scenario(HOUSING_OBSERVATION_CASE);
}

#[test]
fn bank_and_mentor_observation_replacement() {
    run_scenario(
        r#"
        assert(#C_Bank.FetchViewableBankTypes() == 0 and C_ChatInfo.GetMentorChannelID() == 0)
        A_Admin.SetPlayerFeatureState('{"viewableBankTypes":[0,2],"mentorChannelId":19}')
        local banks = C_Bank.FetchViewableBankTypes()
        assert(#banks == 2 and banks[1] == 0 and banks[2] == 2 and C_ChatInfo.GetMentorChannelID() == 19)
        A_Admin.SetPlayerFeatureState('{"viewableBankTypes":[1],"mentorChannelId":42}')
        banks = C_Bank.FetchViewableBankTypes()
        assert(#banks == 1 and banks[1] == 1 and C_ChatInfo.GetMentorChannelID() == 42)
        assert(not pcall(A_Admin.SetPlayerFeatureState,'{"viewableBankTypes":[9]}'))
        assert(C_Bank.FetchViewableBankTypes()[1] == 1)
    "#,
    );
}

#[test]
fn availability_catalog_and_pvp_policy_replacement() {
    run_scenario(
        r#"
        A_Admin.SetWorldContentAvailability('{"clubFinderFocusFlags":[1,2,2,4],"delveSeasonFactionId":2712,"pvpAllowed":false,"pvpFailureReason":"Scenario restriction"}')
        assert(C_ClubFinder.GetPlayerSettingsFocusFlagsSelectedCount() == 3)
        assert(C_DelvesUI.GetDelvesFactionForSeason() == 2712)
        local allowed, reason = C_LFGInfo.CanPlayerUsePVP()
        assert(allowed == false and reason == "Scenario restriction")
        A_Admin.SetWorldContentAvailability('{"clubFinderFocusFlags":[2],"delveSeasonFactionId":2562,"pvpAllowed":true,"pvpFailureReason":""}')
        assert(C_ClubFinder.GetPlayerSettingsFocusFlagsSelectedCount() == 1)
        assert(C_DelvesUI.GetDelvesFactionForSeason() == 2562)
        allowed, reason = C_LFGInfo.CanPlayerUsePVP()
        assert(allowed == true and reason == "")
        A_Admin.SetWorldContentAvailability('{}')
        assert(C_ClubFinder.GetPlayerSettingsFocusFlagsSelectedCount() == 0 and C_DelvesUI.GetDelvesFactionForSeason() == 0)
    "#,
    );
}

#[test]
fn pvp_reward_observation_replacement() {
    run_scenario(
        r#"
        A_Admin.SetPvpProgressState('{"weeklyRewardAchieved":true,"lastWeekRewardAchieved":false,"lastWeekRewardClaimed":true,"tierMaxFromWins":3,"soloRbgBrawlMinItemLevel":660}')
        local earned, last, claimed, tier = C_PvP.GetWeeklyChestInfo()
        assert(earned == true and last == false and claimed == true and tier == 3)
        assert(C_PvP.GetBrawlSoloRBGMinItemLevel() == 660)
        A_Admin.SetPvpProgressState('{"weeklyRewardAchieved":false,"lastWeekRewardAchieved":true,"lastWeekRewardClaimed":false,"tierMaxFromWins":7,"soloRbgBrawlMinItemLevel":710}')
        earned, last, claimed, tier = C_PvP.GetWeeklyChestInfo()
        assert(earned == false and last == true and claimed == false and tier == 7)
        assert(C_PvP.GetBrawlSoloRBGMinItemLevel() == 710)
    "#,
    );
}

#[test]
fn collection_observation_is_independent_for_relics_and_favorites() {
    run_scenario(
        r#"
        assert(not C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted() and not C_TransmogCollection.HasFavorites())
        A_Admin.SetCollectionObservation('{"equippedArtifactRelicItemIds":[12345],"favoriteAppearanceIds":[]}')
        assert(C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted() and not C_TransmogCollection.HasFavorites())
        A_Admin.SetCollectionObservation('{"equippedArtifactRelicItemIds":[],"favoriteAppearanceIds":[321,654]}')
        assert(not C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted() and C_TransmogCollection.HasFavorites())
    "#,
    );
}

#[test]
fn gamepad_config_ids_preserve_optional_components_and_order() {
    run_scenario(
        r#"
        assert(#C_GamePad.GetAllConfigIDs() == 0)
        A_Admin.SetGamePadConfigurationIDs('[{"vendorID":1356,"productID":1476},{"vendorID":1118}]')
        local ids = C_GamePad.GetAllConfigIDs()
        assert(#ids == 2 and ids[1].vendorID == 1356 and ids[1].productID == 1476)
        assert(ids[2].vendorID == 1118 and ids[2].productID == nil)
        ids[1].vendorID = 0
        assert(C_GamePad.GetAllConfigIDs()[1].vendorID == 1356)
        A_Admin.SetGamePadConfigurationIDs('[{"productID":654}]')
        ids = C_GamePad.GetAllConfigIDs()
        assert(#ids == 1 and ids[1].vendorID == nil and ids[1].productID == 654)
    "#,
    );
}

const COMMENTATOR_READINGS_1_REFLECT_SUPPLIED_VALUES: &str = r##"
        assert(C_Commentator.GetDistanceBeforeForcedHorizontalConvergence() == 8)
        assert(C_Commentator.GetDurationToForceHorizontalConvergence() == 2000)
        assert(C_Commentator.GetExcludeDistance() == 0)
        assert(C_Commentator.GetHardlockWeight() == 0)
        assert(C_Commentator.GetHorizontalAngleThresholdToSmooth() == math.sqrt(0.5))
        assert(C_Commentator.GetLookAtLerpAmount() == 0.04)
        assert(C_Commentator.GetMaxNumPlayersPerTeam() == 0)
        assert(C_Commentator.GetMaxNumTeams() == 0)
        A_Admin.SetCommentatorReadings('{"forcedHorizontalConvergenceDistance":101,"forcedHorizontalConvergenceMs":102,"excludeDistance":103,"hardlockWeight":104,"horizontalSmoothingAngle":105,"lookAtLerpAmount":106,"maxPlayersPerTeam":107,"maxTeams":108}')
        assert(C_Commentator.GetDistanceBeforeForcedHorizontalConvergence() == 101)
        assert(C_Commentator.GetDurationToForceHorizontalConvergence() == 102)
        assert(C_Commentator.GetExcludeDistance() == 103)
        assert(C_Commentator.GetHardlockWeight() == 104)
        assert(C_Commentator.GetHorizontalAngleThresholdToSmooth() == 105)
        assert(C_Commentator.GetLookAtLerpAmount() == 106)
        assert(C_Commentator.GetMaxNumPlayersPerTeam() == 107)
        assert(C_Commentator.GetMaxNumTeams() == 108)
        A_Admin.SetCommentatorReadings('{"forcedHorizontalConvergenceDistance":201,"forcedHorizontalConvergenceMs":202,"excludeDistance":203,"hardlockWeight":204,"horizontalSmoothingAngle":205,"lookAtLerpAmount":206,"maxPlayersPerTeam":207,"maxTeams":208}')
        assert(C_Commentator.GetDistanceBeforeForcedHorizontalConvergence() == 201)
        assert(C_Commentator.GetDurationToForceHorizontalConvergence() == 202)
        assert(C_Commentator.GetExcludeDistance() == 203)
        assert(C_Commentator.GetHardlockWeight() == 204)
        assert(C_Commentator.GetHorizontalAngleThresholdToSmooth() == 205)
        assert(C_Commentator.GetLookAtLerpAmount() == 206)
        assert(C_Commentator.GetMaxNumPlayersPerTeam() == 207)
        assert(C_Commentator.GetMaxNumTeams() == 208)
"##;

#[test]
fn commentator_readings_1_reflect_supplied_values() {
    run_scenario(COMMENTATOR_READINGS_1_REFLECT_SUPPLIED_VALUES);
}

const COMMENTATOR_READINGS_2_REFLECT_SUPPLIED_VALUES: &str = r##"
        assert(C_Commentator.GetMsToHoldForHorizontalMovement() == 500)
        assert(C_Commentator.GetMsToHoldForVerticalMovement() == 500)
        assert(C_Commentator.GetMsToSmoothHorizontalChange() == 4000)
        assert(C_Commentator.GetMsToSmoothVerticalChange() == 2000)
        assert(C_Commentator.GetNumMaps() == 0)
        assert(C_Commentator.GetPositionLerpAmount() == 0.04)
        assert(C_Commentator.GetSoftlockWeight() == 0)
        assert(C_Commentator.GetSpeedFactor() == 1)
        A_Admin.SetCommentatorReadings('{"horizontalHoldMs":101,"verticalHoldMs":102,"horizontalSmoothingMs":103,"verticalSmoothingMs":104,"mapCount":105,"positionLerpAmount":106,"softlockWeight":107,"speedFactor":108}')
        assert(C_Commentator.GetMsToHoldForHorizontalMovement() == 101)
        assert(C_Commentator.GetMsToHoldForVerticalMovement() == 102)
        assert(C_Commentator.GetMsToSmoothHorizontalChange() == 103)
        assert(C_Commentator.GetMsToSmoothVerticalChange() == 104)
        assert(C_Commentator.GetNumMaps() == 105)
        assert(C_Commentator.GetPositionLerpAmount() == 106)
        assert(C_Commentator.GetSoftlockWeight() == 107)
        assert(C_Commentator.GetSpeedFactor() == 108)
        A_Admin.SetCommentatorReadings('{"horizontalHoldMs":201,"verticalHoldMs":202,"horizontalSmoothingMs":203,"verticalSmoothingMs":204,"mapCount":205,"positionLerpAmount":206,"softlockWeight":207,"speedFactor":208}')
        assert(C_Commentator.GetMsToHoldForHorizontalMovement() == 201)
        assert(C_Commentator.GetMsToHoldForVerticalMovement() == 202)
        assert(C_Commentator.GetMsToSmoothHorizontalChange() == 203)
        assert(C_Commentator.GetMsToSmoothVerticalChange() == 204)
        assert(C_Commentator.GetNumMaps() == 205)
        assert(C_Commentator.GetPositionLerpAmount() == 206)
        assert(C_Commentator.GetSoftlockWeight() == 207)
        assert(C_Commentator.GetSpeedFactor() == 208)
"##;

#[test]
fn commentator_readings_2_reflect_supplied_values() {
    run_scenario(COMMENTATOR_READINGS_2_REFLECT_SUPPLIED_VALUES);
}

#[cfg(not(classic_client_api))]
const QUEST_OBSERVATION_REFLECTS_REPLACED_OBSERVATION: &str = r##"
        assert(C_QuestLog.IsQuestFromContentPush(11) == false)
        assert(C_QuestLog.IsQuestInvasion(11) == false)
        assert(C_QuestLog.IsQuestReplayedRecently(11) == false)
        assert(C_QuestLog.UnitIsRelatedToActiveQuest("player") == false)
        assert(C_CampaignInfo.SortAsNormalQuest(11) == false)
        assert(C_DelvesUI.IsEligibleForActiveDelveRewards("player") == false)
        assert(C_ContributionCollector.HasPendingContribution(11) == false)
        assert(C_ContributionCollector.IsAwaitingRewardQuestData(11) == false)
        A_Admin.SetQuestContentObservation('{"contentPushQuestIds":[11],"invasionQuestIds":[11],"recentlyReplayedQuestIds":[11],"activeQuestUnits":["player"],"normalSortCampaignIds":[11],"delveRewardEligibleUnits":["player"],"pendingContributionIds":[11],"contributionsAwaitingRewardData":[11]}')
        assert(C_QuestLog.IsQuestFromContentPush(11) == true)
        assert(C_QuestLog.IsQuestFromContentPush(22) == false)
        assert(C_QuestLog.IsQuestInvasion(11) == true)
        assert(C_QuestLog.IsQuestInvasion(22) == false)
        assert(C_QuestLog.IsQuestReplayedRecently(11) == true)
        assert(C_QuestLog.IsQuestReplayedRecently(22) == false)
        assert(C_QuestLog.UnitIsRelatedToActiveQuest("player") == true)
        assert(C_QuestLog.UnitIsRelatedToActiveQuest("target") == false)
        assert(C_CampaignInfo.SortAsNormalQuest(11) == true)
        assert(C_CampaignInfo.SortAsNormalQuest(22) == false)
        assert(C_DelvesUI.IsEligibleForActiveDelveRewards("player") == true)
        assert(C_DelvesUI.IsEligibleForActiveDelveRewards("target") == false)
        assert(C_ContributionCollector.HasPendingContribution(11) == true)
        assert(C_ContributionCollector.HasPendingContribution(22) == false)
        assert(C_ContributionCollector.IsAwaitingRewardQuestData(11) == true)
        assert(C_ContributionCollector.IsAwaitingRewardQuestData(22) == false)
        A_Admin.SetQuestContentObservation('{"contentPushQuestIds":[22],"invasionQuestIds":[22],"recentlyReplayedQuestIds":[22],"activeQuestUnits":["target"],"normalSortCampaignIds":[22],"delveRewardEligibleUnits":["target"],"pendingContributionIds":[22],"contributionsAwaitingRewardData":[22]}')
        assert(C_QuestLog.IsQuestFromContentPush(11) == false)
        assert(C_QuestLog.IsQuestFromContentPush(22) == true)
        assert(C_QuestLog.IsQuestInvasion(11) == false)
        assert(C_QuestLog.IsQuestInvasion(22) == true)
        assert(C_QuestLog.IsQuestReplayedRecently(11) == false)
        assert(C_QuestLog.IsQuestReplayedRecently(22) == true)
        assert(C_QuestLog.UnitIsRelatedToActiveQuest("player") == false)
        assert(C_QuestLog.UnitIsRelatedToActiveQuest("target") == true)
        assert(C_CampaignInfo.SortAsNormalQuest(11) == false)
        assert(C_CampaignInfo.SortAsNormalQuest(22) == true)
        assert(C_DelvesUI.IsEligibleForActiveDelveRewards("player") == false)
        assert(C_DelvesUI.IsEligibleForActiveDelveRewards("target") == true)
        assert(C_ContributionCollector.HasPendingContribution(11) == false)
        assert(C_ContributionCollector.HasPendingContribution(22) == true)
        assert(C_ContributionCollector.IsAwaitingRewardQuestData(11) == false)
        assert(C_ContributionCollector.IsAwaitingRewardQuestData(22) == true)
"##;

#[cfg(not(classic_client_api))]
#[test]
fn quest_observation_reflects_replaced_observation() {
    run_scenario(QUEST_OBSERVATION_REFLECTS_REPLACED_OBSERVATION);
}

const ACTIVITY_READINGS_REFLECTS_REPLACED_OBSERVATION: &str = r##"
        assert(C_Container.GetMaxArenaCurrency() == 0)
        assert(C_BarberShop.GetCurrentCost() == 0)
        assert(C_ChallengeMode.GetStartTime() == 0)
        assert(C_PvP.GetActiveMatchBracket() == 0)
        assert(C_PvP.GetActiveMatchDuration() == 0)
        assert(C_Reputation.GetGuildRepExpirationTime() == nil)
        assert(C_Minimap.GetDrawGroundTextures() == %DRAW_DEFAULT%)
        assert(C_StableInfo.IsAtStableMaster() == false)
        A_Admin.SetActivityReadings('{"arenaCurrencyLimit":101,"barberPreviewCost":102,"challengeStartTime":103,"pvpMatchBracket":104,"pvpMatchDuration":105,"guildReputationExpiration":106,"drawMinimapGroundTextures":true,"atStableMaster":true}')
        assert(C_Container.GetMaxArenaCurrency() == 101)
        assert(C_BarberShop.GetCurrentCost() == 102)
        assert(C_ChallengeMode.GetStartTime() == 103)
        assert(C_PvP.GetActiveMatchBracket() == 104)
        assert(C_PvP.GetActiveMatchDuration() == 105)
        assert(C_Reputation.GetGuildRepExpirationTime() == 106)
        assert(C_Minimap.GetDrawGroundTextures() == true)
        assert(C_StableInfo.IsAtStableMaster() == true)
        A_Admin.SetActivityReadings('{"arenaCurrencyLimit":201,"barberPreviewCost":202,"challengeStartTime":203,"pvpMatchBracket":204,"pvpMatchDuration":205,"guildReputationExpiration":206,"drawMinimapGroundTextures":false,"atStableMaster":false}')
        assert(C_Container.GetMaxArenaCurrency() == 201)
        assert(C_BarberShop.GetCurrentCost() == 202)
        assert(C_ChallengeMode.GetStartTime() == 203)
        assert(C_PvP.GetActiveMatchBracket() == 204)
        assert(C_PvP.GetActiveMatchDuration() == 205)
        assert(C_Reputation.GetGuildRepExpirationTime() == 206)
        assert(C_Minimap.GetDrawGroundTextures() == false)
        assert(C_StableInfo.IsAtStableMaster() == false)
"##;

#[test]
fn activity_readings_reflects_replaced_observation() {
    let modern = super::minimap_presentation::supports_minimap_display_controls();
    run_scenario(
        &ACTIVITY_READINGS_REFLECTS_REPLACED_OBSERVATION
            .replace("%DRAW_DEFAULT%", if modern { "true" } else { "false" }),
    );
}

#[cfg(not(classic_client_api))]
const ADVANCEMENT_READINGS_REFLECTS_REPLACED_OBSERVATION: &str = r##"
        assert(C_AzeriteEssence.CanDeactivateEssence(11) == false)
        assert(C_AzeriteEssence.GetNumUsableEssences() == 0)
        assert(C_TradeSkillUI.GetProfessionChildSkillLineID() == 0)
        assert(C_TradeSkillUI.IsRecipeInBaseSkillLine(11) == false)
        assert(C_Traits.GetConfigVariationID(11) == 0)
        assert(C_Soulbinds.HasAnyInstalledConduitInSoulbind(11) == false)
        assert(C_Garrison.GetTalentPointsSpentInTalentTree(11) == 0)
        assert(C_MythicPlus.GetEndOfRunGearSequenceLevel(11) == nil)
        assert(C_TransmogCollection.CanAppearanceHaveIllusion(11) == false)
        A_Admin.SetAdvancementReadings('{"deactivatableEssenceMilestones":[11],"usableEssenceCount":102,"professionChildSkillLineId":103,"baseSkillLineRecipeIds":[11],"traitVariationsBySystem":{"11":105},"soulbindsWithInstalledConduits":[11],"garrisonTalentPointsByTree":{"11":107},"gearSequenceLevelsByKeystoneLevel":{"11":108},"illusionEligibleAppearanceIds":[11]}')
        assert(C_AzeriteEssence.CanDeactivateEssence(11) == true)
        assert(C_AzeriteEssence.CanDeactivateEssence(22) == false)
        assert(C_AzeriteEssence.GetNumUsableEssences() == 102)
        assert(C_TradeSkillUI.GetProfessionChildSkillLineID() == 103)
        assert(C_TradeSkillUI.IsRecipeInBaseSkillLine(11) == true)
        assert(C_TradeSkillUI.IsRecipeInBaseSkillLine(22) == false)
        assert(C_Traits.GetConfigVariationID(11) == 105)
        assert(C_Traits.GetConfigVariationID(22) == 0)
        assert(C_Soulbinds.HasAnyInstalledConduitInSoulbind(11) == true)
        assert(C_Soulbinds.HasAnyInstalledConduitInSoulbind(22) == false)
        assert(C_Garrison.GetTalentPointsSpentInTalentTree(11) == 107)
        assert(C_Garrison.GetTalentPointsSpentInTalentTree(22) == 0)
        assert(C_MythicPlus.GetEndOfRunGearSequenceLevel(11) == 108)
        assert(C_MythicPlus.GetEndOfRunGearSequenceLevel(22) == nil)
        assert(C_TransmogCollection.CanAppearanceHaveIllusion(11) == true)
        assert(C_TransmogCollection.CanAppearanceHaveIllusion(22) == false)
        A_Admin.SetAdvancementReadings('{"deactivatableEssenceMilestones":[22],"usableEssenceCount":202,"professionChildSkillLineId":203,"baseSkillLineRecipeIds":[22],"traitVariationsBySystem":{"22":205},"soulbindsWithInstalledConduits":[22],"garrisonTalentPointsByTree":{"22":207},"gearSequenceLevelsByKeystoneLevel":{"22":208},"illusionEligibleAppearanceIds":[22]}')
        assert(C_AzeriteEssence.CanDeactivateEssence(11) == false)
        assert(C_AzeriteEssence.CanDeactivateEssence(22) == true)
        assert(C_AzeriteEssence.GetNumUsableEssences() == 202)
        assert(C_TradeSkillUI.GetProfessionChildSkillLineID() == 203)
        assert(C_TradeSkillUI.IsRecipeInBaseSkillLine(11) == false)
        assert(C_TradeSkillUI.IsRecipeInBaseSkillLine(22) == true)
        assert(C_Traits.GetConfigVariationID(22) == 205)
        assert(C_Traits.GetConfigVariationID(11) == 0)
        assert(C_Soulbinds.HasAnyInstalledConduitInSoulbind(11) == false)
        assert(C_Soulbinds.HasAnyInstalledConduitInSoulbind(22) == true)
        assert(C_Garrison.GetTalentPointsSpentInTalentTree(22) == 207)
        assert(C_Garrison.GetTalentPointsSpentInTalentTree(11) == 0)
        assert(C_MythicPlus.GetEndOfRunGearSequenceLevel(22) == 208)
        assert(C_MythicPlus.GetEndOfRunGearSequenceLevel(11) == nil)
        assert(C_TransmogCollection.CanAppearanceHaveIllusion(11) == false)
        assert(C_TransmogCollection.CanAppearanceHaveIllusion(22) == true)
"##;

#[cfg(not(classic_client_api))]
#[test]
fn advancement_readings_reflects_replaced_observation() {
    run_scenario(ADVANCEMENT_READINGS_REFLECTS_REPLACED_OBSERVATION);
}

const CATALOG_READINGS_REFLECTS_REPLACED_OBSERVATION: &str = r##"
        assert(C_ArtifactUI.GetEquippedRelicLockedReason(11) == nil)
        assert(C_ClubFinder.GetPostingIDFromClubFinderGUID("player") == nil)
        assert(C_GamePad.GetCombinedDeviceID() == 0)
        assert(C_PaperDollInfo.GetInspectItemLevel("player") == 0)
        A_Admin.SetCatalogReadings('{"artifactRelicLockReasons":{"11":"Locked by fixture 1"},"clubFinderPostingIds":{"player":102},"combinedGamepadDeviceId":103,"inspectItemLevels":{"player":104}}')
        assert(C_ArtifactUI.GetEquippedRelicLockedReason(11) == "Locked by fixture 1")
        assert(C_ArtifactUI.GetEquippedRelicLockedReason(22) == nil)
        assert(C_ClubFinder.GetPostingIDFromClubFinderGUID("player") == 102)
        assert(C_ClubFinder.GetPostingIDFromClubFinderGUID("target") == nil)
        assert(C_GamePad.GetCombinedDeviceID() == 103)
        assert(C_PaperDollInfo.GetInspectItemLevel("player") == 104)
        assert(C_PaperDollInfo.GetInspectItemLevel("target") == 0)
        A_Admin.SetCatalogReadings('{"artifactRelicLockReasons":{"22":"Locked by fixture 2"},"clubFinderPostingIds":{"target":202},"combinedGamepadDeviceId":203,"inspectItemLevels":{"target":204}}')
        assert(C_ArtifactUI.GetEquippedRelicLockedReason(22) == "Locked by fixture 2")
        assert(C_ArtifactUI.GetEquippedRelicLockedReason(11) == nil)
        assert(C_ClubFinder.GetPostingIDFromClubFinderGUID("target") == 202)
        assert(C_ClubFinder.GetPostingIDFromClubFinderGUID("player") == nil)
        assert(C_GamePad.GetCombinedDeviceID() == 203)
        assert(C_PaperDollInfo.GetInspectItemLevel("target") == 204)
        assert(C_PaperDollInfo.GetInspectItemLevel("player") == 0)
"##;

#[test]
fn catalog_readings_reflects_replaced_observation() {
    run_scenario(CATALOG_READINGS_REFLECTS_REPLACED_OBSERVATION);
}

#[test]
fn gamepad_bindings_replace_mapping_consistently() {
    run_scenario(
        r##"
        assert(C_GamePad.AxisIndexToConfigName(0) == nil)
        assert(C_GamePad.ButtonBindingToIndex("PAD1") == nil)
        assert(C_GamePad.ButtonIndexToBinding(0) == nil)
        assert(C_GamePad.ButtonIndexToConfigName(0) == nil)
        A_Admin.SetGamePadBindings('{"axisConfigNames":{"0":"LEFTX","1":"LEFTY"},"buttons":{"0":{"configName":"A","bindingName":"PAD1"},"1":{"configName":"B","bindingName":"PAD2"}}}')
        assert(C_GamePad.AxisIndexToConfigName(0) == "LEFTX")
        assert(C_GamePad.AxisIndexToConfigName(1) == "LEFTY")
        assert(C_GamePad.ButtonBindingToIndex("PAD1") == 0)
        assert(C_GamePad.ButtonBindingToIndex("PAD2") == 1)
        assert(C_GamePad.ButtonIndexToBinding(0) == "PAD1")
        assert(C_GamePad.ButtonIndexToBinding(1) == "PAD2")
        assert(C_GamePad.ButtonIndexToConfigName(0) == "A")
        assert(C_GamePad.ButtonIndexToConfigName(1) == "B")
        A_Admin.SetGamePadBindings('{"axisConfigNames":{"0":"RIGHTX"},"buttons":{"0":{"configName":"X","bindingName":"PAD3"}}}')
        assert(C_GamePad.AxisIndexToConfigName(0) == "RIGHTX")
        assert(C_GamePad.AxisIndexToConfigName(1) == nil)
        assert(C_GamePad.ButtonBindingToIndex("PAD3") == 0)
        assert(C_GamePad.ButtonBindingToIndex("PAD1") == nil)
        assert(C_GamePad.ButtonIndexToBinding(0) == "PAD3")
        assert(C_GamePad.ButtonIndexToConfigName(0) == "X")
    "##,
    );
}

#[test]
fn pet_displays_read_ordered_species_catalog() {
    run_scenario(
        r##"
        assert(C_PetJournal.GetNumDisplays(39) == nil)
        assert(C_PetJournal.PetUsesRandomDisplay(39) == nil)
        assert(C_PetJournal.GetDisplayIDByIndex(39, 1) == nil)
        assert(C_PetJournal.GetDisplayProbabilityByIndex(39, 1) == nil)
        A_Admin.SetPetDisplayCatalog('{"species":{"39":{"randomDisplay":true,"displays":[{"displayId":1001,"probability":0.25},{"displayId":1002,"probability":0.75}]},"40":{"randomDisplay":false,"displays":[{"displayId":1003,"probability":1}]}}}')
        assert(C_PetJournal.GetNumDisplays(39) == 2)
        assert(C_PetJournal.GetNumDisplays(40) == 1)
        assert(C_PetJournal.PetUsesRandomDisplay(39) == true)
        assert(C_PetJournal.PetUsesRandomDisplay(40) == false)
        assert(C_PetJournal.GetDisplayIDByIndex(39, 1) == 1001)
        assert(C_PetJournal.GetDisplayIDByIndex(39, 2) == 1002)
        assert(C_PetJournal.GetDisplayProbabilityByIndex(39, 1) == 0.25)
        assert(C_PetJournal.GetDisplayProbabilityByIndex(39, 2) == 0.75)
        assert(C_PetJournal.GetDisplayIDByIndex(40, 2) == nil)
        A_Admin.SetPetDisplayCatalog('{"species":{}}')
        assert(C_PetJournal.GetNumDisplays(39) == nil)
        assert(C_PetJournal.PetUsesRandomDisplay(40) == nil)
    "##,
    );
}

#[cfg(not(classic_client_api))]
#[test]
fn campaign_membership_reads_shared_quest_associations() {
    run_scenario(
        r##"
        assert(C_CampaignInfo.IsCampaignQuest(42) == false)
        A_Admin.SetQuestCampaignAssociations('{"42":77}')
        assert(C_CampaignInfo.IsCampaignQuest(42) == true)
        assert(C_CampaignInfo.GetCampaignID(42) == 77)
        assert(C_CampaignInfo.IsCampaignQuest(43) == false)
        A_Admin.SetQuestCampaignAssociations('{"43":88}')
        assert(C_CampaignInfo.IsCampaignQuest(42) == false)
        assert(C_CampaignInfo.GetCampaignID(42) == 0)
        assert(C_CampaignInfo.IsCampaignQuest(43) == true)
    "##,
    );
}

#[test]
fn account_wide_currency_reads_currency_row() {
    run_scenario(
        r##"
        A_Admin.SetCurrencyAccountWide(738, true)
        A_Admin.SetCurrencyAccountWide(777, false)
        assert(C_CurrencyInfo.IsAccountWideCurrency(738) == true)
        assert(C_CurrencyInfo.GetCurrencyInfo(738).isAccountWide == true)
        assert(C_CurrencyInfo.IsAccountWideCurrency(777) == false)
        A_Admin.SetCurrencyAccountWide(738, false)
        A_Admin.SetCurrencyAccountWide(777, true)
        assert(C_CurrencyInfo.IsAccountWideCurrency(738) == false)
        assert(C_CurrencyInfo.IsAccountWideCurrency(777) == true)
    "##,
    );
}

#[test]
fn merchant_buyback_ids_read_existing_slots() {
    run_scenario(
        r##"
        assert(select('#', C_MerchantFrame.GetBuybackItemID(1)) == 0)
        A_Admin.AddBuybackItem(2840, 5, 300, true, false)
        A_Admin.AddBuybackItem(6948, 1, 900, true, true)
        assert(C_MerchantFrame.GetBuybackItemID(1) == 2840)
        assert(C_MerchantFrame.GetBuybackItemID(2) == 6948)
        assert(select('#', C_MerchantFrame.GetBuybackItemID(3)) == 0)
    "##,
    );
}

#[test]
fn new_transmog_source_clear_updates_shared_set() {
    run_scenario(
        r##"
        assert(C_TransmogSets.IsNewSource(101) == false)
        A_Admin.SetNewTransmogSources('[101,202]')
        assert(C_TransmogSets.IsNewSource(101) == true)
        assert(C_TransmogSets.IsNewSource(202) == true)
        C_TransmogSets.ClearNewSource(101)
        assert(C_TransmogSets.IsNewSource(101) == false)
        assert(C_TransmogSets.IsNewSource(202) == true)
        C_TransmogSets.ClearNewSource(202)
        assert(C_TransmogSets.IsNewSource(202) == false)
    "##,
    );
}

#[test]
fn mythic_plus_season_values_and_last_weekly_best() {
    run_scenario(
        r##"
        assert(select('#', C_MythicPlus.GetLastWeeklyBestInformation()) == 0)
        A_Admin.SetMythicPlusSeasonValues(11, 21, 31)
        local display, milestone, reward = C_MythicPlus.GetCurrentSeasonValues()
        assert(display == 11 and milestone == 21 and reward == 31)
        A_Admin.SetLastMythicPlusWeeklyBest('[503,8]')
        local map, level = C_MythicPlus.GetLastWeeklyBestInformation()
        assert(map == 503 and level == 8)
        A_Admin.SetMythicPlusSeasonValues(12, 22, 32)
        display, milestone, reward = C_MythicPlus.GetCurrentSeasonValues()
        assert(display == 12 and milestone == 22 and reward == 32)
        A_Admin.SetLastMythicPlusWeeklyBest('[507,12]')
        map, level = C_MythicPlus.GetLastWeeklyBestInformation()
        assert(map == 507 and level == 12)
        A_Admin.SetLastMythicPlusWeeklyBest('null')
        assert(select('#', C_MythicPlus.GetLastWeeklyBestInformation()) == 0)
    "##,
    );
}
