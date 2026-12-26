//! Startup-time global functions (UnitPower, GetTime, ACTIONBAR_HOTKEY_FONT_COLOR,
//! social/LFG, presence and return-shape checks).

use super::super::*;

#[test]
fn test_startup_utility_globals_exist() {
    let env = WowLuaEnv::new().unwrap();
    let modeled_error_height = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    env.exec(&format!(
        "local modeledErrorHeight = {modeled_error_height}\n{UTILITY_GLOBALS}"
    ))
    .unwrap();
}

const UTILITY_GLOBALS: &str = r#"
    assert(type(GetText) == 'function' and GetText('ERR_FAKE_TOKEN') == 'ERR_FAKE_TOKEN')
    assert(type(GetGameTime) == 'function')
    local hour, minute = GetGameTime()
    assert(type(hour) == 'number' and hour >= 0 and hour <= 23 and hour % 1 == 0)
    assert(type(minute) == 'number' and minute >= 0 and minute <= 59 and minute % 1 == 0)
    assert(type(IsTrialAccount) == 'function' and IsTrialAccount() == false)
    assert(type(IsRestrictedAccount) == 'function' and IsRestrictedAccount() == false)
    assert(type(GetFileStreamingStatus) == 'function' and GetFileStreamingStatus() == 0)
    assert(type(GetErrorCallstackHeight) == 'function')
    -- FrameScriptDocumentation.lua:189-195 declares a nilable height; the
    -- model leaves it unset until SetErrorCallstackHeight supplies one.
    if modeledErrorHeight then
        assert(GetErrorCallstackHeight() == nil)
        SetErrorCallstackHeight(4)
        assert(GetErrorCallstackHeight() == 4)
        SetErrorCallstackHeight(nil)
        assert(GetErrorCallstackHeight() == nil)
    else
        assert(GetErrorCallstackHeight() == 0)
    end
    assert(type(GetNumArenaOpponentSpecs) == 'function' and GetNumArenaOpponentSpecs() == 0)
    assert(type(Kiosk) == 'table' and type(Kiosk.IsEnabled) == 'function' and Kiosk.IsEnabled() == false)
"#;

#[cfg(feature = "retail-12-0-7")]
const DURATION_OBJECTS_AND_BINDING_LUA: &str = r#"
            local clock = C_DurationUtil.CreateManualClock(5)
            if clock:GetTime() ~= 5 then return "DurationClock.GetTime" end
            clock:SetTime(11)
            if clock:GetTime() ~= 11 then return "DurationManualClock.SetTime" end
            clock:AdvanceTime(2)
            if clock:GetTime() ~= 13 then return "DurationManualClock.AdvanceTime" end
            clock:RewindTime(3)
            if clock:GetTime() ~= 10 then return "DurationManualClock.RewindTime" end
            clock:ResetTime()
            if clock:GetTime() ~= 0 then return "DurationManualClock.ResetTime" end

            -- Unmodeled namespace members are nil, not callable stubs (9522d075d).
            if C_DurationUtil.CreateDurationTextFormattingOptions ~= nil then
                return "DurationTextFormattingOptions factory"
            end
            if C_DurationUtil.CreateDurationTextRawValue ~= nil then
                return "DurationTextRawValue factory"
            end

            local durationObject = C_DurationUtil.CreateDuration()
            if durationObject:GetClock() ~= nil then return "DurationObject.GetClock default" end
            durationObject:SetClock(clock)
            if durationObject:GetClock() ~= clock then return "DurationObject.SetClock" end
            if durationObject:HasExpired() ~= true then return "DurationObject.HasExpired" end
            if durationObject:HasStarted() ~= false then return "DurationObject.HasStarted" end
            if durationObject:IsActive() ~= false then return "DurationObject.IsActive" end

            local binding = C_DurationUtil.CreateDurationTextBinding()
            if binding:GetDuration() ~= nil then return "DurationTextBinding.GetDuration default" end
            if binding:CanFormatText() ~= false then return "DurationTextBinding.CanFormatText" end
            if binding:CanUpdateFontString() ~= false then return "DurationTextBinding.CanUpdateFontString default" end
            if binding:GetExpiredText() ~= nil then return "DurationTextBinding.GetExpiredText default" end
            if binding:GetFontString() ~= nil then return "DurationTextBinding.GetFontString default" end
            if binding:GetFormattedText() ~= "" then return "DurationTextBinding.GetFormattedText unconfigured" end
            if binding:GetTimeModifier() ~= 0 then return "DurationTextBinding.GetTimeModifier default" end
            if binding:GetUpdateInterval() ~= 1 then return "DurationTextBinding.GetUpdateInterval default" end
            if binding:GetZeroDurationText() ~= nil then return "DurationTextBinding.GetZeroDurationText default" end
            if binding:IsEnabled() ~= true then return "DurationTextBinding.IsEnabled default" end

            durationObject:SetTimeFromStart(0, 10)
            binding:SetDuration(durationObject)
            local formatter = C_StringUtil.CreateSecondsFormatter()
            formatter:SetDefaultAbbreviation(Enum.SecondsFormatterAbbreviation.OneLetter)
            formatter:SetStripIntervalWhitespace(Enum.SecondsFormatterIntervalWhitespace.Strip)
            binding:SetFormatter(formatter)
            if binding:GetDuration() ~= durationObject then return "DurationTextBinding.SetDuration" end
            if binding:GetFormattedText() ~= "10s" then return "DurationTextBinding.GetFormattedText" end
            binding:SetExpiredText("expired")
            if binding:GetExpiredText() ~= "expired" then return "DurationTextBinding.SetExpiredText" end
            binding:SetZeroDurationText("zero")
            if binding:GetZeroDurationText() ~= "zero" then return "DurationTextBinding.SetZeroDurationText" end
            binding:SetTimeModifier(1)
            if binding:GetTimeModifier() ~= 1 then return "DurationTextBinding.SetTimeModifier" end
            binding:SetUpdateInterval(0.25)
            if binding:GetUpdateInterval() ~= 0.25 then return "DurationTextBinding.SetUpdateInterval" end
            if binding.SetClock ~= nil or binding.GetClock ~= nil or binding.IsActive ~= nil then
                return "DurationTextBinding undeclared clock or active methods"
            end

            binding:Disable()
            if binding:IsEnabled() ~= false then return "DurationTextBinding.Disable" end
            binding:Enable()
            if binding:IsEnabled() ~= true then return "DurationTextBinding.Enable" end
            binding:SetEnabled(false)
            if binding:IsEnabled() ~= false then return "DurationTextBinding.SetEnabled false" end
            binding:SetEnabled(true)
            if binding:IsEnabled() ~= true then return "DurationTextBinding.SetEnabled true" end
            if binding:HasSecretValues() ~= false then return "DurationTextBinding.HasSecretValues" end

            local owner = CreateFrame("Frame")
            local fontString = owner:CreateFontString()
            binding:SetFontString(fontString)
            if binding:GetFontString() ~= fontString then return "DurationTextBinding.SetFontString" end
            if binding:CanUpdateFontString() ~= true then return "DurationTextBinding.CanUpdateFontString" end
            durationObject:SetTimeFromStart(0, 7)
            binding:UpdateFontString()
            if fontString:GetText() ~= "7s" then return "DurationTextBinding.UpdateFontString" end

            binding:SetDuration(durationObject)
            if binding:GetDuration() ~= durationObject then return "DurationTextBinding duration object" end
            if type(binding.SetToDefaults) ~= "function" then return "DurationTextBinding.SetToDefaults method" end
            binding:SetToDefaults()
            if binding:IsEnabled() ~= true then return "DurationTextBinding.SetToDefaults enabled" end
            if binding:GetExpiredText() ~= nil or binding:GetZeroDurationText() ~= nil then
                return "DurationTextBinding.SetToDefaults text"
            end
            return "ok"
"#;

#[cfg(feature = "retail-12-0-7")]
#[test]
fn test_patch_12_0_7_duration_objects_and_text_binding() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env.eval(DURATION_OBJECTS_AND_BINDING_LUA).unwrap();
    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_duration_binding_reference_lifetime_and_identity() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            local first = C_DurationUtil.CreateDurationTextBinding()
            local second = C_DurationUtil.CreateDurationTextBinding()
            if type(first) ~= "userdata" then return "type" end
            if first == second then return "distinct" end
            if type(first.SetDuration) ~= "function" then return "method" end

            local duration = C_DurationUtil.CreateDuration()
            duration:SetTimeFromStart(0, 17)
            first:SetDuration(duration)
            local retained = { first }
            first = nil
            collectgarbage("collect")
            if retained[1]:GetDuration() ~= duration then return "retained" end
            if retained[1] ~= retained[1] then return "identity" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-0-7")]
#[test]
fn test_patch_12_0_7_safe_global_bridges() {
    let env = WowLuaEnv::new().unwrap();
    let retail_12_1_5 = cfg!(feature = "retail-12-1-5");
    let ping_check = if retail_12_1_5 {
        r#"
        assert(C_PingSecure == nil)
        assert(__secureenv.C_PingSecure.ClearPendingPingOffScreenCallback == nil)
        __secureenv.C_PingSecure.SetPendingPingOffScreenCallback(function() return "ping" end)
        assert(type(GetSecurePendingPingOffScreenCallback()) == "function")
        "#
    } else {
        r#"
        C_PingSecure.SetPendingPingOffScreenCallback(function() return "ping" end)
        assert(type(GetSecurePendingPingOffScreenCallback()) == "function")
        C_PingSecure.ClearPendingPingOffScreenCallback()
        assert(GetSecurePendingPingOffScreenCallback() == nil)
        "#
    };
    env.exec(ping_check).unwrap();
    supply_bridge_inputs(&env);
    let result: String = env.eval(SAFE_GLOBAL_BRIDGES).unwrap();
    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-0-7")]
fn supply_bridge_inputs(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.known_shipped_asset_ids.insert(136243);
    state.encounter_events.insert(
        1,
        crate::c_api::c_encounter_events::EncounterEvent {
            enabled: true,
            spell_id: 19750,
            icon_file_id: 135907,
            severity: 0,
            icons: 0,
        },
    );
}

#[cfg(feature = "retail-12-0-7")]
const SAFE_GLOBAL_BRIDGES: &str = r#"
            local initialBNetFriends = C_BattleNet.GetNumFriends()
            if select('#', C_BattleNet.InviteFriend(64217)) ~= 0 then return "bnet-invite-arity" end
            C_BattleNet.InviteFriend(64217)
            if C_BattleNet.GetNumFriends() ~= initialBNetFriends then return "bnet-fabricated-friend" end
            if type(C_Container.CalculateTotalNumberOfFreeBagSlots()) ~= "number" then return "container-free" end
            if C_DelvesUI.GetDelveEntranceTitleString(1) ~= nil then return "delve-title" end
            if type(C_DelvesUI.GetWorldTierDifficultyForActivePlayer()) ~= "number" then return "delve-world-tier" end
            if rawget(C_EncounterTimeline, "AddScriptEvent") then
                local id = C_EncounterTimeline.AddScriptEvent({spellID=19750, iconFileID=135907, duration=10, severity=0})
                local color = C_EncounterTimeline.GetEventColor(id)
                local r, g, b, a = color:GetRGBA()
                if r ~= 1 or g ~= 1 or b ~= 1 or a ~= 1 then return "modeled-event-color" end
                if C_EncounterTimeline.GetEventColor(id + 1) ~= nil then return "unknown-event-color" end
            else
                local r, g, b, a = C_EncounterTimeline.GetEventColor(1)
                if r ~= 1 or g ~= 1 or b ~= 1 or a ~= 1 then return "event-color" end
                C_EncounterEvents.SetEventColor(1, { r = 0.2, g = 0.4, b = 0.6, a = 0.8 })
                r, g, b, a = C_EncounterTimeline.GetEventColor(1)
                if r ~= 0.2 or g ~= 0.4 or b ~= 0.6 or a ~= 0.8 then return "event-color-state" end
                C_EncounterEvents.SetEventColor(1, nil)
                r, g, b, a = C_EncounterTimeline.GetEventColor(1)
                if r ~= 1 or g ~= 1 or b ~= 1 or a ~= 1 then return "event-color-cleared" end
            end
            if C_HousingCatalog.GetCatalogCategoryAndSubcategoryNames(1) ~= nil then return "housing-catalog" end
            if C_HousingCustomizeMode.RoomConnectionSupportsDoorType(1, 1) ~= false then return "housing-door" end
            if C_HousingLayout.CanSetViewedFloor(1) ~= false then return "housing-floor" end
            if type(C_MerchantFrame.GetMerchantCurrencies()) ~= "table" then return "merchant-currencies" end
            local readyFrame = CreateFrame("Frame")
            readyFrame.events = {}
            readyFrame:RegisterEvent("READY_CHECK")
            readyFrame:RegisterEvent("READY_CHECK_CONFIRM")
            readyFrame:RegisterEvent("READY_CHECK_FINISHED")
            readyFrame:SetScript("OnEvent", function(self, event, ...)
                table.insert(self.events, { event, ... })
            end)
            if GetReadyCheckStatus("player") ~= nil then return "ready-initial-status" end
            C_PartyInfo.DoReadyCheck()
            if readyFrame.events[1] == nil or readyFrame.events[1][1] ~= "READY_CHECK" then return "ready-start-event" end
            if GetReadyCheckStatus("player") ~= "waiting" then return "ready-waiting-status" end
            if GetReadyCheckTimeLeft() <= 0 then return "ready-time-left" end
            C_PartyInfo.ConfirmReadyCheck(true)
            if readyFrame.events[2][1] ~= "READY_CHECK_CONFIRM" then return "ready-confirm-event" end
            if readyFrame.events[2][2] ~= "player" or readyFrame.events[2][3] ~= true then return "ready-confirm-args" end
            if readyFrame.events[3][1] ~= "READY_CHECK_FINISHED" then return "ready-finished-event" end
            if GetReadyCheckStatus("player") ~= "ready" then return "ready-confirmed-status" end
            if GetReadyCheckTimeLeft() ~= 0 then return "ready-finished-time" end
            C_PartyInfo.DoReadyCheck()
            C_PartyInfo.ConfirmReadyCheck(false)
            if GetReadyCheckStatus("player") ~= "notready" then return "ready-declined-status" end
            C_PartyInfo.DemoteAssistant("player")
            if C_PartyInfo.IsGUIDInGroup(UnitGUID("player")) ~= false then return "party-guid-solo" end
            InviteToGroup("Anduin")
            if C_PartyInfo.IsGUIDInGroup(UnitGUID("player")) ~= true then return "party-guid-player" end
            if C_PartyInfo.IsGUIDInGroup(UnitGUID("party1")) ~= true then return "party-guid-member" end
            if C_PartyInfo.IsGUIDInGroup("Player-9-UNKNOWN") ~= false then return "party-guid-unknown" end
            C_PartyInfo.SetEveryoneIsAssistant(true)
            if IsEveryoneAssistant() ~= true then return "party-everyone-assistant" end
            C_PartyInfo.DemoteAssistant("player")
            if IsEveryoneAssistant() ~= true or UnitIsGroupAssistant("player") ~= false then return "party-demote-assistant" end
            C_PartyInfo.PromoteToAssistant("party1")
            if UnitIsGroupAssistant("party1") ~= true or UnitIsGroupAssistant("player") ~= false then return "party-promote-assistant" end
            C_PartyInfo.PromoteToLeader("party1")
            if IsGroupLeader() ~= false or UnitIsGroupLeader("party1") ~= true then return "party-promote-leader" end
            C_PartyInfo.PromoteToLeader("player")
            if IsGroupLeader() ~= true then return "party-promote-player-leader" end
            local beforeUninvite = GetNumGroupMembers()
            C_PartyInfo.UninviteUnit("party1")
            if GetNumGroupMembers() ~= beforeUninvite - 1 then return "party-uninvite" end
            if type(C_QuestHub.GetDragonridingRacesForAreaPOI(1)) ~= "table" then return "dragonraces" end
            if C_UIFileAsset.GetFileID(123) ~= 123 then return "file-id-number" end
            if C_UIFileAsset.GetFileID("Interface\\Icons\\Trade_Engineering.blp") ~= 136243 then return "file-id-known-path" end
            if C_UIFileAsset.GetFileID("Interface/Unknown") ~= nil then return "file-id-unknown-path" end
            if C_UIFileAsset.IsKnownFile("Interface/Icons/Trade_Engineering.blp") ~= true then return "file-known-path" end
            if C_UIFileAsset.IsKnownFile("Interface/Unknown") ~= false then return "file-known-unknown" end
            if C_UIFileAsset.IsLooseFile("Interface/Unknown") ~= false then return "file-loose" end
            if GetEventCPUUsage() ~= 0 then return "event-cpu" end
            if GetFunctionCPUUsage(function() end) ~= 0 then return "function-cpu" end
            if GetScriptCPUUsage(CreateFrame("Frame"), "OnShow") ~= 0 then return "script-cpu" end
            local buttonCallback = function() return "button" end
            SetSecurePendingButtonCallback(buttonCallback)
            if GetSecurePendingButtonCallback() ~= buttonCallback then return "button-callback" end
            local pingGlobalCallback = function() return "ping-global" end
            SetSecurePendingPingOffScreenCallback(pingGlobalCallback)
            if GetSecurePendingPingOffScreenCallback() ~= pingGlobalCallback then return "ping-global-callback" end
            local toggleCallback = function() return "toggle" end
            SetSecurePendingToggleRunCallback(toggleCallback)
            if GetSecurePendingToggleRunCallback() ~= toggleCallback then return "toggle-callback" end
            return "ok"
"#;

#[cfg(feature = "retail-12-0-5")]
#[test]
fn test_patch_12_0_7_removal_and_event_surface() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            local retained = {
                "BNInviteFriend",
                "C_ClickBindings.GetStringFromModifiers",
                "C_ClickBindings.MakeModifiers",
                "C_Spell.GetMawPowerBorderAtlasBySpellID",
                "ConfirmReadyCheck",
                "DemoteAssistant",
                "DoReadyCheck",
                "GetMerchantCurrencies",
                "IsGUIDInGroup",
                "PromoteToAssistant",
                "PromoteToLeader",
                "SetEveryoneIsAssistant",
                "UninviteUnit",
                "GetAutoCompletePresenceID",
                "GetAutoCompleteResults",
                "GetAutoCompleteRealms",
                "IsRecognizedName",
            }
            local removalTypes = {}
            for _, name in ipairs(retained) do
                local namespaceName, methodName = string.match(name, "^([^.]+)%.(.+)$")
                local value
                if namespaceName then
                    value = rawget(_G[namespaceName], methodName)
                else
                    value = rawget(_G, name)
                end
                table.insert(removalTypes, name .. "=" .. type(value))
            end

            local events = {
                "ENCOUNTER_TIMELINE_EVENT_COLOR_CHANGED",
                "URL_TEXTURE_REQUEST_RESULT",
                "CHAT_MSG_COMBAT_FACTION_CHANGE",
                "CHAT_MSG_COMBAT_HONOR_GAIN",
                "CHAT_MSG_COMBAT_MISC_INFO",
                "CHAT_MSG_COMBAT_XP_GAIN",
                "CHAT_MSG_CURRENCY",
                "CHAT_MSG_FILTERED",
                "CHAT_MSG_LOOT",
                "CHAT_MSG_MONEY",
                "CHAT_MSG_RESTRICTED",
                "CLUB_MEMBER_ADDED",
                "CLUB_MEMBER_PRESENCE_UPDATED",
                "CLUB_MEMBER_REMOVED",
                "CLUB_MEMBER_ROLE_UPDATED",
                "CLUB_MEMBER_UPDATED",
                "ENCOUNTER_END",
            }
            local frame = CreateFrame("Frame")
            for _, event in ipairs(events) do
                local ok = pcall(frame.RegisterEvent, frame, event)
                if not ok then return "event:" .. event end
            end
            return table.concat(removalTypes, ",")
            "#,
        )
        .unwrap();

    #[cfg(not(feature = "retail-12-0-7"))]
    assert_eq!(
        result,
        "BNInviteFriend=nil,C_ClickBindings.GetStringFromModifiers=function,C_ClickBindings.MakeModifiers=function,C_Spell.GetMawPowerBorderAtlasBySpellID=function,ConfirmReadyCheck=nil,DemoteAssistant=nil,DoReadyCheck=nil,GetMerchantCurrencies=nil,IsGUIDInGroup=nil,PromoteToAssistant=nil,PromoteToLeader=nil,SetEveryoneIsAssistant=nil,UninviteUnit=function,GetAutoCompletePresenceID=nil,GetAutoCompleteResults=function,GetAutoCompleteRealms=function,IsRecognizedName=nil"
    );
    #[cfg(feature = "retail-12-0-7")]
    assert_eq!(
        result,
        "BNInviteFriend=nil,C_ClickBindings.GetStringFromModifiers=nil,C_ClickBindings.MakeModifiers=nil,C_Spell.GetMawPowerBorderAtlasBySpellID=nil,ConfirmReadyCheck=nil,DemoteAssistant=nil,DoReadyCheck=nil,GetMerchantCurrencies=nil,IsGUIDInGroup=nil,PromoteToAssistant=nil,PromoteToLeader=nil,SetEveryoneIsAssistant=nil,UninviteUnit=nil,GetAutoCompletePresenceID=nil,GetAutoCompleteResults=nil,GetAutoCompleteRealms=nil,IsRecognizedName=nil"
    );
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn test_patch_12_0_7_widget_compatibility_surface() {
    let env = WowLuaEnv::new().unwrap();
    #[cfg(not(feature = "retail-12-0-7"))]
    env.exec("MinimapExpectedType = 'function'").unwrap();
    #[cfg(feature = "retail-12-0-7")]
    env.exec("MinimapExpectedType = 'nil'").unwrap();
    let result: String = env
        .eval(
            r#"
            local minimap = CreateFrame("Minimap")
            local minimapMethods = {
                "SetBlipTexture",
                "SetCorpsePOIArrowTexture",
                "SetIconTexture",
                "SetPOIArrowTexture",
                "SetPlayerTexture",
                "SetStaticPOIArrowTexture",
            }
            for _, method in ipairs(minimapMethods) do
                if type(minimap[method]) ~= MinimapExpectedType then return "Minimap:" .. method end
            end

            local button = CreateFrame("Button")
            for _, method in ipairs({"GetButtonState", "IsEnabled", "SetButtonState", "SetEnabled"}) do
                if type(button[method]) ~= "function" then return "Button:" .. method end
            end

            local scroll = CreateFrame("ScrollFrame")
            for _, method in ipairs({
                "GetHorizontalScroll", "GetVerticalScroll",
                "SetHorizontalScroll", "SetVerticalScroll",
            }) do
                if type(scroll[method]) ~= "function" then return "ScrollFrame:" .. method end
            end

            local editBox = CreateFrame("EditBox")
            local owner = CreateFrame("Frame")
            local fontString = owner:CreateFontString()
            local messageFrame = CreateFrame("MessageFrame")
            local simpleHTML = CreateFrame("SimpleHTML")
            local font = CreateFont("Patch1207Font")
            for name, object in pairs({
                EditBox = editBox,
                Font = font,
                FontString = fontString,
                MessageFrame = messageFrame,
                SimpleHTML = simpleHTML,
            }) do
                if type(object.SetFont) ~= "function" then return name .. ":SetFont" end
            end

            local scene = CreateFrame("ModelScene")
            local actor = scene:CreateActor("patch-12-0-7")
            if actor:GetModelUnitGUID() ~= "" then
                return "ModelSceneActorBase:GetModelUnitGUID unbound default"
            end
            if select('#', actor:GetModelUnitGUID()) ~= 1 then
                return "ModelSceneActorBase:GetModelUnitGUID arity"
            end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_cvars_and_enums_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (screen_narration, discord_enabled, ping_target, group_buff, raid_warning, tiered_lairs): (
        String,
        String,
        String,
        String,
        String,
        String,
    ) = env
        .eval(
            r#"
            return type(GetCVar("accessibilityScreenNarrationEnabled")),
                type(GetCVar("discordClientEnabled")),
                type(GetCVar("pingTarget")),
                type(Enum.CooldownViewerCategory.GroupBuff),
                type(Enum.EditModeSystem.RaidWarning),
                type(Enum.TieredEntranceType.Lairs)
            "#,
        )
        .unwrap();

    assert_eq!(screen_narration, "string");
    assert_eq!(discord_enabled, "string");
    assert_eq!(ping_target, "string");
    assert_eq!(group_buff, "number");
    assert_eq!(raid_warning, "number");
    assert_eq!(tiered_lairs, "number");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_strict_removed_symbols_are_hidden() {
    let env = WowLuaEnv::new().unwrap();
    crate::ptr::compat_bootstrap::apply_post_load(&env);
    let result: String = env
        .eval(
            r#"
            if type(C_DyeColor) == "table" and C_DyeColor.GetDyeColorForItemLocation ~= nil then return "dye-location" end
            if type(C_DyeColor) == "table" and C_DyeColor.GetDyeColorForItem ~= nil then return "dye-item" end
            if type(C_Housing) == "table" and C_Housing.IsInsideOwnHouse ~= nil then return "housing-own" end
            if type(C_Ping) == "table" and C_Ping.GetContextualPingTypeForUnit ~= nil then return "ping-context" end
            if type(C_RecruitAFriend) == "table" and C_RecruitAFriend.IsEnabled ~= nil then return "raf-enabled" end
            if type(C_SuperTrack) == "table" and C_SuperTrack.GetNextWaypointForMap ~= nil then return "supertrack-waypoint" end
            if type(C_UnitAuras) == "table" and C_UnitAuras.TriggerPrivateAuraShowDispelType ~= nil then return "private-aura-dispel" end
            if GetInventorySlotInfo ~= nil then return "inventory-global" end
            if Enum.EditModeUnitFrameSetting.IconSize ~= nil then return "editmode-iconsize" end
            if GetCVar("lastLockedDelvesCompanionAbilities") ~= nil then return "delves-cvar" end
            if GetCVar("SlugSupersampling") ~= nil then return "slug-cvar" end
            local frame = CreateFrame("Frame")
            if pcall(function() frame:RegisterEvent("BATTLETAG_INVITE_SHOW") end) then return "battletag-event" end
            if pcall(function() frame:RegisterUnitEvent("BATTLETAG_INVITE_SHOW", "player") end) then return "battletag-unit-event" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_removed_namespace_keys_accept_blizzard_fallback_assignments() {
    let env = WowLuaEnv::new().unwrap();
    crate::ptr::compat_bootstrap::apply_post_load(&env);
    // Mirrors Blizzard_Deprecated/Mainline/Deprecated_12_1_0.lua assignments.
    let result: String = env
        .eval(
            r#"
            local function wrapper() return "wrapped" end
            C_DyeColor.GetDyeColorForItem = wrapper
            C_Housing.IsInsideOwnHouse = C_Housing.IsInsideOwnedHouse
            C_SuperTrack.GetNextWaypointForMap = C_Navigation.GetNextWaypointForMap
            if C_DyeColor.GetDyeColorForItem ~= wrapper then return "dye-item" end
            if C_Housing.IsInsideOwnHouse ~= C_Housing.IsInsideOwnedHouse then return "housing-own" end
            if C_SuperTrack.GetNextWaypointForMap ~= C_Navigation.GetNextWaypointForMap then
                return "supertrack-waypoint"
            end
            if C_DyeColor.GetDyeColorForItemLocation ~= nil then return "dye-location" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-1-0")]
const DISCORD_STATE_SURFACE: &str = r#"
    A_Admin.SetDiscordServers({ { name = "Sim Server", channels = { { name = "raid-chat" } } } })
    A_Admin.SetDiscordUser("discord-user-1", "Sim User")
    C_Discord.Authorize()
    C_Discord.GuildLink(1, 1)
    C_Discord.RefreshAuth()
    C_Discord.SetGuildSetting(1, true)
    C_Discord.UpdateDiscordServers()
    C_Discord.UpdateGuildLobby()
    local linkable = C_Discord.GetServerLinkableChannels(1)
    if C_Discord.GetDiscordUserID() ~= "discord-user-1" then return "user-id" end
    if C_Discord.GetDisplayNameType() ~= 2 then return "display-type" end
    local linked, channel, server = C_Discord.GetGuildLinkStatus()
    if not linked or channel ~= "raid-chat" or server ~= "Sim Server" then return "guild-status" end
    if C_Discord.GetNumDiscordServers() ~= 1 then return "servers" end
    if C_Discord.GetServerName(1) ~= "Sim Server" then return "server-name" end
    if C_Discord.GetNumDiscordChannels(1) ~= 1 then return "channels" end
    if C_Discord.GetDiscordChannelName(1, 1) ~= "raid-chat" then return "channel-name" end
    if linkable[1] ~= "raid-chat" then return "linkable" end
    if C_Discord.IsUserOAuthed() ~= true then return "oauth" end
    if C_Discord.IsGuildChannelLinked() ~= true then return "linked" end
    if C_Discord.IsGuildSettingSet(1) ~= true then return "setting" end
    C_Discord.GuildUnlink()
    if C_Discord.IsGuildChannelLinked() ~= false then return "unlinked" end
    return "ok"
"#;

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_discord_state_surface() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().discord.display_name_type = 2;
    let result: String = env.eval(DISCORD_STATE_SURFACE).unwrap();
    assert_eq!(result, "ok");
    let state = env.state().borrow();
    assert!(state.discord.oauth_authorized);
    assert!(state.discord.auth_refresh_requested);
    assert!(state.discord.server_update_requested);
    assert!(state.discord.guild_lobby_update_requested);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_battle_net_presence_state() {
    let env = WowLuaEnv::new().unwrap();

    let result: String = env
        .eval(
            r#"
            C_BattleNet.SetAppearOffline(true)
            if C_BattleNet.BNCheckTitleFriendInviteToUnit("player") ~= false then return "invite-check" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
    assert!(env.state().borrow().bnet_appear_offline);

    env.exec("C_BattleNet.SetAppearOffline(false)").unwrap();
    assert!(!env.state().borrow().bnet_appear_offline);
}

#[cfg(feature = "housing-blueprints")]
#[test]
fn test_patch_12_1_housing_inside_owned_state_and_reset() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.housing.inside_owned_house = true;
        state.housing.inside_owned_plot = false;
        state.housing.tracked_house_guid = Some("wow-ui-sim-house".to_string());
        state.housing.current_level = 3;
        state.housing.current_favor = 250;
        state.housing.next_threshold = 500;
        state.housing.max_level = 5;
        state.housing.level_thresholds = vec![0, 100, 500];
    }

    let before: (bool, bool, bool) = env
        .eval(
            r#"
            return C_Housing.IsInsideOwnedHouseOrPlot(),
                C_Housing.IsInsideOwnedHouse(),
                C_Housing.IsInsideOwnedPlot()
            "#,
        )
        .unwrap();

    assert_eq!(before, (true, true, false));

    env.exec("C_Housing.ResetHouse()").unwrap();

    let after: (bool, bool, bool) = env
        .eval(
            r#"
            return C_Housing.IsInsideOwnedHouseOrPlot(),
                C_Housing.IsInsideOwnedHouse(),
                C_Housing.IsInsideOwnedPlot()
            "#,
        )
        .unwrap();
    let state = env.state().borrow();

    assert_eq!(after, (false, false, false));
    assert_eq!(state.housing.tracked_house_guid, None);
    assert_eq!(state.housing.current_level, 0);
    assert_eq!(state.housing.current_favor, 0);
    assert_eq!(state.housing.next_threshold, 0);
    assert_eq!(state.housing.max_level, 0);
    assert!(state.housing.level_thresholds.is_empty());
}

#[cfg(feature = "housing-blueprints")]
#[test]
fn test_patch_12_1_housing_blueprint_availability_state() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.housing.blueprint_export_availability = 1;
        state.housing.blueprint_feature_availability = 2;
        state.housing.blueprint_import_availability = 3;
    }

    let result: String = env
        .eval(
            r#"
            if C_HousingBlueprint.GetExportAvailability() ~= 1 then return "export" end
            if C_HousingBlueprint.GetFeatureAvailability() ~= 2 then return "feature" end
            if C_HousingBlueprint.GetImportAvailability() ~= 3 then return "import" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(feature = "housing-blueprints")]
#[test]
fn test_patch_12_1_housing_blueprint_best_effort_state() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.housing.inside_owned_house = true;
    }

    let result: (bool, bool, String, i64) = env
        .eval(
            r#"
            local code = C_HousingBlueprint.ExportBlueprint("front-room")
            C_HousingBlueprint.ImportBlueprint(code)
            local link = C_HousingBlueprint.GetBlueprintHyperlink(code)
            return C_HousingBlueprint.CanImportTypeFromCurrentLocation(1),
                C_HousingBlueprint.IsShareCodeValid(code),
                link,
                C_HousingBlueprint.GetBlueprintTypeForCode(code)
            "#,
        )
        .unwrap();

    assert_eq!(result.0, true);
    assert_eq!(result.1, true);
    assert_eq!(
        result.2,
        "|Hhousingblueprint:wow-ui-sim:blueprint:front-room|h[Housing Blueprint]|h"
    );
    assert_eq!(result.3, 1);

    let state = env.state().borrow();
    assert_eq!(
        state.housing.last_exported_blueprint_id.as_deref(),
        Some("front-room")
    );
    assert_eq!(
        state.housing.last_imported_blueprint_code.as_deref(),
        Some("wow-ui-sim:blueprint:front-room")
    );
}

#[cfg(feature = "housing-blueprints")]
#[test]
fn test_patch_12_1_housing_editor_decor_layout_state() {
    let env = WowLuaEnv::new().unwrap();
    seed_housing_editor_decor_layout(&env);
    let result: String = env.eval(HOUSING_EDITOR_DECOR_LAYOUT_SCRIPT).unwrap();
    assert_eq!(result, "ok");
    #[cfg(feature = "retail-12-1-0")]
    assert_both_placement_budgets(&env);
}

#[cfg(feature = "housing-blueprints")]
fn seed_housing_editor_decor_layout(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.housing.house_editor_player_type = Some(7);
    state.housing.selected_decor_pet_guid = Some("pet-1".to_string());
    state.housing.selected_decor_pet_name = Some("Biscuit".to_string());
    state.housing.rooms_with_decor.push(11);
    state
        .housing
        .decor_pet_names
        .insert("decor-1".to_string(), "Biscuit".to_string());
    state.housing.pet_attachable_decor_ids.push(1001);
    state.housing.max_indoor_placement_budget = Some(100);
    state.housing.max_outdoor_placement_budget = Some(50);
    state.housing.spent_indoor_placement_budget = Some(20);
    state.housing.spent_outdoor_placement_budget = Some(5);
    state.housing.max_pet_placement_budget = Some(3);
    state.housing.spent_pet_placement_budget = Some(1);
    state.housing.base_room_floors.insert(11, 2);
    state.housing.room_player_is_in = Some(11);
    state.housing.selected_blueprint_floorplan = Some(42);
}

#[cfg(feature = "housing-blueprints")]
const HOUSING_EDITOR_DECOR_LAYOUT_SCRIPT: &str = r#"
            local petInfo = C_HousingCustomizeMode.GetSelectedDecorPetInfo()
            if C_HouseEditor.GetActiveHouseEditorMode() ~= Enum.HouseEditorMode.None then return "editor-mode" end
            if C_HouseEditor.GetHouseEditorPlayerType() ~= 7 then return "editor-type" end
            if petInfo.petGUID ~= "pet-1" or petInfo.petName ~= "Biscuit" then return "pet-info" end
            if C_HousingDecor.AnyDecorPlacedInRoom(11) ~= true then return "room-decor" end
            if C_HousingDecor.GetDecorAssignedPetName("decor-1") ~= "Biscuit" then return "pet-name" end
            if C_HousingDecor.GetDecorCanAttachPet(1001) ~= true then return "can-attach" end
            if C_HousingDecor.GetMaxPetPlacementBudget() ~= 3 then return "max-pets" end
            if C_HousingDecor.GetSpentPetPlacementBudget() ~= 1 then return "spent-pets" end
            if C_HousingLayout.GetBaseRoomFloor(11) ~= 2 then return "base-floor" end
            if C_HousingLayout.GetRoomPlayerIsIn() ~= 11 then return "player-room" end
            if C_HousingLayout.GetSelectedBlueprintFloorplan() ~= 42 then return "floorplan" end
            if C_HousingLayout.HasSelectedBlueprintFloorplan() ~= true then return "has-floorplan" end
            return "ok"
            "#;

/// Retail-only: neither profile's API docs declare the GetBoth* pair.
#[cfg(feature = "retail-12-1-0")]
fn assert_both_placement_budgets(env: &WowLuaEnv) {
    let result: String = env
        .eval(
            r#"
            local maxIndoor, maxOutdoor = C_HousingDecor.GetBothMaxPlacementBudgets()
            local spentIndoor, spentOutdoor = C_HousingDecor.GetBothSpentPlacementBudgets()
            if maxIndoor ~= 100 or maxOutdoor ~= 50 then return "max-budgets" end
            if spentIndoor ~= 20 or spentOutdoor ~= 5 then return "spent-budgets" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
fn assert_patch_12_1_safe_global_bridge(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env.eval(script).unwrap();
    assert_eq!(result, "ok");
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_cvar_aura_duration_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if C_CVar.AreCVarsLoaded() ~= true then return "cvars" end
            if AuraUtil.IsValidFilterString("HELPFUL|PLAYER") ~= true then return "aura-filter-valid" end
            if AuraUtil.IsValidFilterString("UNKNOWN") ~= false then return "aura-filter-invalid" end
            if type(AuraUtil.GetUnitAuras("player", "HELPFUL")) ~= "table" then return "aura-unit-auras" end
            local durationBinding = C_DurationUtil.CreateDurationTextBinding(5)
            if type(durationBinding.ClearTextColorCurve) ~= "function" then return "duration-color-clear" end
            if type(durationBinding.GetFormattedTextColor) ~= "function" then return "duration-color-formatted" end
            if type(durationBinding.GetTextColorCurve) ~= "function" then return "duration-color-get" end
            if type(durationBinding.SetTextColorCurve) ~= "function" then return "duration-color-set" end
            local curve = { r = 1 }
            durationBinding:SetTextColorCurve(curve)
            if durationBinding:GetTextColorCurve() ~= curve then return "duration-color-curve" end
            local r, g, b, a = durationBinding:GetFormattedTextColor()
            if r ~= 1 or g ~= 1 or b ~= 1 or a ~= 1 then return "duration-color-rgba" end
            durationBinding:ClearTextColorCurve()
            if durationBinding:GetTextColorCurve() ~= nil then return "duration-color-cleared" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_misc_global_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if type(C_CombatAudioAlert.SpeakText) ~= "function" then return "combat-audio" end
            if #C_CooldownViewer.GetGroupBuffItems() ~= 0 then return "cooldown-group-buffs" end
            if #C_DyeColor.GetDyeColorsForItem(1) ~= 0 then return "dye-item" end
            if #C_DyeColor.GetDyeColorsForItemLocation({}) ~= 0 then return "dye-location" end
            if type(C_DelvesUI.GetFlavorNodeForCompanion(1)) ~= "number" then return "delve-flavor-node" end
            if type(C_DelvesUI.GetFlavorNodeNameForCompanion(1)) ~= "string" then return "delve-flavor-name" end
            if C_GuildInfo.IsDiscordStreamSeparate() ~= false then return "guild-discord" end
            if C_Sound.PlaySoundWithOptions({ soundKitID = 1, volumeOverride = 0.5 }) ~= nil then return "sound" end
            if C_Navigation.GetNextWaypointForMap(1) ~= nil then return "navigation" end
            if type(C_Ping.SendMacroPing({ type = Enum.PingSubjectType.ActionReady })) ~= "number" then return "ping-macro" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_pet_and_delve_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            local _, _, _, _, _, _, _, _, _, _, _, speciesID = C_PetJournal.GetPetInfoByIndex(1)
            if speciesID then
                local petInfo = C_PetJournal.GetPetInfoTableBySpeciesID(speciesID)
                if type(petInfo) ~= "table" or petInfo.speciesID ~= speciesID then return "pet-table" end
                if petInfo.canAttachToDecor ~= false or petInfo.creatureModelScale ~= 1 then return "pet-12-1-fields" end
            end
            local delveTierInfo = C_DelvesUI.GetActiveDelveTier()
            if type(delveTierInfo) == "table" then
                if delveTierInfo.overrideTooltipSpellID ~= 0 then return "delve-override-tooltip" end
                if delveTierInfo.queueAsLFG ~= false then return "delve-queue-as-lfg" end
            end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_lfg_pvp_encounter_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            local lfgInfo = C_LFGList.GetSearchResultInfo(7)
            if type(lfgInfo) == "table" and lfgInfo.censored ~= false then return "lfg-censored-field" end
            if C_PvP.CanSurrenderArena() ~= false then return "pvp" end
            if C_EncounterJournal.GetBaseDifficultyID(233) ~= 16 then return "ej-base-difficulty-raid-233" end
            if C_EncounterJournal.GetBaseDifficultyID(250) ~= 17 then return "ej-base-difficulty-raid-250" end
            if C_EncounterJournal.GetBaseDifficultyID(63) ~= 63 then return "ej-base-difficulty-identity" end
            EJ_SelectInstance(63)
            A_Admin.SetEncounterJournalDifficultyMask(63, 3)
            if C_EncounterJournal.InstanceHasDifficultyID(1) ~= true then return "ej-instance-difficulty-dungeon" end
            if C_EncounterJournal.InstanceHasDifficultyID(2) ~= true then return "ej-instance-difficulty-dungeon-heroic" end
            if C_EncounterJournal.InstanceHasDifficultyID(14) ~= false then return "ej-instance-difficulty-dungeon-raid" end
            if EJ_IsValidInstanceDifficulty(2) ~= true then return "ej-valid-instance-difficulty-dungeon" end
            if EJ_IsValidInstanceDifficulty(14) ~= false then return "ej-invalid-instance-difficulty-dungeon" end
            if C_QuestHub.IsAreaPOICurrentlyRelatedToHub(1, 2) ~= false then return "quest-hub" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_recruit_friend_and_social_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if C_RecruitAFriend.IsSystemEnabled() ~= false then return "raf-enabled" end
            if C_RecruitAFriend.IsSystemSupported() ~= false then return "raf-supported" end
            local canSummon, summonReason = C_RecruitAFriend.CanSummonFriend("player")
            if canSummon ~= false or summonReason ~= nil then return "raf-summon" end
            if select('#', C_Roleset.ApplyRolesetFilters({}, {})) ~= 0 then return "roleset" end
            if C_SocialQueue.IsSystemEnabled() ~= false then return "social-queue-enabled" end
            if C_SocialQueue.IsSystemSupported() ~= false then return "social-queue-supported" end
            if C_FriendList.IsLegacyFriendSystemEnabled() ~= false then return "legacy-friends" end
            if C_SocialRestrictions.IsFriendsDisabled() ~= false then return "friends-disabled" end
            if C_SocialUI.IsSystemEnabled() ~= false then return "social-ui" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_discord_state_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if C_Discord.IsEnabled() ~= false then return "discord-enabled" end
            SetCVar("discordClientEnabled", "1")
            if C_Discord.IsEnabled() ~= true then return "discord-enabled-cvar" end
            SetCVar("discordClientEnabled", "0")
            if C_Discord.IsEnabled() ~= false then return "discord-disabled-cvar" end
            if C_Discord.IsUserOAuthed() ~= false then return "discord-oauth" end
            if C_Discord.GetNumDiscordChannels(1) ~= 0 then return "discord-channels" end
            if C_Discord.GetNumDiscordServers() ~= 0 then return "discord-servers" end
            if type(C_Discord.GetServerLinkableChannels(1)) ~= "table" then return "discord-linkable" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_discord_mutation_and_query_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            C_Discord.Authorize()
            C_Discord.GuildLink(1, 1)
            C_Discord.GuildUnlink()
            C_Discord.RefreshAuth()
            C_Discord.SetGuildSetting(1, true)
            C_Discord.UpdateDiscordServers()
            C_Discord.UpdateGuildLobby()
            if C_Discord.GetDiscordChannelName(1, 1) ~= "" then return "discord-channel-name" end
            if C_Discord.GetDiscordUserID() ~= "" then return "discord-user-id" end
            if C_Discord.GetDisplayNameType() ~= 0 then return "discord-display-type" end
            if C_Discord.GetGuildLinkStatus() ~= false then return "discord-guild-status" end
            if C_Discord.GetServerName(1) ~= nil then return "discord-server-name" end
            if C_Discord.IsGuildChannelLinked(1) ~= false then return "discord-linked" end
            if C_Discord.IsGuildSettingSet(1) ~= true then return "discord-setting" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_lfg_censoring_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            C_LFGList.ConfirmCensoredActiveEntry()
            C_LFGList.RevealCensoredActiveEntry()
            C_LFGList.RevealCensoredSearchResult(1)
            if C_LFGList.DoesCensoredTextMatch("foo", "bar") ~= false then return "lfg-censored-match" end
            if C_LFGList.IsCensoredActiveEntryUnresolved() ~= false then return "lfg-censored-active" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_battle_net_invite_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if C_BattleNet.AreFriendTagsEnabled() ~= true then return "bnet-tags" end
            if C_BattleNet.AreTitleFriendsEnabled() ~= true then return "bnet-title" end
            if C_BattleNet.AreTitleFriendCustomNamesEnabled() ~= true then return "bnet-title-names" end
            if C_BattleNet.IsBattleNetFriendsListEnabled() ~= true then return "bnet-list-enabled" end
            if C_BattleNet.IsBattleNetFriendsListSupported() ~= true then return "bnet-list-supported" end
            if C_BattleNet.BNCheckTitleFriendInviteToUnit("player") ~= false then return "bnet-title-invite" end
            if C_BattleNet.GetCustomTitleFriendName(1) ~= nil then return "bnet-title-name" end
            if C_BattleNet.GetFriendInviteInfo(1) ~= nil then return "bnet-invite-info" end
            C_BattleNet.SendVerifiedBattleNetFriendInvite("Anduin#4000")
            local inviteInfo = C_BattleNet.GetFriendInviteInfo(1)
            if type(inviteInfo) ~= "table" then return "bnet-invite-created" end
            if inviteInfo.inviteID ~= 1 then return "bnet-invite-id" end
            if inviteInfo.accountName ~= "Anduin" then return "bnet-invite-account" end
            if inviteInfo.battleTag ~= "Anduin#4000" then return "bnet-invite-battletag" end
            if type(inviteInfo.friendLevel) ~= "number" then return "bnet-invite-level" end
            if type(inviteInfo.creationTimestamp) ~= "number" then return "bnet-invite-created-at" end
            C_BattleNet.SendVerifiedBattleNetFriendInvite("Anduin#4000")
            if C_BattleNet.GetFriendInviteInfo(2) ~= nil then return "bnet-invite-duplicate" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_battle_net_friend_detail_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            C_BattleNet.SetAppearOffline(false)
            C_BattleNet.SetCustomTitleFriendName(1, "Light")
            if C_BattleNet.GetCustomTitleFriendName(1) ~= "Light" then return "bnet-title-name-set" end
            C_BattleNet.SetCustomTitleFriendName(1, nil)
            if C_BattleNet.GetCustomTitleFriendName(1) ~= nil then return "bnet-title-name-cleared" end
            C_BattleNet.SetFriendTags(1, { "raid", "guild" })
            local bnetInfo = C_BattleNet.GetFriendAccountInfo(1)
            if type(bnetInfo) == "table" then
                if type(bnetInfo.friendTags) ~= "table" then return "bnet-friend-tags-field" end
                if bnetInfo.friendTags[1] ~= "raid" or bnetInfo.friendTags[2] ~= "guild" then return "bnet-friend-tags-values" end
                if type(bnetInfo.friendLevel) ~= "number" then return "bnet-friend-level-field" end
                if type(bnetInfo.gameAccountInfo) == "table" and type(bnetInfo.gameAccountInfo.classFilename) ~= "string" then return "bnet-class-filename-field" end
            end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_housing_presence_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            local slotID, icon, checkRelic = C_PaperDollInfo.GetInventorySlotInfo("MainHandSlot")
            if slotID ~= 16 or type(icon) ~= "number" or checkRelic ~= false then return "paperdoll-slot" end
            if C_HouseEditor.GetHouseEditorPlayerType() ~= nil then return "house-editor-player" end
            C_Housing.HouseFinderIgnoreNeighborhood(1)
            if C_Housing.IsInsideOwnedHouseOrPlot() ~= false then return "housing-owned-house-or-plot" end
            if C_Housing.IsInsideOwnedHouse() ~= false then return "housing-owned-house" end
            if C_Housing.IsInsideOwnedPlot() ~= false then return "housing-owned-plot" end
            C_Housing.ResetHouse()
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_housing_blueprint_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            if C_HousingBlueprint.CanImportTypeFromCurrentLocation(1) ~= false then return "blueprint-can-import" end
            C_HousingBlueprint.DeleteBlueprint("id")
            C_HousingBlueprint.ExportBlueprint("id")
            C_HousingBlueprint.ExportRoomBlueprint("id")
            if C_HousingBlueprint.GetBlueprintHyperlink("code") ~= nil then return "blueprint-link" end
            if C_HousingBlueprint.GetBlueprintTypeForCode("code") ~= nil then return "blueprint-type" end
            if C_HousingBlueprint.GetExportAvailability() ~= 0 then return "blueprint-export-availability" end
            if C_HousingBlueprint.GetFeatureAvailability() ~= 0 then return "blueprint-feature-availability" end
            if C_HousingBlueprint.GetImportAvailability() ~= 0 then return "blueprint-import-availability" end
            C_HousingBlueprint.ImportBlueprint("code")
            if C_HousingBlueprint.IsShareCodeValid("code") ~= false then return "blueprint-share-code" end
            C_HousingBlueprint.RenameBlueprint("id", "name")
            C_HousingBlueprint.RequestBlueprintCollection()
            C_HousingBlueprint.RequestBlueprintContents("id")
            C_HousingBlueprint.RequestBlueprintContentsForContext({})
            C_HousingBlueprint.StartImportRoomBlueprint("code")
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_housing_decor_layout_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            C_HousingCustomizeMode.ApplyPetToSelectedDecor("pet")
            local selectedPet = C_HousingCustomizeMode.GetSelectedDecorPetInfo()
            if type(selectedPet) ~= "table" or selectedPet.petGUID ~= "pet" then return "housing-pet-info" end
            if C_HousingDecor.AnyDecorPlacedInRoom(1) ~= false then return "housing-room-decor" end
            if C_HousingDecor.GetBothMaxPlacementBudgets() ~= nil then return "housing-max-budgets" end
            if C_HousingDecor.GetBothSpentPlacementBudgets() ~= nil then return "housing-spent-budgets" end
            if C_HousingDecor.GetDecorAssignedPetName("guid") ~= nil then return "housing-pet-name" end
            if C_HousingDecor.GetDecorCanAttachPet(9999) ~= false then return "housing-can-attach-pet" end
            if C_HousingDecor.GetMaxPetPlacementBudget() ~= nil then return "housing-max-pets" end
            if C_HousingDecor.GetSpentPetPlacementBudget() ~= nil then return "housing-spent-pets" end
            if C_HousingLayout.GetBaseRoomFloor(1) ~= nil then return "housing-base-floor" end
            if C_HousingLayout.GetRoomPlayerIsIn() ~= nil then return "housing-player-room" end
            if C_HousingLayout.GetSelectedBlueprintFloorplan() ~= nil then return "housing-blueprint-floorplan" end
            if C_HousingLayout.HasSelectedBlueprintFloorplan() ~= false then return "housing-has-blueprint-floorplan" end
            return "ok"
        "#,
    );
}

#[cfg(all(feature = "retail-12-1-0", not(feature = "retail-12-1-5")))]
#[test]
fn test_patch_12_1_item_spell_paperdoll_bridges() {
    assert_patch_12_1_safe_global_bridge(
        r#"
            -- ItemLocation:CreateFromEquipmentSlot(16) supplies this location in the full UI.
            local mainHand = { equipmentSlotIndex = 16 }
            if C_Item.DoesItemMatchSpellItemCondition(mainHand) ~= false then return "item-condition" end
            if C_Spell.TargetSpellChecksItemCondition() ~= false then return "spell-condition" end
            local _, spellIcon, conditionalIcon = C_Spell.GetSpellTexture(6603)
            if type(spellIcon) ~= "number" or conditionalIcon ~= nil then return "spell-texture" end
            local slotID2, _, _, slotName = C_PaperDollInfo.GetInventorySlotInfoForInvSlot(16)
            if slotID2 ~= 16 or slotName:lower() ~= "mainhandslot" then return "paperdoll-invslot" end
            return "ok"
        "#,
    );
}
#[test]
fn test_startup_service_globals_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (background_ty, background_status, debugstack_ty, debugstack_value, issecure_ty, secure): (
        String,
        i64,
        String,
        String,
        String,
        bool,
    ) = env
        .eval(
            r#"
            return type(GetBackgroundLoadingStatus),
                GetBackgroundLoadingStatus(),
                type(debugstack),
                debugstack(1),
                type(issecure),
                issecure()
            "#,
        )
        .unwrap();

    assert_eq!(background_ty, "function");
    assert_eq!(background_status, 0);
    assert_eq!(debugstack_ty, "function");
    assert!(
        debugstack_value.contains("in main chunk") || debugstack_value.contains("in function"),
        "expected debugstack output to contain stack frames, got: {debugstack_value:?}"
    );
    assert_eq!(issecure_ty, "function");
    assert!(secure);
}

#[test]
fn debugstack_uses_wow_bracketed_file_locations() {
    let env = WowLuaEnv::new().unwrap();

    let result = env.exec_named(
        r#"
        local function current_folder()
            local stack = debugstack()
            __debugstack_stack = stack
            local _, _, luafilepath = string.find(stack, "[%[](.-)[%]]")
            local i = 1
            local lastPart
            while string.find(luafilepath, "([/].+)", i) do
                local startPoint
                startPoint, _, lastPart = string.find(luafilepath, "([/].+)", i)
                i = startPoint + 1
            end
            return string.gsub(luafilepath, lastPart, "")
        end
        __debugstack_folder = current_folder()
        "#,
        "@Interface/AddOns/Angleur/angTemplates/LegolandoTemplates/Legolando_MouseScanAnim/Legolando_MouseScanAnim.lua",
    );
    if let Err(error) = result {
        let stack: String = env.eval("__debugstack_stack").unwrap_or_default();
        panic!("debugstack path extraction failed: {error}; stack={stack:?}");
    }

    let folder: String = env.eval("__debugstack_folder").unwrap();
    assert_eq!(
        folder,
        "Interface/AddOns/Angleur/angTemplates/LegolandoTemplates/Legolando_MouseScanAnim"
    );
}
#[test]
fn test_old_stack_startup_globals_exist_on_rilua_path() {
    let env = WowLuaEnv::new().unwrap();
    crate::loader::tests::load_color_globals(&env);
    let (
        actionbar_color_method_ty,
        actionbar_r,
        actionbar_g,
        actionbar_b,
        red_rgba_ty,
        raid_class_rgb_ty,
        class_color_ty,
        class_color_rgb_ty,
        spec_get_ty,
        spec_info_ty,
        spec_class_ty,
        model_info_ty,
        timerunning_ty,
        timerunning_season,
        unit_casting_ty,
        unit_casting_nil,
        active_spec_id,
        active_spec_name,
    ): (
        String,
        f64,
        f64,
        f64,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        i64,
        String,
        bool,
        i64,
        String,
    ) = env
        .eval(
            r#"
            local hotkeyR, hotkeyG, hotkeyB = ACTIONBAR_HOTKEY_FONT_COLOR:GetRGB()
            local classColor = C_ClassColor.GetClassColor("PALADIN")
            local activeSpecIndex = C_SpecializationInfo.GetSpecialization()
            local activeSpecID, activeSpecName = C_SpecializationInfo.GetSpecializationInfo(activeSpecIndex)
            return type(ACTIONBAR_HOTKEY_FONT_COLOR.GetRGB),
                hotkeyR, hotkeyG, hotkeyB,
                type(RED_FONT_COLOR.GetRGBA),
                type(RAID_CLASS_COLORS.WARRIOR.GetRGB),
                type(C_ClassColor.GetClassColor),
                type(classColor and classColor.GetRGB),
                type(C_SpecializationInfo.GetSpecialization),
                type(C_SpecializationInfo.GetSpecializationInfo),
                type(C_SpecializationInfo.GetClassIDFromSpecID),
                type(C_ModelInfo.GetModelSceneInfoByID),
                type(PlayerGetTimerunningSeasonID),
                PlayerGetTimerunningSeasonID(),
                type(UnitCastingInfo),
                UnitCastingInfo("player") == nil,
                activeSpecID,
                activeSpecName
            "#,
        )
        .unwrap();

    assert_eq!(actionbar_color_method_ty, "function");
    // The GlobalColor row is ffcccccc. Forever divides by 255, the other clients multiply by
    // the f32 reciprocal. Wrath has no such table.
    use crate::client_profile::{ACTIVE, ClientProfile};
    let hotkey = match ACTIVE {
        ClientProfile::Wrath => 0.6,
        ClientProfile::WowForever => f64::from(204.0_f32 / 255.0_f32),
        _ => f64::from(204.0_f32 * (1.0_f32 / 255.0_f32)),
    };
    assert_eq!(
        (actionbar_r, actionbar_g, actionbar_b),
        (hotkey, hotkey, hotkey)
    );
    assert_eq!(red_rgba_ty, "function");
    assert_eq!(raid_class_rgb_ty, "function");
    assert_eq!(class_color_ty, "function");
    assert_eq!(class_color_rgb_ty, "function");
    assert_eq!(spec_get_ty, "function");
    assert_eq!(spec_info_ty, "function");
    assert_eq!(spec_class_ty, "function");
    assert_eq!(model_info_ty, "function");
    assert_eq!(timerunning_ty, "function");
    assert_eq!(timerunning_season, 0);
    assert_eq!(unit_casting_ty, "function");
    assert!(unit_casting_nil);
    assert!(active_spec_id > 0);
    assert!(!active_spec_name.is_empty());
}
const OLD_STACK_POWER_LFG_PROBE: &str = r#"
    local ptype, ptoken = UnitPowerType("player")
    local lfrType = type(C_LFGInfo.CanPlayerUseLFR)
    local lfrAllowed = false
    if lfrType == "function" then
        lfrAllowed = C_LFGInfo.CanPlayerUseLFR()
    end
    return UnitPower("player"), UnitPower("player", 0), UnitPowerMax("player"), ptype, ptoken,
        type(C_LFGInfo.CanPlayerUseLFD), lfrType,
        C_LFGInfo.CanPlayerUseLFD(), lfrAllowed,
        type(FACTION_RED_COLOR.GetRGBA)
"#;

type OldStackPowerLfg = (
    i64,
    i64,
    i64,
    i64,
    String,
    String,
    String,
    bool,
    bool,
    String,
);

// Blizzard_EnvironmentCleanup clears the public C_WowTokenSecure binding
// (EnvironmentCleanup.lua:224); since ba4c5c08b9 the post-cleanup restore
// leaves it absent. The token model is covered by tests/wowtoken_secure.rs.
#[test]
fn test_old_stack_power_lfg_and_cleanup_globals_exist_on_rilua_path() {
    let env = WowLuaEnv::new().unwrap();
    crate::loader::tests::load_color_globals(&env);
    env.exec("C_WowTokenSecure = nil").unwrap();
    env.exec("LE_GAME_ERR_SPELL_COOLDOWN = nil").unwrap();
    env.restore_post_cleanup_globals();

    let values: OldStackPowerLfg = env.eval(OLD_STACK_POWER_LFG_PROBE).unwrap();
    let power = (values.0, values.1, values.2, values.3, values.4.as_str());
    assert_eq!(power, (50_000, 50_000, 100_000, 0, "MANA"));
    assert_eq!(values.5, "function");
    assert_eq!(values.7, true);
    let lfr = if cfg!(feature = "client-wrath") {
        ("nil", false)
    } else {
        ("function", true)
    };
    assert_eq!((values.6.as_str(), values.8), lfr);
    assert_eq!(values.9, "function");

    let cleanup: (String, i64) = env
        .eval("return type(rawget(_G, 'C_WowTokenSecure')), LE_GAME_ERR_SPELL_COOLDOWN")
        .unwrap();
    let spell_cooldown = if cfg!(classic_client_api) { 55 } else { 61 };
    assert_eq!(cleanup, ("nil".to_string(), spell_cooldown));
}

/// Each client has the numbers of its own table (`string_data/game_errors`).
#[cfg(not(feature = "client-wrath"))]
fn assert_game_errors(expected: &[(&str, i32)], absent: &str) {
    let env = WowLuaEnv::new().unwrap();
    for &(name, number) in expected {
        let actual: i32 = env.eval(&format!("return LE_GAME_ERR_{name}")).unwrap();
        assert_eq!(actual, number, "{name}");
    }
    let lua = format!("return LE_GAME_ERR_{absent} == nil");
    assert!(env.eval::<bool>(&lua).unwrap(), "{absent}");
}

/// VERIFIED: native Retail 12.1.5.70688 registration order.
#[cfg(feature = "client-retail")]
#[test]
fn retail_game_errors_have_the_native_numbers() {
    assert_game_errors(
        &[
            ("PLAYER_DEAD", 172),
            ("QUEST_MUST_CHOOSE", 204),
            ("VOICE_CHAT_GENERIC_UNABLE_TO_CONNECT", 1083),
        ],
        "FULL_NAME_REQUIRED",
    );
}

/// UNKNOWN on a native client: these are the wowless PTR 12.1.7.71238 numbers.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_game_errors_have_the_source_numbers() {
    assert_game_errors(
        &[("PLAYER_DEAD", 174), ("VOICE_CHAT_DISABLED", 1103)],
        "CHARTER_NEIGHBORHOOD_RENAME_NOTIFICATION_S",
    );
}

/// VERIFIED: clean room R88h225, Forever 1.60.1.70707.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_game_errors_have_the_native_numbers() {
    assert_game_errors(
        &[
            ("INV_FULL", 3),
            ("MUST_EQUIP_ITEM", 213),
            ("VOICE_CHAT_DISABLED", 1099),
        ],
        "CHARTER_NEIGHBORHOOD_RENAME_NOTIFICATION_S",
    );
}

/// VERIFIED: clean room requests 109 and 111, Mists 5.5.4.70631.
#[cfg(feature = "client-mists")]
#[test]
fn mists_game_errors_have_the_native_numbers() {
    assert_game_errors(
        &[
            ("SPELL_FAILED_S", 51),
            ("SPELL_FAILED_TOTEMS", 256),
            ("NEWTAXIPATH", 291),
            ("BANKSLOT_INSUFFICIENT_FUNDS", 306),
            ("OUT_OF_MANA", 340),
            ("EQUIPMENT_MANAGER_BAGS_FULL", 1057),
            ("VOICE_CHAT_DISABLED", 1092),
        ],
        "VENDOR_REFUSE_SCRAPPABLE_AZERITE",
    );
}

/// UNKNOWN on a native client: these are the wowless Era 1.15.9.71313 numbers.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn classic_era_game_errors_have_the_source_numbers() {
    assert_game_errors(
        &[("ITEM_LOCKED", 36), ("PLAYER_DEAD", 159)],
        "VENDOR_REFUSE_SCRAPPABLE_AZERITE",
    );
}

const STARTUP_SOCIAL_LFG_QUERY: &str = r#"
    -- Listing 7 belongs to rated battlegrounds, or to battlegrounds with Vanilla content.
    C_LFGList.Search(LISTING_7_CATEGORY)
    local groups = C_SocialQueue.GetAllGroups()
    local config = C_SocialQueue.GetConfig()
    return type(IsTutorialFlagged), IsTutorialFlagged(42),
        type(C_LFGList.GetApplications), C_LFGList.HasActiveEntryInfo(),
        C_LFGList.GetPremadeGroupFinderStyle(), type(C_LFGList.GetSearchResultInfo(7)),
        type(C_SocialQueue.GetAllGroups), #groups, type(config)
"#;

#[test]
fn test_startup_social_and_lfg_globals_exist() {
    type Surface = (String, bool, String, bool, i64, String, String, i64, String);
    let env = WowLuaEnv::new().unwrap();
    let category = if cfg!(client_map_tables) { 118 } else { 9 };
    env.exec(&format!("LISTING_7_CATEGORY = {category}"))
        .unwrap();
    let values: Surface = env.eval(STARTUP_SOCIAL_LFG_QUERY).unwrap();
    assert_eq!(values.0, "function");
    assert!(!values.1);
    assert_eq!(values.2, "function");
    assert!(!values.3);
    let style = match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::WowForever => 2,
        crate::client_profile::ClientProfile::Ptr => 1,
        _ => 0,
    };
    assert_eq!(values.4, style);
    assert_eq!(values.5, "table");
    assert_eq!(values.6, "function");
    assert_eq!(values.7, 0);
    assert_eq!(values.8, "table");
}

#[test]
fn test_startup_pvp_queue_surfaces_are_safe() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            local weeklyProgress = C_WeeklyRewards.GetConquestWeeklyProgress()
            if type(weeklyProgress) ~= "table" then return "weekly_type" end
            if type(weeklyProgress.progress) ~= "number" then return "weekly_progress" end
            if type(weeklyProgress.maxProgress) ~= "number" then return "weekly_max" end
            if type(weeklyProgress.displayType) ~= "number" then return "weekly_display" end
            if type(weeklyProgress.unlocksCompleted) ~= "number" then return "weekly_unlocks" end
            if type(weeklyProgress.maxUnlocks) ~= "number" then return "weekly_max_unlocks" end

            SetPVPRoles(true, false, true)
            local tank, healer, dps = GetPVPRoles()
            if tank ~= true or healer ~= false or dps ~= true then return "roles" end
            if ClearBattlemaster() ~= nil then return "clear" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

// The Vanilla clients have no random battleground queue.
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
#[test]
fn test_startup_random_battlegrounds_are_seeded() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            local randomBGInfo = C_PvP.GetRandomBGInfo()
            if type(randomBGInfo) ~= "table" then return "random_bg_type" end
            if type(randomBGInfo.canQueue) ~= "boolean" then return "random_bg_queue" end
            if type(randomBGInfo.minLevel) ~= "number" then return "random_bg_min" end
            if randomBGInfo.name ~= "Random Battleground" then return "random_bg_name" end

            local epicBGInfo = C_PvP.GetRandomEpicBGInfo()
            if type(epicBGInfo) ~= "table" then return "epic_bg_type" end
            if type(epicBGInfo.canQueue) ~= "boolean" then return "epic_bg_queue" end
            if type(epicBGInfo.minLevel) ~= "number" then return "epic_bg_min" end
            if epicBGInfo.name ~= "Random Epic Battleground" then return "epic_bg_name" end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[test]
fn test_startup_cursor_surface_accepts_texture_paths() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            if type(SetCursor) ~= "function" then return "set_type" end
            if type(ResetCursor) ~= "function" then return "reset_type" end
            if SetCursor("Interface\\CURSOR\\UI-Cursor-Move.blp") ~= true then return "set_result" end
            ResetCursor()
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

/// Wrath FrameXML/UnitPopup.lua:309 reads the dungeon difficulty by the older name.
const DUNGEON_DIFFICULTY_GETTER: &str = if cfg!(feature = "client-wrath") {
    "GetDungeonDifficulty"
} else {
    "GetDungeonDifficultyID"
};

#[test]
fn test_startup_time_and_service_globals_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (
        get_time_ty,
        now,
        action_info_ty,
        action_type_value,
        action_id,
        web_ticket_ty,
        web_ticket_value_ty,
        dungeon_ty,
        dungeon_id,
        unit_in_vehicle_ty,
        in_vehicle,
        roles_ty,
        can_tank,
        can_heal,
        can_dps,
    ): (
        String,
        f64,
        String,
        String,
        i64,
        String,
        String,
        String,
        i64,
        String,
        bool,
        String,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            &r#"
            local actionType, actionId = GetActionInfo(1)
            local canTank, canHeal, canDps = UnitGetAvailableRoles("player")
            return type(GetTime),
                GetTime(),
                type(GetActionInfo),
                actionType,
                actionId,
                type(GetWebTicket),
                type(GetWebTicket()),
                type(DUNGEON_DIFFICULTY_GETTER),
                DUNGEON_DIFFICULTY_GETTER(),
                type(UnitInVehicle),
                UnitInVehicle("player"),
                type(UnitGetAvailableRoles),
                canTank,
                canHeal,
                canDps
            "#
            .replace("DUNGEON_DIFFICULTY_GETTER", DUNGEON_DIFFICULTY_GETTER),
        )
        .unwrap();

    assert_eq!(get_time_ty, "function");
    assert!(now >= 0.0);
    assert_eq!(action_info_ty, "function");
    assert_eq!(action_type_value, "spell");
    assert!(action_id > 0);
    assert_eq!(web_ticket_ty, "function");
    assert_eq!(web_ticket_value_ty, "nil");
    assert_eq!(dungeon_ty, "function");
    assert_eq!(dungeon_id, 1);
    assert_eq!(unit_in_vehicle_ty, "function");
    assert!(!in_vehicle);
    assert_eq!(roles_ty, "function");
    assert!(can_tank);
    assert!(can_heal);
    assert!(can_dps);

    let (
        auth_ty,
        auth_succeeded,
        class_trial_ty,
        is_class_trial,
        logout_seconds,
        character_services_ty,
        has_trial_boost,
    ): (String, bool, String, bool, i64, String, bool) = env
        .eval(
            r#"
            return type(C_AuthChallenge.SetFrame),
                C_AuthChallenge.DidChallengeSucceed(),
                type(C_ClassTrial.IsClassTrialCharacter),
                C_ClassTrial.IsClassTrialCharacter(),
                C_ClassTrial.GetClassTrialLogoutTimeSeconds(),
                type(C_CharacterServices.HasRequiredBoostForClassTrial),
                C_CharacterServices.HasRequiredBoostForClassTrial()
            "#,
        )
        .unwrap();

    assert_eq!(auth_ty, "function");
    assert!(!auth_succeeded);
    assert_eq!(class_trial_ty, "function");
    assert!(!is_class_trial);
    assert_eq!(logout_seconds, 0);
    assert_eq!(character_services_ty, "function");
    assert!(!has_trial_boost);
}

#[test]
fn test_addon_startup_time_and_difficulty_globals_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (
        precise_ty,
        precise_now,
        server_time_ty,
        server_time,
        raid_difficulty_ty,
        raid_difficulty_id,
        legacy_raid_difficulty_ty,
        legacy_raid_difficulty_id,
    ): (String, f64, String, f64, String, i64, String, i64) = env
        .eval(
            r#"
            return type(GetTimePreciseSec),
                GetTimePreciseSec(),
                type(GetServerTime),
                GetServerTime(),
                type(GetRaidDifficultyID),
                GetRaidDifficultyID(),
                type(GetLegacyRaidDifficultyID),
                GetLegacyRaidDifficultyID()
            "#,
        )
        .unwrap();

    assert_eq!(precise_ty, "function");
    assert!(precise_now >= 0.0);
    assert_eq!(server_time_ty, "function");
    assert!(server_time > 1_700_000_000.0);
    assert_eq!(raid_difficulty_ty, "function");
    // Classic rows and clean room answer 112: `docs/specs/classic-difficulty.md`.
    let (raid, legacy_raid) = if cfg!(feature = "client-mists") {
        (4, 0)
    } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        (0, 0)
    } else {
        (14, 3)
    };
    assert_eq!(raid_difficulty_id, raid);
    assert_eq!(legacy_raid_difficulty_ty, "function");
    assert_eq!(legacy_raid_difficulty_id, legacy_raid);
}

retail_namespace_fixture! {
// C_RaidLocks.IsEncounterComplete takes mapID and encounterID, both
// non-nilable (RaidLocksDocumentation.lua); the supplied model (6836951469)
// rejects a missing encounterID.
const FRAME_SCALE_MERCHANT_RAID_PROBE: &str = r#"
    local itemInfo = C_MerchantFrame.GetItemInfo(1)
    return type(GetScreenDPIScale),
        GetScreenDPIScale(),
        type(C_MerchantFrame),
        type(itemInfo),
        type(C_RaidLocks),
        C_RaidLocks.IsEncounterComplete(1, 2)
"#;

#[test]
fn test_addon_startup_frame_scale_and_merchant_namespaces_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (dpi_ty, dpi_scale, merchant_ty, merchant_item_ty, raid_locks_ty, encounter_complete): (
        String,
        f64,
        String,
        String,
        String,
        bool,
    ) = env.eval(FRAME_SCALE_MERCHANT_RAID_PROBE).unwrap();

    assert_eq!(dpi_ty, "function");
    assert_eq!(dpi_scale, 1.0);
    assert_eq!(merchant_ty, "table");
    assert_eq!(
        merchant_item_ty, "nil",
        "empty merchant inventory has no item record"
    );
    assert_eq!(raid_locks_ty, "table");
    assert!(!encounter_complete);
}
}

#[cfg(not(feature = "client-wrath"))]
const STARTUP_TABLE_HELPERS_PROBE: &str = r#"
    local index, value = FindInTableIf({"a", "b"}, function(v) return v == "b" end)
    local secureArray = SecureTypes.CreateSecureArray()
    secureArray:Insert("a")
    secureArray:Insert("b")
    local secureIndex, secureValue = secureArray:FindInTableIf(function(v) return v == "b" end)
    local securePairCount = 0
    for _ in pairs(secureArray) do
        securePairCount = securePairCount + 1
    end
    return type(FindInTableIf), index, value, secureIndex, secureValue, securePairCount,
        type(difftime), difftime(10, 3)
"#;

const STARTUP_TIME_STRING_HELPERS_PROBE: &str = r#"
    return time({ year = "2024", month = "6", day = "3", hour = "0", min = "41", sec = "7" }),
        ("Requires a reload"):SetColorOrange(),
        ("Hello {name}"):K_ReplaceVars({ name = "Palaky" }),
        UnmuteSoundFile(123)
"#;

#[cfg(not(feature = "client-wrath"))]
type StartupTableHelpers = (String, i64, String, i64, String, i64, String, i64);

// Wrath has no Blizzard_SharedXMLBase, which owns SecureTypes and FindInTableIf.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_addon_startup_table_helpers_exist() {
    let env = WowLuaEnv::new().unwrap();
    // SecureTypes comes from the original Blizzard_SharedXMLBase (6a786fbd81
    // removed the bootstrap copy).
    load_blizzard_shared_xml_base(&env);
    let table: StartupTableHelpers = env.eval(STARTUP_TABLE_HELPERS_PROBE).unwrap();
    // The original SecureTypes.lua:217-220 keeps elements in the private `tbl`
    // field, so `pairs` on the array object sees only that one key.
    let expected = ("function", 2, "b", 2, "b", 1, "function", 7);
    let table_view = (table.0.as_str(), table.1, table.2.as_str(), table.3);
    assert_eq!(table_view, (expected.0, expected.1, expected.2, expected.3));
    let tail = (table.4.as_str(), table.5, table.6.as_str(), table.7);
    assert_eq!(tail, (expected.4, expected.5, expected.6, expected.7));
}

#[test]
fn test_addon_startup_time_and_string_helpers_exist() {
    let env = WowLuaEnv::new().unwrap();
    #[cfg(not(feature = "client-wrath"))]
    load_blizzard_shared_xml_base(&env);
    let (parsed_time, colored, replaced, unmute): (i64, String, String, bool) =
        env.eval(STARTUP_TIME_STRING_HELPERS_PROBE).unwrap();
    assert!(parsed_time > 0);
    assert!(colored.starts_with("|c"));
    assert!(colored.ends_with("|r"));
    assert_eq!(replaced, "Hello Palaky");
    assert!(unmute);
}

#[cfg(all(feature = "retail-12-0-5", not(feature = "retail-12-0-7")))]
#[test]
fn test_pre_12_0_7_bnet_string_invite_and_delve_title_defaults() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env.eval(r#"
            local initialBNetFriends = C_BattleNet.GetNumFriends()
            C_BattleNet.InviteFriend("Jaina#3000")
            if C_BattleNet.GetNumFriends() ~= initialBNetFriends + 1 then return "bnet-invite-count" end
            local invitedInfo = C_BattleNet.GetFriendAccountInfo(initialBNetFriends + 1)
            if type(invitedInfo) ~= "table" then return "bnet-invite-info" end
            if invitedInfo.battleTag ~= "Jaina#3000" then return "bnet-invite-tag" end
            if invitedInfo.accountName ~= "Jaina" then return "bnet-invite-account" end
            if invitedInfo.isFriend ~= true then return "bnet-invite-friend" end
            C_BattleNet.InviteFriend("Jaina#3000")
            if C_BattleNet.GetNumFriends() ~= initialBNetFriends + 1 then return "bnet-invite-duplicate" end
            if type(C_DelvesUI.GetDelveEntranceTitleString(1)) ~= "string" then return "delve-title" end
            return "ok"
    "#).unwrap();
    assert_eq!(result, "ok");
}
