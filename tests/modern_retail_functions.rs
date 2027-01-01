//! Retail, PTR and Forever functions of `docs/specs/documented-client-functions.md` that no stock
//! file calls.
#![cfg(modern_retail_api)]

use wow_ui_sim::c_api::quest_readiness::QuestDialogPhase;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GossipQuestRow;

/// Each row is one group of calls with the state that they read or change.
const GROUPS: &[(&str, &str)] = &[
    (
        "screen",
        r##"
        assert(select("#", AutoChooseCurrentGraphicsSetting()) == 0)
        local width, height = GetCurrentScaledResolution()
        local physicalWidth, physicalHeight = GetPhysicalScreenSize()
        assert(width >= 1 and width <= physicalWidth and height >= 1 and height <= physicalHeight)
        assert(math.abs(GetMonitorAspectRatio() - physicalWidth / physicalHeight) < 0.001)
        assert(select("#", GetVideoCaps()) == 7 and select(6, GetVideoCaps()) == 16)
        assert(select("#", SetSelectedScreenResolutionIndex("2")) == 0)
        assert(not pcall(SetSelectedScreenResolutionIndex))
        local frame = CreateFrame("Frame")
        frame:SetSize(100, 768 * 2)
        SetupFullscreenScale(frame)
        assert(math.abs(frame:GetEffectiveScale() - 0.5) < 0.001)
        frame:SetSize(10, 10)
        SetupFullscreenScale(frame)
        assert(frame:GetScale() == 1 and not pcall(SetupFullscreenScale))
        "##,
    ),
    (
        "other functions",
        r##"
        assert(C_Debug.FrameXMLDebug() == 0 and C_Debug.FrameXMLDebug(2) == 2)
        assert(C_Debug.FrameXMLDebug() == 2 and not pcall(C_Debug.FrameXMLDebug, {}))
        assert(select("#", C_Debug.ToggleDebugCharInfo()) == 0)
        local entry = { recordID = 1, variantIdentifier = 0 }
        assert(C_HousingCatalog.GetCatalogEntryDebugInfoForID(entry) == nil)
        assert(not pcall(C_HousingCatalog.GetCatalogEntryDebugInfoForID, 1))
        assert(not pcall(C_HousingDecor.GetDecorDebugInfoForGUID))
        assert(C_HousingDecor.GetSelectedDecorDebugInfo() == nil)
        assert(EJ_GetInstanceForMap(0) == 0 and not pcall(EJ_GetInstanceForMap))
        assert(#GetPendingInviteConfirmations() == 0)
        assert(IsPlayerNeutral() == (UnitFactionGroup("player") == "Neutral"))
        assert(select("#", OpenTrainer()) == 0)
        local events = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("UPDATE_INVENTORY_DURABILITY")
        listener:SetScript("OnEvent", function() events = events + 1 end)
        assert(select("#", UpdateInventoryAlertStatus()) == 0 and events == 1)
        assert(string.concat() == "" and string.concat("a", 1, "b") == "a1b")
        assert(string.concat(nil) == nil and not pcall(string.concat, "a", nil))
        "##,
    ),
    (
        "macros, achievements and chat",
        r##"
        local id = CreateMacro("Lane651j", 134400, "")
        assert(GetMacroItem(id) == nil and SetMacroSpell("no such macro", 133) == nil)
        assert(not pcall(SetMacroSpell, id) and not pcall(SetMacroItem, id))
        assert(SetMacroSpell(id, 133) == true and GetMacroSpell(id) == 133)
        assert(SetMacroItem("Lane651j", 6948) == true and GetMacroSpell(id) == nil)
        local name, link = GetMacroItem(id)
        assert(name == C_Item.GetItemNameByID(6948) and link:find("item:6948", 1, true))
        assert(SetMacroItem(id, 0) == false and select("#", GetMacroItem(id)) == 0)
        assert(GetRunningMacro() == nil and GetRunningMacroButton() == nil)
        EditMacro(id, nil, nil, "/dance")
        C_Macro.SetMacroExecuteLineCallback(function()
            Lane651j = { GetRunningMacro(), GetRunningMacroButton() }
        end)
        RunMacro(id, "RightButton")
        assert(Lane651j[1] == id and Lane651j[2] == "RightButton" and GetRunningMacro() == nil)
        local count = GetNumModifiedClickActions()
        assert(count > 0 and GetModifiedClick(GetModifiedClickAction(count)) ~= nil)
        assert(GetModifiedClickAction(0) == nil and GetModifiedClickAction(count + 1) == nil)
        assert(not pcall(GetModifiedClickAction))
        assert(IsBNLogin() == true and select("#", BNTokenFindName("Thrall")) == 0)
        local before, after = BNTokenFindName("to |Kq1|k: hello")
        assert(before == "to " and after == ": hello" and not pcall(BNTokenFindName))
        assert(select("#", ChannelSetAllSilent(1, "Thrall", true)) == 0)
        assert(not pcall(ChannelSetAllSilent) and not pcall(ChannelSetPartyMemberSilent))
        SetAchievementSearchString("level")
        assert(select("#", ClearAchievementSearchString()) == 0)
        ClearAchievementComparisonUnit()
        local total, completed = GetNumComparisonCompletedAchievements()
        assert(total == 0 and completed == 0)
        assert(select("#", GetLatestCompletedComparisonAchievements()) == 0)
        assert(select("#", GetLatestUpdatedComparisonStats()) == 0)
        assert(select("#", GetLatestUpdatedStats()) <= 5)
        "##,
    ),
    (
        "pets, vehicles and movement",
        r##"
        assert(C_Debug.DashboardIsEnabled() == false and C_PetJournal.IsJournalReadOnly() == false)
        local pet = C_PetJournal.GetOwnedPetIDs()[1]
        assert(C_PetJournal.PetIsUsable(pet) == true and C_PetJournal.PetIsCapturable(pet) == false)
        assert(C_PetJournal.PetIsUsable("BattlePet-0-000000000000") == false)
        assert(not pcall(C_PetJournal.PetIsUsable) and not pcall(C_PetJournal.PetIsCapturable))
        SummonRandomCritter()
        assert(C_PetJournal.GetSummonedPetGUID() ~= nil)
        for _, query in ipairs({
            CanSwitchVehicleSeats, IsUsingVehicleControls, IsVehicleAimPowerAdjustable,
            CanGamePadControlCursor, IsGamePadFreelookEnabled, IsPetAttackActive,
        }) do
            assert(query() == false)
        end
        assert(VehicleAimGetNormPower() == 0 and select("#", VehicleAimRequestAngle()) == 0)
        assert(select("#", VehicleAimSetNormPower(1)) == 0)
        assert(GetPetTimeRemaining() == nil and GetPetActionsUsable() == IsPetActive())
        assert(select("#", PetStopAttack()) == 0)
        assert(select("#", SetSpellbookPetAction(1)) == 0 and not pcall(SetSpellbookPetAction, 8))
        SetGamePadFreeLook(true)
        assert(IsGamePadFreelookEnabled() == true)
        SetGamePadFreeLook()
        assert(IsGamePadFreelookEnabled() == false)
        SetMoveEnabled(false)
        MoveForwardStart()
        assert(IsPlayerMoving() == false)
        SetMoveEnabled(true)
        assert(IsPlayerMoving() == true)
        MoveForwardStop()
        SetTurnEnabled(true)
        "##,
    ),
    (
        "loot, trade and archaeology",
        r##"
        assert(next(GetLootInfo()) == nil and select("#", GetLootSourceInfo(1)) == 0)
        A_Admin.AddLootItem(6948, 3)
        local rows = GetLootInfo()
        local icon, name, quantity, _, quality = GetLootSlotInfo(1)
        assert(#rows == 1 and rows[1].item == name and rows[1].texture == icon)
        assert(rows[1].quantity == quantity and quantity == 3 and rows[1].quality == quality)
        assert(rows[1].locked == false and rows[1].isQuestItem == false and rows[1].roll == false)
        local source, amount = GetLootSourceInfo(1)
        assert(source == nil and amount == 3 and select("#", GetLootSourceInfo(2)) == 0)
        assert(select("#", CancelMasterLootRoll(1)) == 0 and not pcall(CancelMasterLootRoll))
        local texture = UIParent:CreateTexture()
        assert(SetLootPortrait(texture) == false and texture:GetTexture() ~= nil)
        assert(not pcall(SetLootPortrait) and not pcall(SetLootPortrait, UIParent))
        for _, currency in ipairs({ GetPlayerTradeCurrency, GetTargetTradeCurrency }) do
            local id, count = currency()
            assert(id == 0 and count == 0)
        end
        assert(select("#", GetTabardInfo()) == 0)
        assert(select("#", GetActiveArtifactByRace(1)) == 0 and CanItemBeSocketedToArtifact(1) == false)
        SetSelectedArtifact(1)
        assert(select("#", GetActiveArtifactByRace(1)) == 8 and select("#", GetActiveArtifactByRace(2)) == 0)
        "##,
    ),
    (
        "recipe list",
        r##"
        local low, high = C_TradeSkillUI.GetRecipeItemLevelFilter()
        assert(low == 0 and high == 0 and C_TradeSkillUI.IsRecipeSearchInProgress() == false)
        C_TradeSkillUI.SetRecipeItemLevelFilter(10, 20)
        low, high = C_TradeSkillUI.GetRecipeItemLevelFilter()
        assert(low == 10 and high == 20 and C_TradeSkillUI.IsRecipeSearchInProgress() == true)
        C_TradeSkillUI.SetRecipeItemLevelFilter(0, 0)
        assert(C_TradeSkillUI.IsRecipeRepeating() == false)
        assert(select("#", C_TradeSkillUI.StopRecipeRepeat()) == 0)
        assert(not pcall(C_TradeSkillUI.GetSubCategories))
        assert(select("#", C_TradeSkillUI.GetSubCategories(-1)) == 0)
        assert(C_TradeSkillUI.OpenTradeSkill(164))
        local children = 0
        for _, root in ipairs({ C_TradeSkillUI.GetCategories() }) do
            for _, child in ipairs({ C_TradeSkillUI.GetSubCategories(root) }) do
                children = children + 1
                assert(C_TradeSkillUI.GetCategoryInfo(child).parentCategoryID == root)
            end
        end
        assert(children > 0)
        "##,
    ),
    (
        "player against player",
        r##"
        local function warGame(index)
            local allowed, low, high = CanInitiateWarGame(index)
            return tostring(allowed) .. low .. "," .. high
        end
        assert(warGame(1) == "false0,0" and warGame({}) == "false0,0" and warGame() == "false0,0")
        UpdateWarGamesList()
        assert(GetNumWarGameTypes() > 1 and warGame(1) == "false0,0")
        local low, high = select(5, GetWarGameTypeInfo(2))
        assert(low > 0 and warGame(2) == "false" .. low .. "," .. high)
        assert(select("#", GetWarGameQueueStatus()) == 0 and IsWargame() == false)
        assert(select("#", GetRatedBattleGroundInfo()) == 0)
        local first, second = GetBattlegroundPoints()
        assert(first == 0 and second == 0)
        assert(GetPreviousArenaSeason() == 0)
        A_Admin.SetCurrentArenaSeason(12)
        assert(GetPreviousArenaSeason() == 11)
        local name, rating, _, _, size = GetBattlefieldTeamInfo(2)
        assert(name == nil and rating == 0 and size == 0)
        local ok, message = pcall(GetBattlefieldTeamInfo)
        assert(not ok and message:find("Usage: GetBattlefieldTeamInfo", 1, true), message)
        "##,
    ),
    (
        "old quest queries",
        r##"
        assert(GetActiveLevel(1) == 0 and GetAvailableLevel(1) == 0)
        assert(IsAvailableQuestTrivial(1) == false and QuestGetAutoLaunched() == false)
        assert(QuestIsDaily() == false and QuestIsWeekly() == false)
        assert(GetQuestExpansion(1) == 0 and IsBreadcrumbQuest(1) == false and IsStoryQuest(1) == false)
        assert(select("#", GetQuestLogPortraitTurnIn()) == 0)
        assert(GetRewardNumSkillUps() == 0 and GetRewardSkillLineID() == 0)
        assert(GetMaxRewardCurrencies() == 4)
        assert(GetNumTreasurePickerItems() == 0 and QuestLogRewardHasTreasurePicker() == false)
        assert(select("#", GetTreasurePickerItemInfo(0)) == 0)
        assert(select("#", GetTreasurePickerItemInfo(1)) == 6 and select(3, GetTreasurePickerItemInfo(1)) == 1)
        assert(select("#", ArchaeologyGetIconInfo(1)) == 0)
        assert(ArchaeologyMapUpdateAll(1) == 0 and ArcheologyGetVisibleBlobID(1) == 0)
        local areas = { 1, 2 }
        assert(GetTaskPOIs(areas) == areas and next(areas) == nil and next(GetTaskPOIs()) == nil)
        assert(select("#", SetPOIIconOverlapDistance(5)) == 0 and select("#", SetPOIIconOverlapPushDistance("5")) == 0)
        for _, name in ipairs({ "GetActiveLevel", "GetQuestExpansion", "IsStoryQuest", "SetPOIIconOverlapDistance" }) do
            local ok, message = pcall(_G[name])
            assert(not ok and message:find("Usage: " .. name, 1, true), message)
        end
        assert(not pcall(GetTaskPOIs, 7))
        "##,
    ),
    (
        "old talents",
        r##"
        assert(next(GetFailedTalentIDs()) == nil and next(GetFailedPVPTalentIDs()) == nil)
        assert(select("#", ClearFailedTalentIDs()) == 0 and select("#", ClearFailedPVPTalentIDs()) == 0)
        assert(select("#", GetInspectTalent("target", 1)) == 0 and GetMaxTalentTier() == 0)
        assert(select("#", GetTalentInfoByID(1)) == 0 and select("#", GetTalentLink("1")) == 0)
        assert(LearnTalent(1) == false and LearnTalents(1, 2) == false)
        assert(select("#", RemoveTalent(1)) == 0 and select("#", RemovePvpTalent(1)) == 0)
        assert(select("#", UnlearnSpecialization(1)) == 0)
        for _, name in ipairs({ "GetTalentLink", "LearnTalents", "RemovePvpTalent", "UnlearnSpecialization" }) do
            local ok, message = pcall(_G[name])
            assert(not ok and message:find("Usage: " .. name, 1, true), message)
        end
        local granted, spells = GetSpellsForCharacterUpgradeTier(1)
        assert(granted == false and spells == nil)
        local spec = C_SpecializationInfo.GetSpecializationInfo(C_SpecializationInfo.GetSpecialization())
        assert(GetPrimarySpecialization() == spec)
        assert(GetNumUnspentPvpTalents() == 4)
        assert(select("#", GetPvpTalentInfoBySpecialization(1, 2, 3)) == 0)
        "##,
    ),
    (
        "raid profiles",
        r##"
        assert(GetNumRaidProfiles() == 0 and GetMaxNumCUFProfiles() == 5)
        assert(select("#", GetRaidProfileName(1)) == 0 and not RaidProfileExists("Raid"))
        CreateNewRaidProfile("Raid")
        SetRaidProfileOption("Raid", "frameWidth", "90")
        SetRaidProfileOption("Raid", "sortBy", "group")
        CreateNewRaidProfile("Copy", "Raid")
        assert(GetNumRaidProfiles() == 2 and GetRaidProfileName(2) == "Copy")
        assert(GetRaidProfileOption("Copy", "frameWidth") == 90)
        assert(not pcall(CreateNewRaidProfile, "Raid"))
        assert(not pcall(SetRaidProfileOption, "Raid", "sortBy", "size"))
        assert(not pcall(GetRaidProfileOption, "Raid", "noOption"))
        assert(select("#", GetRaidProfileOption("None", "noOption")) == 0)

        assert(not RaidProfileHasUnsavedChanges())
        SaveRaidProfileCopy("Raid")
        SetRaidProfileOption("Raid", "displayPets", 1)
        assert(RaidProfileHasUnsavedChanges() and GetRaidProfileOption("Raid", "displayPets") == true)
        RestoreRaidProfileFromCopy()
        assert(not RaidProfileHasUnsavedChanges())
        local options = GetRaidProfileFlattenedOptions("Raid")
        assert(options.displayPets == false and options.sortBy == "group" and options.autoActivatePvP == nil)

        SetRaidProfileSavedPosition("Raid", false, "TOP", 10, "BOTTOM", 20, "ATTACHED", 0)
        local position = {GetRaidProfileSavedPosition("Raid")}
        assert(#position == 7 and position[1] == false and position[3] == 10 and position[6] == "ATTACHED")
        assert(not pcall(SetRaidProfileSavedPosition, "Raid", false, "LEFT", 10, "BOTTOM", 20, "LEFT", 0))
        DeleteRaidProfile("Raid")
        assert(GetRaidProfileName(1) == "Copy" and GetNumRaidProfiles() == 1)
        "##,
    ),
    (
        "old guild queries",
        r##"
        A_Admin.SetGuildInfo("Test Guild", "Officer", 1)
        local flags = {}
        for index = 1, 21 do flags[index] = index == 18 end
        A_Admin.SetGuildRanks({{name = "Leader", flags = {}}, {name = "Officer", flags = flags},
            {name = "Member", flags = {}}, {name = "Initiate", flags = {}}})
        A_Admin.SetGuildRoster([==[[
            {"name": "Own", "guid": "Player-1-1", "rankIndex": 2, "online": true},
            {"name": "Leader", "guid": "Player-1-2", "rankIndex": 1, "online": true},
            {"name": "Low", "guid": "Player-1-3", "rankIndex": 4, "online": true}]]==])
        assert(IsInAuthenticatedRank() == true and GuildMasterAbsent() == false)
        A_Admin.SetCanReplaceGuildMaster(true)
        assert(GuildMasterAbsent() == true)
        GuildControlSetRank(3)
        assert(GuildControlGetRank() == 3)

        assert(GetPromotionRank(3) == 3 and GetDemotionRank(3) == nil)
        assert(GetPromotionRank(2) == nil and GetPromotionRank(9) == nil)
        assert(select("#", SetGuildMemberRank(3, 3)) == 0)
        assert(select(3, GetGuildRosterInfo(3)) == 2)
        assert(GetPromotionRank(3) == nil and GetDemotionRank("3") == 4)
        SetGuildMemberRank(3, 1)
        SetGuildMemberRank(9, 3)
        assert(select(3, GetGuildRosterInfo(3)) == 2)
        assert(not pcall(GetPromotionRank) and not pcall(SetGuildMemberRank, 3))

        GuildNewsSort(1)
        assert(GetGuildNewsSort() == true)
        GuildNewsSort(0)
        assert(GetGuildNewsSort() == false)
        assert(select("#", GetGuildNewsMemberName(GetNumGuildNews() + 1, 1)) == 0)
        assert(select("#", CloseGuildRoster()) == 0)
        assert(GetGuildBankBonusDepositMoney() == 0)
        assert(GetGuildRosterLargestAchievementPoints() == 0)
        assert(select("#", GetGuildMemberRecipes("Low", 171)) == 0)
        assert(not pcall(GetGuildMemberRecipes, "Low"))

        assert(GetNumGuildTradeSkill() == 0 and select("#", GetGuildTradeSkillInfo(1)) == 0)
        for _, name in ipairs({"CollapseGuildTradeSkillHeader", "ExpandGuildTradeSkillHeader",
            "SetGuildTradeSkillCategoryFilter"}) do
            assert(select("#", _G[name](-1)) == 0 and not pcall(_G[name], "x"), name)
        end
        for _, name in ipairs({"SetGuildTradeSkillItemNameFilter", "SortGuildTradeSkill"}) do
            assert(select("#", _G[name]("name")) == 0 and not pcall(_G[name]), name)
        end
        "##,
    ),
    (
        "help service",
        r##"
        for _, name in ipairs({"GMEuropaBugsEnabled", "GMEuropaComplaintsEnabled",
            "GMEuropaSuggestionsEnabled", "GMEuropaTicketsEnabled",
            "GMItemRestorationButtonEnabled", "GMQuickTicketSystemEnabled",
            "GMQuickTicketSystemThrottled"}) do
            assert(_G[name]() == false, name)
        end
        assert(select("#", GetGMTicket()) == 0 and select("#", GMResponseResolve()) == 0)
        assert(select("#", GMReportLag("1")) == 0 and not pcall(GMReportLag))
        assert(select("#", GMSurveyQuestion(1)) == 1 and GMSurveyQuestion(1) == nil)
        assert(select("#", GMSurveyAnswer(1, 1)) == 1 and not pcall(GMSurveyAnswer, 1))
        assert(GMSurveyNumAnswers(1) == 0)
        GMSurveyAnswerSubmit(15, 3, "good")
        assert(not pcall(GMSurveyAnswerSubmit, 16, 3, "good"))
        assert(not pcall(GMSurveyAnswerSubmit, 1, 3))
        GMSurveyCommentSubmit("")
        GMSurveySubmit()
        local ok, err = pcall(GMRequestPlayerInfo, "Uther")
        assert(not ok and err:find("Access Denied"), err)
        "##,
    ),
    (
        "artifact respec",
        r##"
        assert(select("#", C_ArtifactUI.GetRespecArtifactInfo()) == 0)
        assert(select("#", C_ArtifactUI.GetRespecArtifactArtInfo()) == 0)
        C_ArtifactUI.SetForgeCamera()
        C_ArtifactUI.ClearForgeCamera()
        "##,
    ),
    (
        "console scripts",
        r##"
        A_Admin.SetConsoleCollectionCatalog([[{"scripts": {"7":
            {"name": "Reload", "script": "ReloadUI()", "isLuaScript": true}}}]])
        local data = C_ConsoleScriptCollection.GetScriptData(7)
        assert(data.ID == 7 and data.name == "Reload" and data.script == "ReloadUI()")
        assert(data.isLuaScript and data.params == "")
        assert(C_ConsoleScriptCollection.GetScriptData(8) == nil)
        "##,
    ),
    (
        "encounter journal",
        r##"
        assert(C_EncounterJournal.GetEncounterJournalLink(1, 89, "Boss", 2)
            == "|cff66bbff|Hjournal:1:89:2|h[Boss]|h|r")
        assert(C_EncounterJournal.GetEncounterJournalLink(3, 89, "Tier", 65538)
            == "|cff66bbff|Hjournal:3:89:2|h[Tier]|h|r")
        assert(not pcall(C_EncounterJournal.GetEncounterJournalLink, 4, 89, "Boss", 2))
        local heard = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("EJ_DIFFICULTY_UPDATE")
        listener:SetScript("OnEvent", function(_, _, difficulty) table.insert(heard, difficulty) end)
        C_EncounterJournal.SetPreviewMythicPlusLevel(10)
        C_EncounterJournal.SetPreviewPvpTier(2)
        assert(#heard == 2 and heard[1] == EJ_GetDifficulty())
        "##,
    ),
    (
        "item upgrade",
        r##"
        assert(C_Item.GetItemUpgradeInfo("no such item") == nil)
        assert(not pcall(C_Item.GetItemUpgradeInfo, {}))
        local plain = C_Item.GetItemUpgradeInfo(19019)
        assert(plain.currentLevel == 0 and plain.maxLevel == 0 and plain.trackString == nil)
        A_Admin.SetItemUpgradePreview(19019, [==[{"currentItemLevel": 200,
            "isPvpItemLevel": false,
            "info": {"iconID": 135349, "name": "Supplied", "itemUpgradeable": true,
            "displayQuality": 4, "highWatermarkSlot": 0, "currUpgrade": 1, "maxUpgrade": 2,
            "minItemLevel": 200, "maxItemLevel": 204, "customUpgradeString": "Champion",
            "upgradeCostTypesForSeason": [], "upgradeLevelInfos": []}}]==])
        local info = C_Item.GetItemUpgradeInfo(19019)
        assert(info.currentLevel == 1 and info.maxLevel == 2 and info.maxItemLevel == 204)
        assert(info.trackString == "Champion" and info.trackStringID == nil)
        "##,
    ),
    (
        "atlas ID",
        r##"
        assert(C_Texture.GetAtlasID("MainPet-PetFamilyFrame") == 88)
        assert(C_Texture.GetAtlasID("no-such-atlas") == 0)
        "##,
    ),
    (
        "gamepad",
        r##"
        local guid = string.rep("0a", 16)
        assert(C_GamePad.AddSDLMapping(0, guid .. ",Pad,a:b0"))
        assert(not C_GamePad.AddSDLMapping(0, "Pad,a:b0"))
        assert(C_GamePad.AddSDLMapping(1, guid .. ",Pad,a:b0") == false)
        assert(not pcall(C_GamePad.AddSDLMapping, 2, guid .. ",Pad,a:b0"))
        assert(not pcall(C_GamePad.AddSDLMapping, nil, guid .. ",Pad,a:b0"))
        assert(C_GamePad.StickIndexToConfigName)
        "##,
    ),
    (
        "totem target",
        r##"
        ClearTarget()
        TargetTotem(1)
        assert(not UnitExists("target"))
        A_Admin.SetTotem(1, { name = "Searing Totem", startTime = GetTime(), duration = 60,
            icon = 135825, modRate = 1, spellID = 3599, cannotDismiss = false })
        TargetTotem(1)
        assert(UnitName("target") == "Searing Totem")
        TargetTotem(9)
        assert(UnitName("target") == "Searing Totem")
        TargetToggle()
        assert(not UnitExists("target"))
        "##,
    ),
    (
        "club finder settings",
        r##"
        SetCVar("clubFinderPlayerSettings", 4096)
        C_ClubFinder.CheckAllPlayerApplicantSettings()
        assert(GetCVar("clubFinderPlayerSettings") == "8190")
        assert(GetCVar("clubFinderPlayerLanguageSettings") == "-1")
        "##,
    ),
    (
        "single calls",
        r##"
        assert(CaseAccentInsensitiveParse("Élan ÑANDÚ ЁЖ") == "élan ñandú ёж")
        local key = GetCVar("ConsoleKey")
        SetConsoleKey("z")
        assert(GetCVar("ConsoleKey") == key)
        assert(GetCurrentEventID() == nil)
        assert(select("#", GetEventTime(1)) == 0)
        assert(C_CurveUtil.EvaluateGameCurve(0, 5) == 0)
        assert(GetMaximumExpansionLevel() >= GetExpansionLevel())
        "##,
    ),
    (
        "old battleground, quest and group finder calls",
        r##"
        assert(CanJoinBattlefieldAsGroup() == false)
        assert(GetNumBattlefieldVehicles() == 0)
        assert(GetBattlefieldMapIconScale() == 1)
        assert(GetMaxRewardCurrencies() == 4)
        assert(select("#", SetLFGComment("summoner")) == 0)
        assert(select(6, GetLFGInfoServer(LE_LFG_CATEGORY_LFD)) == "")
        "##,
    ),
    (
        "old group finder queries",
        r##"
        for _, name in ipairs({"GetBestFlexRaidChoice", "RefreshLFGList", "SearchLFGGetJoinedID",
            "SearchLFGGetPartyResults", "SearchLFGGetResults", "SearchLFGLeave"}) do
            assert(select("#", _G[name]()) == 0, name)
        end
        for _, name in ipairs({"GetFlexRaidDungeonInfo", "GetLFGDungeonRewardCapBarInfo",
            "GetLFGRoleUpdateMember"}) do
            assert(select("#", _G[name]("1")) == 0 and not pcall(_G[name], "x"), name)
        end
        for _, name in ipairs({"SearchLFGGetEncounterResults", "SearchLFGJoin"}) do
            assert(select("#", _G[name](1, 2)) == 0 and not pcall(_G[name], 1), name)
        end
        assert(select("#", SearchLFGSort("name")) == 0 and not pcall(SearchLFGSort))
        assert(GetNumFlexRaidDungeons() == 0)
        local shown, total = SearchLFGGetNumResults()
        assert(shown == 0 and total == 0)
        local order = {5, 6}
        assert(GetLFRChoiceOrder(order) == order and next(order) == nil)
        assert(next(GetLFRChoiceOrder()) == nil and not pcall(GetLFRChoiceOrder, 1))
        assert(GetNumScenarios() == #GetScenariosChoiceOrder())
        assert(IsInScenarioGroup() == false)
        A_Admin.SetScenarioCriteria({stepID = 1, title = "Main", description = "Details"}, {})
        A_Admin.SetPartySize(0)
        assert(IsInScenarioGroup() == false)
        A_Admin.SetPartySize(2)
        assert(IsInScenarioGroup() == true)
        "##,
    ),
    (
        "services that the simulator does not have",
        r##"
        assert(C_CatalogShop.BulkPurchaseProducts({ 1 }) == false)
        assert(next(C_CatalogShop.GetAvailableTransmogRaceInfos()) == nil)
        for name, call in pairs({
            OpeningCinematic = OpeningCinematic, OutageDetected = OutageDetected, Stuck = Stuck,
            ReportStuckInCombat = C_ReportSystem.ReportStuckInCombat,
            ClearAllFinderCache = C_ClubFinder.ClearAllFinderCache,
            ClearClubApplicantsCache = C_ClubFinder.ClearClubApplicantsCache,
            ClearClubFinderPostingsCache = C_ClubFinder.ClearClubFinderPostingsCache,
            GetGuildLeaders = C_ChallengeMode.GetGuildLeaders,
            TalentTestUnlearnSpells = C_Traits.TalentTestUnlearnSpells,
        }) do
            assert(select("#", call()) == 0, name)
        end
        ReportBug("text")
        ReportSuggestion("text")
        C_Club.SetCommunityID("1")
        C_Item.EndRefund(0)
        assert(select("#", C_CovenantPreview.GetCovenantInfoForPlayerChoiceResponseID(1)) == 0)
        assert(select("#", C_PvP.GetGlobalPvpScalingInfoForSpecID(62)) == 0)
        "##,
    ),
];

#[test]
fn pvp_talents_go_into_the_free_slots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        A_Admin.SetPvpTalentUiAvailability(true, "")
        for id = 11, 13 do
            A_Admin.SetPvpTalentInfo(id, "Talent " .. id, 1, false, true, 100 + id, id < 13, false, false,
                false, nil, 2, id)
        end
        for slot = 1, 3 do A_Admin.SetPvpTalentSlotInfo(slot, true, 20, { 11, 12, 13 }) end
        local updates = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PLAYER_PVP_TALENT_UPDATE")
        frame:SetScript("OnEvent", function() updates = updates + 1 end)
        -- PTR reads the talents from the second argument.
        local function learn(...)
            if select(4, GetBuildInfo()) == 120107 then return LearnPvpTalents(1, ...) end
            return LearnPvpTalents(...)
        end
        assert(learn(11, 12) == true and updates == 1)
        assert(#C_SpecializationInfo.GetAllSelectedPvpTalentIDs() == 2 and GetNumUnspentPvpTalents() == 2)
        assert(learn(11, 13) == false and updates == 1)
        local id, _, _, selected = GetPvpTalentInfoBySpecialization(1, 2, 12)
        assert(id == 12 and selected == true)
        "##,
    )
    .unwrap();
}

#[test]
fn the_open_quest_and_its_dialog_rows_answer_the_old_queries() {
    let env = WowLuaEnv::new().unwrap();
    let row = |quest_id, quest_level, frequency| GossipQuestRow {
        quest_id,
        quest_level,
        frequency: Some(frequency),
        is_trivial: quest_level < 10,
        ..Default::default()
    };
    {
        let mut sim = env.state().borrow_mut();
        sim.gossip.available_quests = vec![row(11, 5, 1), row(12, 60, 2)];
        sim.gossip.active_quests = vec![row(13, 40, 0)];
    }
    env.exec(
        r##"
        A_Admin.SetQuestAutoLaunched(12, true)
        assert(GetAvailableLevel(1) == 5 and GetAvailableLevel(2) == 60 and GetActiveLevel(1) == 40)
        assert(IsAvailableQuestTrivial(1) == true and IsAvailableQuestTrivial(2) == false)
        "##,
    )
    .unwrap();
    for (quest_id, expected) in [
        (11, "true false false"),
        (12, "false true true"),
        (13, "false false false"),
    ] {
        env.state().borrow_mut().quest_log_entries.readiness.dialog =
            Some((quest_id, QuestDialogPhase::Progress));
        let flags: String = env
            .eval(
                r#"return format("%s %s %s", tostring(QuestIsDaily()), tostring(QuestIsWeekly()),
                    tostring(QuestGetAutoLaunched()))"#,
            )
            .unwrap();
        assert_eq!(flags, expected, "quest {quest_id}");
    }
}

#[test]
fn a_spell_of_the_book_names_its_specialization_and_class() {
    let env = WowLuaEnv::new().unwrap();
    let (specializations, classes, pairs): (i32, i32, i32) = env
        .eval(
            r##"
            local specs, classes = 0, 0
            for slot = 1, 200 do
                local spec, class = IsSpellClassOrSpec(slot, "spell")
                assert(class == nil or class == UnitClass("player"), class)
                if spec then
                    specs = specs + 1
                    assert(class and tContains({ GetSpecsForSpell(slot, "spell") }, spec), spec)
                elseif class then
                    classes = classes + 1
                end
            end
            assert(select("#", IsSpellClassOrSpec("No Such Spell")) == 0)
            assert(select("#", GetSpecializationSpells(99)) == 0)
            local pairs = { GetSpecializationSpells(1) }
            for index = 1, #pairs, 2 do
                assert(C_Spell.DoesSpellExist(pairs[index]) and type(pairs[index + 1]) == "number")
            end
            return specs, classes, #pairs
            "##,
        )
        .unwrap();
    assert!(classes > 0);
    // Forever has no spell rows of its specializations.
    let has_rows = !cfg!(feature = "client-wowforever");
    assert_eq!((specializations > 0, pairs > 0), (has_rows, has_rows));
}

#[test]
fn each_group_answers_from_its_state() {
    let env = WowLuaEnv::new().unwrap();
    let failures: Vec<String> = GROUPS
        .iter()
        .filter_map(|(name, body)| {
            let error = env.exec(body).err()?;
            Some(format!("{name}: {error}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The item is a row of the Forever tables; its ability and loadout tables are empty.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_has_pet_items_but_no_pet_battles() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local name, icon, _, creature, _, _, _, _, _, _, _, display, species =
            C_PetJournal.GetPetInfoByItemID(8485)
        assert(name == "Bombay" and icon == 132599 and creature == 7385)
        assert(display == 5556 and species == 40)
        assert(select("#", C_PetJournal.GetPetInfoByItemID(6948)) == 0)
        assert(C_PetBattles.GetAbilityEffectInfo(119, 1, 1, "points") == nil)
        assert(C_PetBattles.GetAbilityStateModification(119, 1) == 0)
        C_PetJournal.SetPetLoadOutInfo(1, C_PetJournal.GetOwnedPetIDs()[1] or "")
        local petID, _, _, _, locked = C_PetJournal.GetPetLoadOutInfo(1)
        assert(petID == nil and locked)
        assert(C_PetJournal.GetPetTeamAverageLevel() == 0)
        assert(GetBattlefieldTeamInfo(0) == nil and select(2, GetBattlefieldTeamInfo(0)) == 0)
        "##,
    )
    .unwrap();
}

#[test]
fn closing_a_trait_system_ends_its_interaction() {
    const TRAIT_SYSTEM: i32 = 61;
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(TRAIT_SYSTEM);
    env.exec("C_Traits.CloseTraitSystemInteraction()").unwrap();
    assert!(env.state().borrow().active_player_interactions.is_empty());
}

/// The answer to the request comes with the next update.
#[test]
fn a_voice_logout_ends_the_session_later() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        assert(C_VoiceChat.Logout() == Enum.VoiceChatStatusCode.ClientNotLoggedIn)
        assert(select("#", C_VoiceChat.GetProcesses()) == 0)
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("VOICE_CHAT_LOGOUT")
        listener:SetScript("OnEvent", function(_, _, status) HEARD = status end)
        A_Admin.SetVoiceChatLoggedIn(true)
        assert(C_VoiceChat.Logout() == Enum.VoiceChatStatusCode.OperationPending)
        assert(HEARD == nil)
        "##,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r##"
        assert(HEARD == Enum.VoiceChatStatusCode.Success)
        assert(not C_VoiceChat.IsLoggedIn())
        "##,
    )
    .unwrap();
}

/// The amounts are those of the client tables. Only PTR has the third value.
#[test]
fn a_spell_gives_the_changes_of_its_auras() {
    let env = WowLuaEnv::new().unwrap();
    let (spell, amount) = if cfg!(feature = "client-wowforever") {
        (4249, 70)
    } else {
        (23050, 500)
    };
    env.exec(&format!("HEALTH_SPELL, HEALTH = {spell}, {amount}"))
        .unwrap();
    env.exec(
        r##"
        local health, powers, stats = C_Spell.GetAuraStatChanges(HEALTH_SPELL)
        assert(health == HEALTH and next(powers) == nil and stats == nil)
        health, powers, stats = C_Spell.GetAuraStatChanges(1)
        assert(health == 0 and next(powers) == nil and stats == nil)
        "##,
    )
    .unwrap();
    let count: i32 = env
        .eval("return select('#', C_Spell.GetAuraStatChanges(1132))")
        .unwrap();
    assert_eq!(count, if cfg!(feature = "client-ptr") { 3 } else { 2 });
}

/// Two choices of the WoW Hack event: "+10 Maximum Energy", and "+3% Critical Strike Chance, +3% Dodge".
#[cfg(feature = "client-ptr")]
#[test]
fn a_wow_hack_choice_changes_energy_or_crit_and_dodge() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local _, powers = C_Spell.GetAuraStatChanges(1246353)
        assert(#powers == 1 and powers[1].powerType == Enum.PowerType.Energy and powers[1].amount == 10)
        local _, _, stats = C_Spell.GetAuraStatChanges(1296680)
        assert(stats.critPercentChange == 3 and stats.meleeHitChanceTakenChange == 3)
        _, _, stats = C_Spell.GetAuraStatChanges(1132)
        assert(stats.critPercentChange == 10 and stats.maxStatChange == 0)
        "##,
    )
    .unwrap();
}

#[test]
fn an_item_fits_only_the_category_of_its_appearances() {
    let env = WowLuaEnv::new().unwrap();
    let fits: String = env
        .eval(
            r##"
            local source
            for category = 1, 11 do
                for _, look in ipairs(C_TransmogCollection.GetCategoryAppearances(category) or {}) do
                    source = source or C_TransmogCollection.GetAllAppearanceSources(look.visualID)[1]
                end
            end
            local own = C_TransmogCollection.GetCategoryForItem(source)
            local item = C_TransmogCollection.GetSourceItemID(source)
            local valid = C_TransmogCollection.IsCategoryValidForItem
            return tostring(valid(own, item)) .. "," .. tostring(valid(own + 1, item))
            "##,
        )
        .unwrap();
    assert_eq!(fits, "true,false");
}
