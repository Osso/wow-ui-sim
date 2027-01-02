//! Documented client functions that need only the state of the simulator.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{MountDisplayRow, RACE_DATA};

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

fn select_race(env: &WowLuaEnv, file_name: &str, sex: i32) {
    let race = RACE_DATA.iter().position(|race| race.1 == file_name);
    let mut sim = env.state().borrow_mut();
    sim.player.race_index = race.expect("race");
    sim.player.sex = sex;
}

#[test]
fn the_character_data_is_the_race_of_the_player() {
    let env = WowLuaEnv::new().expect("create environment");
    select_race(&env, "Human", 3);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.name == "Human" and data.fileName == "Human", data.name)
        assert(data.createScreenIconAtlas == "raceicon128-human-female" and data.sex == 1)
        assert(data.alternateFormRaceData == nil)
    "#,
    );
    select_race(&env, "Worgen", 2);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.fileName == "Worgen" and data.sex == 0)
        local form = data.alternateFormRaceData
        assert(form.raceID == 23 and form.fileName == "Human", form.raceID)
        assert(form.createScreenIconAtlas == "raceicon128-human-male")
    "#,
    );
}

#[test]
fn a_tower_layer_gives_the_text_of_its_row_lock() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, "assert(IsJailersTowerLayerTimeLocked(8) == nil)");
    env.state().borrow_mut().torghast.third_row_locked = true;
    run(
        &env,
        r#"
        assert(IsJailersTowerLayerTimeLocked(6) == nil)
        assert(IsJailersTowerLayerTimeLocked(7) == JAILERS_TOWER_LAYER_PICKER_THIRD_ROW_LOCKED)
        assert(IsJailersTowerLayerTimeLocked(7) ~= nil)
    "#,
    );
}

#[test]
fn a_graphics_restart_sends_its_event_after_the_call() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("GX_RESTARTED")
        frame:SetScript("OnEvent", function() Restarted = true end)
        RestartGx()
        assert(not Restarted)
    "#,
    );
    env.process_timers().expect("timers");
    run(&env, "assert(Restarted)");
}

#[test]
fn fixed_answers_of_the_english_client() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(DoesCurrentLocaleSellExpansionLevels() == true)
        assert(C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID() == 288097)
        assert(IsMovieReadable(1) == false)
    "#,
    );
}

/// `Sent` gets each named event with its arguments.
const LISTENER: &str = r#"
    Sent = {}
    function listen(...)
        local frame = CreateFrame("Frame")
        for _, event in ipairs({...}) do frame:RegisterEvent(event) end
        frame:SetScript("OnEvent", function(_, ...) table.insert(Sent, {...}) end)
    end
"#;

#[test]
fn a_rated_queue_needs_a_role() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("UI_ERROR_MESSAGE", "UPDATE_BATTLEFIELD_STATUS")
        SetPVPRoles(false, false, false)
        C_PvP.JoinRatedBGBlitz()
        C_PvP.JoinBrawl()
        assert(#Sent == 2)
        for _, sent in ipairs(Sent) do
            assert(sent[1] == "UI_ERROR_MESSAGE" and sent[3] == ERR_LFG_NO_ROLES_SELECTED)
        end
        assert(GetBattlefieldStatus(1) == "none")
        SetPVPRoles(false, false, true)
        C_PvP.JoinRatedBGBlitz()
        local status, name = GetBattlefieldStatus(1)
        assert(status == "queued" and name == PVP_RATED_BG_BLITZ, tostring(name))
    "#,
    );
}

#[test]
fn each_rated_queue_shows_its_name_and_size() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r##"
        listen("UI_ERROR_MESSAGE")
        local joins = { JoinRatedBattlefield, JoinRatedSoloShuffle, JoinArena, RequeueSkirmish }
        SetPVPRoles(false, false, false)
        for _, join in ipairs(joins) do assert(select("#", join()) == 0) end
        assert(#Sent == 4 and GetBattlefieldStatus(1) == "none")
        for _, sent in ipairs(Sent) do assert(sent[3] == ERR_LFG_NO_ROLES_SELECTED) end

        SetPVPRoles(false, false, true)
        JoinArena()
        assert(GetBattlefieldStatus(1) == "none", "an arena needs a team")
        local function queued(join, expected, size, isRated)
            join()
            local status, name, teamSize, registered = GetBattlefieldStatus(1)
            assert(status == "queued" and name == expected, tostring(name))
            assert(teamSize == size and registered == isRated, expected)
        end
        queued(JoinRatedBattlefield, PVP_RATED_BATTLEGROUNDS, 0, true)
        queued(JoinRatedSoloShuffle, PVP_RATED_SOLO_SHUFFLE, 3, true)
        queued(RequeueSkirmish, "Arena Skirmish", 0, false)
    "##,
    );
    env.state().borrow_mut().party_group_active = true;
    env.state().borrow_mut().party_members.truncate(1);
    run(
        &env,
        r##"
        assert(GetNumGroupMembers() == 2, GetNumGroupMembers())
        JoinArena()
        local status, name, teamSize, registered = GetBattlefieldStatus(1)
        assert(status == "queued" and name == ARENA_BATTLES_2V2 and teamSize == 2 and registered)
        assert(select("#", BattlefieldMgrExitRequest(7)) == 0)
        assert(select("#", BattlefieldMgrQueueRequest(1)) == 0 and GetBattlefieldStatus(1) == "queued")
    "##,
    );
}

#[test]
fn a_web_texture_is_refused_and_keeps_its_picture() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("URL_TEXTURE_REQUEST_RESULT")
        local texture = UIParent:CreateTexture()
        texture:SetTexture("Interface\\Buttons\\WHITE8X8")
        local before = texture:GetTexture()
        C_Texture.SetURLTexture(texture, "https://example.invalid/picture.png")
        assert(#Sent == 1 and Sent[1][2] == texture)
        assert(Sent[1][3] == Enum.UrlTextureResult.NotAllowed)
        assert(texture:GetTexture() == before)
        assert(not pcall(C_Texture.SetURLTexture, UIParent, "https://example.invalid"))
        assert(not pcall(C_ReportSystem.SetScreenshotPreviewTexture, UIParent))
        C_ReportSystem.SetScreenshotPreviewTexture(texture)
        assert(texture:GetTexture() == before)
    "#,
    );
}

#[test]
fn a_known_player_can_get_a_whisper() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("CAN_LOCAL_WHISPER_TARGET_RESPONSE")
        Known = UnitGUID("player")
        C_ChatInfo.RequestCanLocalWhisperTarget(Known)
        C_ChatInfo.RequestCanLocalWhisperTarget("Player-1-0BADF00D")
        assert(#Sent == 0)
    "#,
    );
    env.process_timers().expect("timers");
    run(
        &env,
        r#"
        assert(#Sent == 2)
        assert(Sent[1][2] == Known and Sent[1][3] == Enum.ChatWhisperTargetStatus.CanWhisper)
        assert(Sent[2][2] == "Player-1-0BADF00D")
        assert(Sent[2][3] == Enum.ChatWhisperTargetStatus.Offline)
    "#,
    );
}

#[test]
fn a_decor_refund_removes_the_rows() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("BULK_REFUND_RESULT_RECEIVED", "CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED")
        A_Admin.SetCatalogShopObservations([[{"refundableDecors":[
            {"productId":1,"decorGuid":"Housing-1","timeRemainingSeconds":60,"name":"Chair","price":"5"},
            {"productId":2,"decorGuid":"Housing-2","timeRemainingSeconds":90,"name":"Table","price":"9"}]}]])
        C_CatalogShop.BulkRefundDecors({})
        assert(#Sent == 1 and Sent[1][2] == Enum.BulkRefundResult.ResultInvalidRequest)
        C_CatalogShop.BulkRefundDecors({"Housing-1", "Housing-3"})
        C_CatalogShop.BulkRefundDecors({"Housing-1"})
        C_CatalogShop.RefreshRefundableDecors()
        assert(#Sent == 1)
        local rows = C_CatalogShop.GetRefundableDecors()
        assert(#rows == 1 and rows[1].decorGUID == "Housing-2")
    "#,
    );
    env.process_timers().expect("timers");
    run(
        &env,
        r#"
        assert(#Sent == 4)
        assert(Sent[2][2] == Enum.BulkRefundResult.ResultInvalidRequest)
        assert(Sent[3][2] == Enum.BulkRefundResult.ResultOk)
        assert(Sent[4][1] == "CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED" and #Sent[4] == 1)
    "#,
    );
}

/// Clean-room answer 568. The two later events are INFERRED.
#[test]
fn an_opened_shop_has_a_new_session_identifier() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("SHOW_NEW_PRODUCT_NOTIFICATION", "CATALOG_SHOP_DATA_REFRESH", "CATALOG_SHOP_FETCH_SUCCESS")
        House = C_CatalogShop.OpenCatalogShopInteractionFromHouse()
        assert(#Sent == 1 and #Sent[1] == 1 and Sent[1][1] == "SHOW_NEW_PRODUCT_NOTIFICATION")
        Shop = C_CatalogShop.OpenCatalogShopInteractionFromShop()
        assert(#Sent == 2 and Shop ~= House)
        for _, session in ipairs({ House, Shop }) do
            local groups = {}
            for group in session:gmatch("[^-]+") do
                assert(not group:find("[^0-9a-f]"))
                groups[#groups + 1] = #group
            end
            assert(#session == 36 and table.concat(groups, "-") == "8-4-4-4-12")
        end
    "#,
    );
    #[cfg(feature = "client-ptr")]
    {
        let sim = env.state().borrow();
        assert_eq!(sim.catalog_shop_interaction.mode, 2);
        assert_eq!(sim.catalog_shop_interaction.session.len(), 36);
    }
    env.process_timers().expect("timers");
    run(
        &env,
        r#"
        assert(#Sent == 6)
        for i, session in ipairs({ House, Shop }) do
            local refresh, success = Sent[2 * i + 1], Sent[2 * i + 2]
            assert(refresh[1] == "CATALOG_SHOP_DATA_REFRESH" and refresh[2] == session)
            assert(success[1] == "CATALOG_SHOP_FETCH_SUCCESS" and success[2] == session)
        end
    "#,
    );
}

#[test]
fn a_housing_currency_purchase_asks_for_its_confirmation() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("SECURE_TRANSFER_HOUSING_CURRENCY_PURCHASE_CONFIRMATION")
        C_CatalogShop.StartHousingVCPurchaseConfirmation(77)
        assert(#Sent == 1 and #Sent[1] == 1)
        assert(C_SecureTransfer.GetHousingVCPurchaseProductID() == 77)
    "#,
    );
}

#[test]
fn the_teleport_out_needs_a_completed_delve() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        A_Admin.SetGroupActivityState('{"delveInProgress":true}')
        C_PartyInfo.DelveTeleportOut()
        assert(C_PartyInfo.IsDelveInProgress())
        A_Admin.SetGroupActivityState('{"delveInProgress":true,"delveComplete":true}')
        C_PartyInfo.DelveTeleportOut()
        assert(not C_PartyInfo.IsDelveInProgress() and not C_PartyInfo.IsDelveComplete())
    "#,
    );
}

#[test]
fn requests_that_the_simulated_server_never_refuses_or_answers() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(C_Spell.IsSpellDisabled(133) == false)
        assert(C_PvP.StartSoloRBGWarGameByName("Somebody") == 0)
        assert(C_PvP.StartSpectatorSoloRBGWarGame(1, 2, "", false) == 0)
        assert(select('#', C_VoiceChat.SpeakRemoteTextSample("Sample")) == 0)
    "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn a_skill_line_ability_names_its_recipe() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(C_TradeSkillUI.GetRecipeInfoForSkillLineAbility(46625).recipeID == 365729)
        assert(C_TradeSkillUI.GetRecipeInfoForSkillLineAbility(-1) == nil)
    "#,
    );
}

#[test]
fn a_restriction_of_the_own_messages_stops_the_chat() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(C_SocialRestrictions.CanSendChat() == true)
        A_Admin.SetSocialSilenced(true)
        assert(C_SocialRestrictions.CanSendChat() == false)
        A_Admin.SetSocialSilenced(false)
        assert(C_SocialRestrictions.CanSendChat() == true)
    "#,
    );
    env.state().borrow_mut().social_restrictions.is_squelched = true;
    run(&env, "assert(C_SocialRestrictions.CanSendChat() == false)");
}

#[test]
fn a_match_column_is_found_by_its_statistic() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        A_Admin.SetBattlefieldScoreboard('{"statColumns":[{"pvpStatID":123,"name":"Flags"},{"pvpStatID":7,"name":"Bases"}]}')
        assert(C_PvP.GetMatchPVPStatColumn(7).name == "Bases")
        assert(C_PvP.GetMatchPVPStatColumn(8) == nil)
    "#,
    );
}

#[test]
fn only_a_listed_item_is_an_enchant_target() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        A_Admin.SetEnchantEligibleItems(450224, {}, { "Item-1" })
        assert(C_TradeSkillUI.IsEnchantTargetValid(450224, "Item-1", {}) == true)
        assert(C_TradeSkillUI.IsEnchantTargetValid(450224, "Item-2", {}) == false)
        assert(C_TradeSkillUI.IsEnchantTargetValid(450221, "Item-1", {}) == false)
    "#,
    );
}

#[test]
fn a_cleared_title_icon_shows_nothing() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local texture = UIParent:CreateTexture()
        texture:SetTexture("Interface\\Buttons\\UI-Panel-Button-Up")
        assert(texture:GetTexture() ~= nil)
        C_Texture.ClearTitleIconTexture(texture)
        assert(texture:GetTexture() == nil)
    "#,
    );
}

#[test]
fn a_cursor_mode_outside_of_the_enumeration_is_refused() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(SetCursorByMode(17) == true)
        assert(not pcall(SetCursorByMode, -1))
        assert(IsDemonHunterAvailable() == true)
    "#,
    );
    // PTR and Forever document one cursor more than Retail.
    let last = if cfg!(feature = "client-retail") {
        91
    } else {
        92
    };
    run(
        &env,
        &format!("assert(SetCursorByMode({last}) and not pcall(SetCursorByMode, {last} + 1))"),
    );
}

#[test]
fn the_minimum_hold_is_a_part_of_the_first_stage() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(select('#', GetUnitEmpowerMinHoldTime('player')) == 0)
        A_Admin.StartEmpower(357208, 'Empowered', '', { 2, 1 }, 3)
        SetCVar('EmpowerMinHoldStagePercent', '0.5')
        assert(GetUnitEmpowerMinHoldTime('player') == 1000)
        assert(select('#', GetUnitEmpowerMinHoldTime('target')) == 0)
    "#,
    );
}

#[test]
fn the_mouse_is_in_use_for_a_short_time_after_its_input() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        "assert(IsUsingMouse() == false and IsUsingFixedTimeStep() == false)",
    );
    env.state()
        .borrow_mut()
        .set_mouse_position(Some((5.0, 5.0)));
    run(
        &env,
        "SetCVar('GamePadOverlapMouseMs', '60000') assert(IsUsingMouse() == true)",
    );
    run(
        &env,
        "SetCVar('GamePadOverlapMouseMs', '0') assert(IsUsingMouse() == false)",
    );
}

#[test]
fn an_own_guild_message_can_be_edited() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local clubs = C_Club.GetSubscribedClubs()
        local club = clubs[1].clubId
        Seen = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("CLUB_MESSAGE_ADDED")
        frame:RegisterEvent("CLUB_MESSAGE_UPDATED")
        frame:RegisterEvent("CLUB_ERROR")
        frame:SetScript("OnEvent", function(_, event, _, _, id)
            Seen[#Seen + 1] = event
            if event == "CLUB_MESSAGE_ADDED" then Sent = id end
        end)
        C_Club.SendMessage(club, 1, "First text")
        C_Club.EditMessage(club, 1, Sent, "Second text")
        assert(C_Club.GetMessageInfo(club, 1, Sent).content == "Second text")
        C_Club.EditMessage(club, 1, { epoch = 1, position = 1 }, "No message")
        assert(table.concat(Seen, " ") == "CLUB_MESSAGE_ADDED CLUB_MESSAGE_UPDATED CLUB_ERROR")
        local range = C_Club.GetMessageRanges(club, 1)[1]
        local all = C_Club.GetMessagesInRange(club, 1, range.oldestMessageId, range.newestMessageId)
        assert(#all > 1 and all[#all].content == "Second text")
        local last = C_Club.GetMessagesInRange(club, 1, Sent, Sent)
        assert(#last == 1 and last[1].content == "Second text")
    "#,
    );
}

#[test]
fn a_replicate_request_waits_for_the_throttle() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        Replies = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("REPLICATE_ITEM_LIST_UPDATE")
        frame:SetScript("OnEvent", function() Replies = Replies + 1 end)
        A_Admin.SetAuctionThrottleReady(false)
        C_AuctionHouse.ReplicateItems()
        A_Admin.SetAuctionThrottleReady(true)
        C_AuctionHouse.ReplicateItems()
        assert(Replies == 0)
    "#,
    );
    env.process_timers().expect("deliver the reply");
    run(&env, "assert(Replies == 1)");
}

#[test]
fn a_mount_lists_its_displays() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, "C_MountJournal.SetDefaultFilters()");
    let mount_id: u32 = env
        .eval("return C_MountJournal.GetDisplayedMountID(1)")
        .expect("first mount");
    let rows = [14339, 0, 14338].map(|display_id| MountDisplayRow {
        display_id,
        condition_id: None,
    });
    env.state()
        .borrow_mut()
        .world
        .mount_display_rows
        .insert(mount_id, rows.to_vec());
    run(
        &env,
        r#"
        local mountID = C_MountJournal.GetDisplayedMountID(1)
        local byIndex = C_MountJournal.GetDisplayedMountAllCreatureDisplayInfo(1)
        local byID = C_MountJournal.GetMountAllCreatureDisplayInfoByID(mountID)
        assert(#byIndex == 2 and #byID == 2)
        assert(byIndex[1].creatureDisplayID == 14339 and byID[2].creatureDisplayID == 14338)
        assert(byIndex[1].isVisible == true)
        assert(select('#', C_MountJournal.GetDisplayedMountAllCreatureDisplayInfo(100000)) == 0)
    "#,
    );
}

#[test]
fn a_session_quest_is_super_tracked_and_released() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local quest = C_QuestLog.GetQuestIDForLogIndex(2)
        C_QuestSession.SetQuestIsSuperTracked(quest, true)
        assert(C_SuperTrack.GetSuperTrackedQuestID() == quest)
        C_QuestSession.SetQuestIsSuperTracked(quest + 1, false)
        assert(C_SuperTrack.GetSuperTrackedQuestID() == quest)
        C_QuestSession.SetQuestIsSuperTracked(quest, false)
        assert(C_SuperTrack.GetSuperTrackedQuestID() == nil)
    "#,
    );
}

#[test]
fn a_unit_gives_its_owner_and_selection_type() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(UnitOwnerGUID("player") == nil)
        if UnitExists("pet") then
            assert(UnitOwnerGUID("pet") == UnitGUID("player"))
        end
        assert(UnitSelectionType("player") == 12)
        assert(C_AzeriteItem.IsAzeriteItemByID(158075) == true)
        assert(C_AzeriteItem.IsAzeriteItemByID(6948) == false)
    "#,
    );
}

#[test]
fn an_echo_is_a_console_line_and_changes_nothing() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local before = GetCVar("GamePadOverlapMouseMs")
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("CONSOLE_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, text) Line = text end)
        assert(ConsoleEcho("GamePadOverlapMouseMs 5", false, "> ") == true)
        assert(Line == "> GamePadOverlapMouseMs 5")
        assert(GetCVar("GamePadOverlapMouseMs") == before)
        local canReset, reason = C_Soulbinds.CanResetConduitsInSoulbind(1)
        assert(canReset == C_Soulbinds.CanModifySoulbind() and reason == nil)
    "#,
    );
}
