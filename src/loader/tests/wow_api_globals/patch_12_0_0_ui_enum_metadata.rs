//! Focused retail 12.0.0 metadata for UI-facing enum families.

#![cfg(feature = "retail-12-0-0")]

use super::super::*;

#[test]
fn test_patch_12_0_0_ui_global_constant_values() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
                local expected = {
                    LE_FRAME_TUTORIAL_JOURNEYS_TAB = 163,
                    LE_FRAME_TUTORIAL_LINK_TRANSMOG_CUSTOM_SET = 110,
                    LE_FRAME_TUTORIAL_TRANSMOG_CUSTOM_SET_DROPDOWN = 38,
                    LE_PET_JOURNAL_FILTER_TYPE_BATTLE_PETS = 3,
                    LE_PET_JOURNAL_FILTER_TYPE_NON_COMBAT_PETS = 4,
                }
                for name, expected_value in pairs(expected) do
                    local value = _G[name]
                    if type(value) ~= "number" then
                        return name .. ":type=" .. type(value)
                    end
                    if value ~= expected_value then
                        return name .. ":value=" .. tostring(value)
                    end
                end
                return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "retail 12.0.0 UI global constants did not match the source register"
    );
}

#[test]
fn test_patch_12_0_0_cvar_defaults() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
                local expected = {
                    CAAEnabled = "0",
                    CAAInterruptCast = "0",
                    CAAInterruptCastSuccess = "0",
                    CAAPartyHealthFrequency = "0",
                    CAAPartyHealthPercent = "0",
                    CAAPlayerCastFormat = "4",
                    CAAPlayerCastMinTime = "1.500000",
                    CAAPlayerCastMode = "0",
                    CAAPlayerCastThrottle = "0.000000",
                    CAAPlayerHealthFormat = "1",
                    CAAPlayerHealthPercent = "0",
                    CAAPlayerHealthThrottle = "0.000000",
                    CAAResource1Formats = "",
                    CAAResource1Percents = "",
                    CAAResource1Throttle = "0.000000",
                    CAAResource2Formats = "",
                    CAAResource2Percents = "",
                    CAAResource2Throttle = "0.000000",
                    CAASayCombatEnd = "1",
                    CAASayCombatStart = "1",
                    CAASayIfTargeted = "",
                    CAASayTargetName = "1",
                    CAASpeed = "0",
                    CAATargetCastFormat = "0",
                    CAATargetCastMinTime = "1.500000",
                    CAATargetCastMode = "0",
                    CAATargetCastThrottle = "0.000000",
                    CAATargetDeathBehavior = "0",
                    CAATargetHealthFormat = "3",
                    CAATargetHealthPercent = "2",
                    CAATargetHealthThrottle = "0.000000",
                    CAAVoice = "0",
                    CAAVolume = "100",
                    Sound_EnableEncounterWarningsSounds = "1",
                    Sound_EncounterWarningsVolume = "1.000000",
                    WorldTextCritScreenY_v2 = "0.0275",
                    WorldTextGravity_v2 = "0.500000",
                    WorldTextMinAlpha_v2 = "0.500000",
                    WorldTextNonRandomZ_v2 = "2.5",
                    WorldTextRampDuration_v2 = "1.000000",
                    WorldTextRampPowCrit_v2 = "8.000000",
                    WorldTextRampPow_v2 = "1.900000",
                    WorldTextRandomXY_v2 = "0.0",
                    WorldTextRandomZMax_v2 = "1.5",
                    WorldTextRandomZMin_v2 = "0.8",
                    WorldTextScale_v2 = "1.000000",
                    WorldTextScreenY_v2 = "0.015",
                    WorldTextStartPosRandomness_v2 = "1.0",
                    addonChatRestrictionsForced = "0",
                    alwaysShowRuneIcons = "0",
                    chatBubblesRaid = "0",
                    combatWarningsEnabled = "1",
                    damageMeterEnabled = "0",
                    disableSuggestedLevelActivityFilter = "0",
                    externalDefensivesEnabled = "0",
                    floatingCombatTextAuraFade_v2 = "0",
                    floatingCombatTextAuras_v2 = "0",
                    floatingCombatTextCombatDamage_v2 = "1",
                    floatingCombatTextCombatDamageAllAutos_v2 = "1",
                    floatingCombatTextCombatDamageDirectionalOffset_v2 = "1.000000",
                    floatingCombatTextCombatDamageDirectionalScale_v2 = "1.000000",
                    floatingCombatTextCombatHealingAbsorbSelf_v2 = "1",
                    floatingCombatTextCombatHealingAbsorbTarget_v2 = "1",
                    floatingCombatTextCombatHealing_v2 = "1",
                    floatingCombatTextCombatLogPeriodicSpells_v2 = "1",
                    floatingCombatTextCombatState_v2 = "0",
                    floatingCombatTextComboPoints_v2 = "0",
                    floatingCombatTextDamageReduction_v2 = "0",
                    floatingCombatTextDodgeParryMiss_v2 = "0",
                    floatingCombatTextEnergyGains_v2 = "0",
                    floatingCombatTextFloatMode_v2 = "1",
                    floatingCombatTextFriendlyHealers_v2 = "0",
                    floatingCombatTextHonorGains_v2 = "0",
                    floatingCombatTextLowManaHealth_v2 = "1",
                    floatingCombatTextPeriodicEnergyGains_v2 = "0",
                    floatingCombatTextPetMeleeDamage_v2 = "1",
                    floatingCombatTextPetSpellDamage_v2 = "1",
                    floatingCombatTextReactives_v2 = "1",
                    floatingCombatTextRepChanges_v2 = "0",
                    enablePetBattleFloatingCombatText_v2 = "1",
                    encounterTimelineEnabled = "1",
                    encounterTimelineHideForOtherRoles = "0",
                    encounterTimelineHideLongCountdowns = "0",
                    encounterTimelineHideQueuedCountdowns = "0",
                    encounterTimelineIconographyEnabled = "1",
                    encounterTimelineIconographyHiddenMask = string.char(1),
                    encounterWarningsDefaultMessageDuration = "3500",
                    encounterWarningsEnabled = "1",
                    encounterWarningsHideIfNotTargetingPlayer = "0",
                    encounterWarningsLevel = "0",
                    equipmentManager = "1",
                    lastTransmogCustomSetIDNoSpec = "",
                    lastTransmogCustomSetIDSpec1 = "",
                    lastTransmogCustomSetIDSpec2 = "",
                    lastTransmogCustomSetIDSpec3 = "",
                    lastTransmogCustomSetIDSpec4 = "",
                    lastTransmogOutfitIDNoSpec = "",
                    lfgListAdvancedFiltersVersion = "0",
                    majorFactionRenownMap = "",
                    nameplateAuraScale = "1.000000",
                    nameplateCastBarDisplay = string.char(2) .. "[",
                    nameplateDebuffPadding = "0",
                    nameplateEnemyNpcAuraDisplay = string.char(2) .. "C",
                    nameplateEnemyPlayerAuraDisplay = string.char(2) .. "C",
                    nameplateFriendlyPlayerAuraDisplay = string.char(2) .. "C",
                    nameplateInfoDisplay = string.char(2) .. "D",
                    nameplateShowCastBars = "1",
                    nameplateShowClassColor = "1",
                    nameplateShowFriendlyClassColor = "1",
                    nameplateShowFriendlyNpcs = "0",
                    nameplateShowFriendlyPlayerGuardians = "0",
                    nameplateShowFriendlyPlayerMinions = "0",
                    nameplateShowFriendlyPlayerPets = "0",
                    nameplateShowFriendlyPlayerTotems = "0",
                    nameplateShowFriendlyPlayers = "0",
                    nameplateShowOffscreen = "0",
                    nameplateShowOnlyNameForFriendlyPlayerUnits = "0",
                    nameplateSimplifiedTypes = string.char(2),
                    nameplateSize = "1",
                    nameplateStackingTypes = string.char(2),
                    nameplateStyle = "0",
                    nameplateThreatDisplay = string.char(2),
                    petJournalFilterVersion = "0",
                    raidFramesCenterBigDefensive = "1",
                    raidFramesDispelIndicatorOverlay = "1",
                    raidFramesDispelIndicatorType = "2",
                    raidFramesDisplayLargerRoleSpecificDebuffs = "1",
                    raidFramesHealthBarColor = "FF2B9305",
                    scriptWarnings = "0",
                    showAllItemsInTransmog = "0",
                    showCustomSetDetails = "1",
                    spellDiminishPVPEnemiesEnabled = "1",
                    spellDiminishPVPOnlyTriggerableByMe = "0",
                    trackedInitiativeTasks = "",
                    transmogHideIgnoredSlots = "0",
                    transmogrifySetsFilters = "0",
                }
                for name, expected_value in pairs(expected) do
                    local value = GetCVar(name)
                    if value ~= expected_value then
                        return name .. ":value=" .. tostring(value)
                    end
                    local default_value = GetCVarDefault(name)
                    if default_value ~= expected_value then
                        return name .. ":default=" .. tostring(default_value)
                    end
                end
                return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "retail 12.0.0 CVar defaults did not match the source register"
    );
}
