//! Tests for seeded data APIs: C_EncounterTimeline, sound drivers,
//! Battle.net stubs, C_FriendList, C_LossOfControl, macros, and PlayerLocation.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// Forever uses the Rust timeline model with the feature unavailable and an
// empty default list (f5e8f23b6e, docs/specs/encounter-timeline-script-core.md);
// tests/encounter_timeline_forever.rs covers it.
#[cfg(not(any(feature = "retail-12-1-0", feature = "client-wowforever")))]
#[test]
fn test_c_encounter_timeline_returns_seeded_visible_event() {
    let env = env();
    let result: String = env
        .eval(
            r#"
        if not C_EncounterTimeline.IsFeatureAvailable() then
            return "feature_unavailable"
        end
        if not C_EncounterTimeline.IsFeatureEnabled() then
            return "feature_disabled"
        end

        local eventIDs = C_EncounterTimeline.GetEventList()
        if #eventIDs ~= 1 then
            return "event_count=" .. tostring(#eventIDs)
        end

        local eventID = eventIDs[1]
        local info = C_EncounterTimeline.GetEventInfo(eventID)
        if not info then
            return "missing_event_info"
        end
        if info.spellID ~= 19750 then
            return "spell_id=" .. tostring(info.spellID)
        end
        if info.spellName ~= "Flash of Light" then
            return "spell_name=" .. tostring(info.spellName)
        end

        local timer = C_EncounterTimeline.GetEventTimer(eventID)
        if not timer then
            return "missing_timer"
        end
        if timer:GetRemainingDuration() <= 0 then
            return "remaining_duration=" .. tostring(timer:GetRemainingDuration())
        end

        local track, trackSortIndex = C_EncounterTimeline.GetEventTrack(eventID)
        if track ~= Enum.EncounterTimelineTrack.Short then
            return "track=" .. tostring(track)
        end
        if trackSortIndex ~= 1 then
            return "track_sort_index=" .. tostring(trackSortIndex)
        end

        if not C_EncounterTimeline.HasActiveEvents() then
            return "missing_active_events"
        end
        if not C_EncounterTimeline.HasVisibleEvents() then
            return "missing_visible_events"
        end
        if C_EncounterTimeline.AddEditModeEvents() == nil then
            return "missing_edit_mode_duration"
        end
        C_EncounterTimeline.CancelEditModeEvents()

        return "ok"
    "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "C_EncounterTimeline should expose a seeded visible event with timer data: {result}"
    );
}

// DamageMeter coverage now uses explicit inputs in startup_targeted_regressions/damage_meter.rs.

#[test]
fn test_sound_system_driver_functions_return_seeded_devices() {
    let env = env();
    let result: String = env
        .eval(
            r#"
        local gameOutputs = Sound_GameSystem_GetNumOutputDrivers()
        if gameOutputs ~= 1 then
            return "game_outputs=" .. tostring(gameOutputs)
        end
        if Sound_GameSystem_GetOutputDriverNameByIndex(0) ~= "Silent Output Device" then
            return "game_output_name=" .. tostring(Sound_GameSystem_GetOutputDriverNameByIndex(0))
        end

        local gameInputs = Sound_GameSystem_GetNumInputDrivers()
        if gameInputs ~= 1 then
            return "game_inputs=" .. tostring(gameInputs)
        end
        if Sound_GameSystem_GetInputDriverNameByIndex(0) ~= "Silent Input Device" then
            return "game_input_name=" .. tostring(Sound_GameSystem_GetInputDriverNameByIndex(0))
        end

        local chatOutputs = Sound_ChatSystem_GetNumOutputDrivers()
        if chatOutputs ~= 1 then
            return "chat_outputs=" .. tostring(chatOutputs)
        end
        if Sound_ChatSystem_GetOutputDriverNameByIndex(0) ~= "Silent Voice Output Device" then
            return "chat_output_name=" .. tostring(Sound_ChatSystem_GetOutputDriverNameByIndex(0))
        end

        local chatInputs = Sound_ChatSystem_GetNumInputDrivers()
        if chatInputs ~= 1 then
            return "chat_inputs=" .. tostring(chatInputs)
        end
        if Sound_ChatSystem_GetInputDriverNameByIndex(0) ~= "Silent Voice Input Device" then
            return "chat_input_name=" .. tostring(Sound_ChatSystem_GetInputDriverNameByIndex(0))
        end

        Sound_GameSystem_RestartSoundSystem()
        return "ok"
    "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Audio driver globals should expose seeded input/output devices for settings UI: {result}"
    );
}

// ============================================================================
// Battle.net stubs
// ============================================================================

#[test]
fn test_bn_features_enabled() {
    let env = env();
    let val: bool = env.eval("return BNFeaturesEnabled()").unwrap();
    assert_eq!(
        val,
        cfg!(any(
            feature = "retail-12-1-5",
            feature = "client-wowforever"
        )),
        "Retail/Forever start in the normal Battle.net feature mode"
    );
}

#[test]
fn test_bn_features_enabled_and_connected() {
    let env = env();
    let val: bool = env.eval("return BNFeaturesEnabledAndConnected()").unwrap();
    assert!(!val);
}

#[test]
fn test_bn_connected() {
    let env = env();
    let val: bool = env.eval("return BNConnected()").unwrap();
    assert_eq!(
        val,
        !cfg!(any(
            feature = "retail-12-1-5",
            feature = "client-wowforever"
        )),
        "Retail/Forever start disconnected; other profiles retain their existing global"
    );
}

/// Retail/PTR/Forever derive the counts from the default two-friend fixture, one
/// online (04eaf48352, docs/admin-api/battle-net.md); others keep the inert 0.
fn expected_bnet_total_online() -> (i32, i32) {
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        (2, 1)
    } else {
        (0, 0)
    }
}

#[test]
fn test_bn_get_num_friends() {
    let env = env();
    let counts: (i32, i32) = env.eval("return BNGetNumFriends()").unwrap();
    assert_eq!(counts, expected_bnet_total_online());
}

#[test]
fn test_bn_get_friend_info_nil() {
    let env = env();
    let is_absent: bool = env
        .eval("return rawget(_G, 'BNGetFriendInfo') == nil")
        .unwrap();
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        assert!(
            is_absent,
            "BNGetFriendInfo must be absent on Retail/Forever"
        );
    } else {
        assert!(
            !is_absent,
            "BNGetFriendInfo default must stay on other profiles"
        );
        let is_nil: bool = env.eval("return BNGetFriendInfo(1) == nil").unwrap();
        assert!(is_nil);
    }
}

#[test]
fn test_c_friend_list_returns_seeded_wow_friends() {
    let env = env();
    event_log::install(&env);
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    let friend_info_api = "C_FriendList.GetFriendInfo";
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    let friend_info_api = "C_FriendList.GetFriendInfoByName";
    let result: String = env
        .eval(&format!(
            r#"
        if type(C_FriendList.ShowFriends) ~= "function" then
            return "missing_show_friends"
        end
        C_FriendList.ShowFriends()

        if C_FriendList.GetNumFriends() ~= 3 then
            return "friend_count=" .. tostring(C_FriendList.GetNumFriends())
        end
        if C_FriendList.GetNumOnlineFriends() ~= 2 then
            return "online_count=" .. tostring(C_FriendList.GetNumOnlineFriends())
        end
        if C_FriendList.GetNumIgnores() ~= 0 then
            return "ignore_count=" .. tostring(C_FriendList.GetNumIgnores())
        end
        if C_FriendList.GetIgnoreName(1) ~= nil then
            return "unexpected_ignore_name"
        end

        local info = C_FriendList.GetFriendInfoByIndex(1)
        if not info then
            return "missing_index_1"
        end
        if info.name ~= "Arthax" then
            return "name=" .. tostring(info.name)
        end
        if not info.connected then
            return "friend_should_be_online"
        end
        if info.level ~= 70 then
            return "level=" .. tostring(info.level)
        end
        if info.className ~= "Paladin" then
            return "class=" .. tostring(info.className)
        end
        if info.area ~= "Stormwind City" then
            return "area=" .. tostring(info.area)
        end
        if info.notes ~= "" then
            return "notes=" .. tostring(info.notes)
        end
        if info.guid ~= "Player-1-0000A001" then
            return "guid=" .. tostring(info.guid)
        end

        local by_name = {friend_info_api}("Arthax")
        if not by_name or by_name.guid ~= info.guid then
            return "name_lookup_failed"
        end
        if not C_FriendList.IsFriend("Arthax") then
            return "is_friend_failed"
        end
        local second = C_FriendList.GetFriendInfoByIndex(2)
        if not second then
            return "missing_index_2"
        end
        if second.name ~= "Sylvara" then
            return "second_name=" .. tostring(second.name)
        end
        if not second.connected then
            return "second_friend_should_be_online"
        end
        local offline = C_FriendList.GetFriendInfoByIndex(3)
        if not offline then
            return "missing_index_3"
        end
        if offline.name ~= "Durotan" then
            return "offline_name=" .. tostring(offline.name)
        end
        if offline.connected then
            return "offline_friend_should_be_offline"
        end
        if C_FriendList.GetFriendInfoByIndex(99) ~= nil then
            return "unexpected_friend_at_99"
        end
        return "ok"
    "#
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "C_FriendList should expose seeded WoW friends: {result}"
    );

    assert_eq!(
        event_log::count_after_pass(&env, "FRIENDLIST_UPDATE"),
        1,
        "C_FriendList.ShowFriends should deliver FRIENDLIST_UPDATE once"
    );
}

#[test]
fn test_c_loss_of_control_returns_seeded_active_event() {
    let env = env();
    if cfg!(feature = "client-wrath") {
        env.exec("assert(C_LossOfControl == nil)").unwrap();
        return;
    }
    env.exec(include_str!("fixtures/loss_of_control.lua"))
        .unwrap();
    let result: String = env
        .eval(
            r#"
        if C_LossOfControl.GetActiveLossOfControlDataCount() ~= 1 then
            return "global_count=" .. tostring(C_LossOfControl.GetActiveLossOfControlDataCount())
        end

        local data = C_LossOfControl.GetActiveLossOfControlData(1)
        if not data then
            return "missing_global_data"
        end
        if data.spellID ~= 408 then
            return "spell=" .. tostring(data.spellID)
        end
        if data.displayText ~= "Kidney Shot" then
            return "text=" .. tostring(data.displayText)
        end
        if data.iconTexture ~= 132298 then
            return "icon=" .. tostring(data.iconTexture)
        end
        if data.displayType ~= 2 then
            return "display_type=" .. tostring(data.displayType)
        end
        if data.timeRemaining ~= 4 then
            return "time_remaining=" .. tostring(data.timeRemaining)
        end

        if C_LossOfControl.GetActiveLossOfControlData(2) ~= nil then
            return "unexpected_global_index_2"
        end

        if C_LossOfControl.GetActiveLossOfControlDataCountByUnit("player") ~= 1 then
            return "player_count=" .. tostring(C_LossOfControl.GetActiveLossOfControlDataCountByUnit("player"))
        end
        if C_LossOfControl.GetActiveLossOfControlDataByUnit("player", 1) == nil then
            return "missing_player_data"
        end
        if C_LossOfControl.GetActiveLossOfControlDuration("player", 1):GetTotalDuration() ~= 4 then
            return "duration=" .. tostring(C_LossOfControl.GetActiveLossOfControlDuration("player", 1))
        end

        if C_LossOfControl.GetActiveLossOfControlDataCountByUnit("focus") ~= 0 then
            return "unexpected_focus_count"
        end
        if C_LossOfControl.GetActiveLossOfControlDataByUnit("focus", 1) ~= nil then
            return "unexpected_focus_data"
        end
        if C_LossOfControl.GetActiveLossOfControlDuration("focus", 1) ~= nil then
            return "unexpected_focus_duration"
        end

        return "ok"
    "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "C_LossOfControl should expose seeded active loss-of-control data: {result}"
    );
}

// Wrath reads the macro records: tests/wrath_macro_panel.rs.
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
)))]
#[test]
fn test_macro_apis_return_seeded_macros() {
    let env = env();
    let result: String = env
        .eval(
            r#"
        local accountCount, characterCount = GetNumMacros()
        if accountCount ~= 2 or characterCount ~= 1 then
            return "counts=" .. tostring(accountCount) .. "," .. tostring(characterCount)
        end

        local accountName, accountIcon, accountBody = GetMacroInfo(1)
        if accountName ~= "Raid Beacon" then
            return "account_name=" .. tostring(accountName)
        end
        if accountIcon ~= "Interface\\Icons\\INV_Misc_QuestionMark" then
            return "account_icon=" .. tostring(accountIcon)
        end
        if accountBody ~= "/rw Stack on star" then
            return "account_body=" .. tostring(accountBody)
        end

        local characterName, characterIcon, characterBody = GetMacroInfo(121)
        if characterName ~= "Crusader" then
            return "character_name=" .. tostring(characterName)
        end
        if characterIcon ~= "Interface\\Icons\\Spell_Holy_CrusaderAura" then
            return "character_icon=" .. tostring(characterIcon)
        end
        if characterBody ~= "/cast Crusader Aura" then
            return "character_body=" .. tostring(characterBody)
        end

        if GetMacroInfo(999) ~= nil then
            return "unexpected_macro_999"
        end
        if C_Macro.GetMacroName(1) ~= "Raid Beacon" then
            return "c_macro_name=" .. tostring(C_Macro.GetMacroName(1))
        end
        if C_Macro.GetSelectedMacroIcon(121) ~= "Interface\\Icons\\Spell_Holy_CrusaderAura" then
            return "c_macro_icon=" .. tostring(C_Macro.GetSelectedMacroIcon(121))
        end
        local cAccountCount, cCharacterCount = C_Macro.GetNumMacros()
        if cAccountCount ~= 2 or cCharacterCount ~= 1 then
            return "c_counts=" .. tostring(cAccountCount) .. "," .. tostring(cCharacterCount)
        end
        return "ok"
    "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Macro APIs should expose seeded macros: {result}"
    );
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_macro_icon_apis_populate_icon_tables() {
    let env = env();
    let result: String = env
        .eval(
            r#"
        local spellIcons = {}
        if GetLooseMacroIcons(spellIcons) ~= nil then
            return "loose_spell_returned_value"
        end
        if spellIcons[1] ~= "INV_Misc_QuestionMark" then
            return "loose_spell_first=" .. tostring(spellIcons[1])
        end

        local returnedSpellIcons = GetMacroIcons(spellIcons)
        if returnedSpellIcons ~= spellIcons then
            return "spell_table_not_reused"
        end
        if spellIcons[2] ~= "Spell_Holy_CrusaderAura" then
            return "macro_spell_second=" .. tostring(spellIcons[2])
        end

        local itemIcons = {}
        if GetLooseMacroItemIcons(itemIcons) ~= nil then
            return "loose_item_returned_value"
        end
        if itemIcons[1] ~= "INV_Misc_Bag_08" then
            return "loose_item_first=" .. tostring(itemIcons[1])
        end

        local returnedItemIcons = GetMacroItemIcons(itemIcons)
        if returnedItemIcons ~= itemIcons then
            return "item_table_not_reused"
        end
        if itemIcons[2] ~= "INV_Sword_04" then
            return "macro_item_second=" .. tostring(itemIcons[2])
        end
        return "ok"
    "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Macro icon APIs should populate caller-provided icon tables: {result}"
    );
}

// ============================================================================
// PlayerLocation
// ============================================================================

/// Wrath has no `C_AccountInfo`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_player_location_guid_uses_guid_validity_and_clear_invalidates() {
    let env = env();
    let (is_guid, is_unit, guid_matches, valid_before, valid_after): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
        C_PlayerInfo.GUIDIsPlayer = function(guid)
            return guid == "Player-3676-00000001"
        end
        C_AccountInfo.IsGUIDBattleNetAccountType = function()
            return false
        end

        local location = PlayerLocation:CreateFromGUID("Player-3676-00000001")
        local valid_before = location:IsValid()
        local guid_matches = location:GetGUID() == "Player-3676-00000001"
        location:Clear()

        return location:IsGUID(), location:IsUnit(), guid_matches, valid_before, location:IsValid()
    "#,
        )
        .unwrap();
    assert!(!is_guid, "Clear should remove the GUID source kind");
    assert!(
        !is_unit,
        "GUID locations should not report as unit locations"
    );
    assert!(
        guid_matches,
        "GUID locations should preserve the original GUID"
    );
    assert!(
        valid_before,
        "GUID validity should come from the GUID resolver"
    );
    assert!(!valid_after, "Cleared locations should become invalid");
}

#[test]
fn test_player_location_unit_uses_unit_validity() {
    let env = env();
    let (player_valid, pet_valid, player_is_unit, pet_is_unit): (bool, bool, bool, bool) = env
        .eval(
            r#"
        UnitIsHumanPlayer = function(unit)
            return unit == "player"
        end

        local player_location = PlayerLocation:CreateFromUnit("player")
        local pet_location = PlayerLocation:CreateFromUnit("pet")
        return player_location:IsValid(), pet_location:IsValid(), player_location:IsUnit(), pet_location:IsUnit()
    "#,
        )
        .unwrap();
    assert!(
        player_valid,
        "player unit should be valid when UnitIsHumanPlayer says so"
    );
    assert!(!pet_valid, "non-human unit locations should be invalid");
    assert!(player_is_unit);
    assert!(pet_is_unit);
}

#[test]
fn test_player_location_preserves_non_guid_source_kinds() {
    let env = env();
    let (community_valid, bnet_valid, community_kind, bnet_kind, clear_invalid): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
        C_Club.CanResolvePlayerLocationFromClubMessageData = function(clubID, streamID, epoch, position)
            return clubID == 7 and streamID == 11 and epoch == 13 and position == 17
        end

        local community = PlayerLocation:CreateFromCommunityChatData(7, 11, 13, 17)
        local bnet = PlayerLocation:CreateFromBattleNetID(42)
        local cleared = PlayerLocation:CreateFromVoiceID(3, 9)
        cleared:Clear()

        return community:IsValid(), bnet:IsValid(), community:IsCommunityData(), bnet:IsBattleNetID(), cleared:IsValid()
    "#,
        )
        .unwrap();
    assert!(
        community_valid,
        "community chat locations should use the resolver result"
    );
    assert!(
        bnet_valid,
        "battle.net locations should remain valid while their source kind is set"
    );
    assert!(
        community_kind,
        "community locations should preserve their source kind"
    );
    assert!(
        bnet_kind,
        "battle.net locations should preserve their source kind"
    );
    assert!(
        !clear_invalid,
        "cleared voice locations should become invalid"
    );
}
