//! Stock Wrath friends list, whisper and conversation frames over the Battle.net friend model.
#![cfg(feature = "client-wrath")]

use crate::common;
use wow_ui_sim::loader::{discover_blizzard_addons, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::startup::{fire_one_on_update_tick, fire_startup_events, process_pending_timers};

fn load_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.set_screen_size(1600.0, 1200.0);
    let ui = common::panel_fixtures::blizzard_ui_dir();
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    common::load_profile_framexml(&env);
    for (name, toc) in discover_blizzard_addons(&ui) {
        load_addon(&env.loader_env(), &toc).unwrap_or_else(|error| panic!("load {name}: {error}"));
    }
    env.apply_post_load_workarounds();
    fire_startup_events(&env);
    env.apply_post_event_workarounds();
    process_pending_timers(&env);
    fire_one_on_update_tick(&env);
    env.state().borrow_mut().lua_errors.clear();
    env
}

/// Runs a script that records script errors. `printed` reads every chat frame, also the
/// temporary window that the default `conversationMode` opens for a conversation.
fn run(env: &WowLuaEnv, script: &str) {
    let prelude = r##"
        ScriptErrors = {}
        seterrorhandler(function(message) ScriptErrors[#ScriptErrors + 1] = tostring(message) end)
        local function printed(...)
            for i = 1, 20 do
                local frame = _G["ChatFrame"..i]
                for j = 1, frame and frame:GetNumMessages() or 0 do
                    local line = tostring((frame:GetMessageInfo(j)))
                    local found = true
                    for k = 1, select("#", ...) do
                        found = found and line:find((select(k, ...)), 1, true) ~= nil
                    end
                    if found then return true end
                end
            end
            return false
        end
        local function typed(text)
            ChatFrame_OpenChat(text)
            local box = ChatEdit_GetActiveWindow()
            ChatEdit_OnUpdate(box, 0)
            ChatEdit_SendText(box)
        end
    "##;
    let check = "assert(#ScriptErrors == 0, table.concat(ScriptErrors, '\\n'))";
    env.exec(&format!("{prelude}\n{script}\n{check}")).unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

/// Adds a second online friend between the online and the offline default.
fn add_online_friend(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let mut friend = sim.bnet_friends[0].clone();
    friend.bnet_account_id = 100003;
    friend.account_name = "Jaina".into();
    friend.battle_tag = "Jaina#3000".into();
    friend.game_accounts.truncate(1);
    friend.game_accounts[0].game_account_id = 200003;
    friend.game_accounts[0].character_name = "Proudmoore".into();
    sim.bnet_friends.insert(1, friend);
}

#[test]
fn wrath_friends_list_shows_battle_net_rows() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        env.state().borrow_mut().bnet_friends[0].custom_message = "Raiding tonight".into();
        run(
            &env,
            r#"
            ToggleFriendsFrame(1)
            FriendsFrame:GetScript("OnEvent")(FriendsFrame, "BN_FRIEND_INFO_CHANGED", 1)
            local total, online = BNGetNumFriends()
            assert(total == 2 and online == 1)

            local row = FriendsFrameFriendsScrollFrame.buttons[1]
            assert(row.buttonType == FRIENDS_BUTTON_TYPE_BNET and row.id == 1)
            local _, given, surname, toonName, toonID = BNGetFriendInfo(1)
            assert(given == "Uther" and surname == "" and toonID == 200001)
            local name = row.name:GetText()
            assert(name:find("Uther", 1, true) and name:find("("..toonName..")", 1, true), name)
            assert(row.info:GetText() == "Stormwind City", row.info:GetText())
            assert(row.broadcastMessage:IsShown() and row.broadcastMessage:GetText() == "Raiding tonight")

            FriendsFrameTooltip_Show(row)
            assert(FriendsTooltipHeader:GetText():find("Uther", 1, true))
            assert(FriendsTooltipToon1Name:GetText():find("Paladin", 1, true))
            assert(FriendsTooltipToon1Info:GetText():find("Stormwind City", 1, true))
            assert(BNGetNumFriendToons(1) == 1)
            local focus, toon, client, realm, faction = BNGetFriendToonInfo(1, 1)
            assert(focus == true and toon == toonName and client == "WoW")
            assert(realm == "Stormwind" and PLAYER_FACTION_GROUP[faction] == "Alliance")

            row:Click("RightButton")
            assert(DropDownList1:IsShown(), "Battle.net friend menu")
            CloseDropDownMenus()

            BNSetFriendNote(100001, "tank")
            assert(select(12, BNGetFriendInfoByID(100001)) == "tank")
            assert(BNIsFriend(100001) == true and BNIsSelf(100001) == false)
            assert(BNGetFriendInfo(3) == nil and BNGetToonInfo(200002) == nil)

            A_Admin.SetBattleNetFriendInvite(1, 9, "New Person", "New#1", 1, 100)
            assert(BNGetNumFriendInvites() == 1)
            local invite, first, last = BNGetFriendInviteInfo(1)
            assert(invite == 9 and first == "New" and last == "Person")
        "#,
        );
    });
}

/// The stock lists take the first `numOnline` indices as online.
#[test]
fn wrath_friend_indices_put_online_friends_first_and_the_selection_follows() {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.exec(
        r#"
        BNSetSelectedFriend(1)
        A_Admin.SetBattleNetFriendState(1, true, false, false)
        A_Admin.SetBattleNetFriendState(2, true, true, false)
        assert(BNGetFriendInfo(1) == 100002 and BNGetFriendInfo(2) == 100001)
        assert(BNGetNumFriendToons(1) > 0 and BNGetNumFriendToons(2) == 0)
        assert(BNGetSelectedFriend() == 2, "the selection stays on the account")
        A_Admin.SetBattleNetFriendState(1, false, false, false)
        local total, online = BNGetNumFriends()
        assert(total == 1 and online == 1 and BNGetFriendInfo(1) == 100002)
        assert(BNGetFriendInfo(2) == nil and BNGetSelectedFriend() == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn wrath_battle_net_counts_follow_the_connection() {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.exec(
        r#"
        assert(BNFeaturesEnabled() and BNConnected() and BNFeaturesEnabledAndConnected())
        A_Admin.SetBattleNetFriendInvite(1, 9, "New Person", "New#1", 1, 100)
        assert(BNGetNumFriends() == 2 and BNGetNumFriendInvites() == 1)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().bnet_connection.connected = false;
    env.exec(
        r#"
        assert(BNFeaturesEnabled() and not BNConnected() and not BNFeaturesEnabledAndConnected())
        local total, online = BNGetNumFriends()
        assert(total == 0 and online == 0 and BNGetNumFriendInvites() == 0)
        assert(BNGetFriendInfo(1) == nil and BNGetFriendInfoByID(100001) == 100001)
        "#,
    )
    .unwrap();
}

#[test]
fn wrath_status_broadcast_and_character_blocks_are_stored() {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.exec(
        r#"
        BNSetAFK(true)
        BNSetDND(true)
        local _, _, _, afk, dnd = BNGetInfo()
        assert(afk == false and dnd == true)
        BNSetCustomMessage("Raiding tonight")
        assert(select(3, BNGetInfo()) == "Raiding tonight")

        BNSetToonBlocked(999, true)
        assert(BNGetNumBlockedToons() == 0)
        BNSetToonBlocked(200001, true)
        assert(BNIsToonBlocked(200001) and BNGetNumBlockedToons() == 1)
        BNSetSelectedToonBlock(1)
        local id, name = BNGetBlockedToonInfo(BNGetSelectedToonBlock())
        assert(id == 200001 and name ~= nil)
        BNSetToonBlocked(id, false)
        assert(BNGetSelectedToonBlock() == 0 and BNGetBlockedToonInfo(1) == nil)

        BNSetBlocked(100001, true)
        assert(BNGetNumBlocked() == 1)
        BNReportPlayer(100001, "ABUSE", "spam")

        A_Admin.SetBattleNetFriendOfFriend(100001, 300, "Jaina Proudmoore", false)
        BNRequestFOFInfo(100001)
        local mutual, potential = BNGetNumFOF(100001)
        assert(mutual == 0 and potential == 1)
        local friend, given, surname, isMutual = BNGetFOFInfo(100001, false, true, 1)
        assert(friend == 300 and given == "Jaina" and surname == "Proudmoore" and not isMutual)
        BNSendFriendInviteByID(friend, "hi")
        "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    assert_eq!(
        sim.legacy_bnet.player_reports,
        vec![(100001, "ABUSE".to_string(), "spam".to_string())]
    );
    assert_eq!(sim.bnet_outgoing_friend_requests[0].0, "Jaina Proudmoore");
}

/// The broadcast box, the ignore list and the friends-of-friends window call the account
/// globals only while Battle.net is on.
#[test]
fn wrath_friends_frame_runs_its_battle_net_controls() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        run(
            &env,
            r#"
            ToggleFriendsFrame(1)
            FriendsFrame_CheckBattlenetStatus()
            assert(FriendsFrameBroadcastInput:IsShown())
            FriendsFrameBroadcastInput:SetText("Raiding tonight")
            FriendsFrameBroadcastInput_OnEnterPressed(FriendsFrameBroadcastInput)
            assert(select(3, BNGetInfo()) == "Raiding tonight")
            FriendsFrameBroadcastInput_OnClearPressed(FriendsFrameBroadcastInput)
            assert(select(3, BNGetInfo()) == "")

            BNSetToonBlocked(200001, true)
            ToggleIgnorePanel()
            IgnoreList_Update()
            FriendsFrame_SelectSquelched(SQUELCH_TYPE_BLOCK_TOON, 1)
            IgnoreList_Update()
            FriendsFrameUnsquelchButton:Click()
            assert(BNGetNumBlockedToons() == 0)

            FriendsFriendsFrame_Show(100001)
            assert(FriendsFriendsFrame:IsShown())
            FriendsFriendsFrame_Close()
        "#,
        );
    });
}

#[test]
fn wrath_send_message_button_whispers_the_battle_net_friend() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        // Real ID names have two words; the chat box must keep both.
        env.state().borrow_mut().bnet_friends[0].account_name = "Uther Lightbringer".into();
        run(
            &env,
            r#"
            ToggleFriendsFrame(1)
            FriendsFrame_SelectFriend(FRIENDS_BUTTON_TYPE_BNET, 1)
            FriendsList_Update()
            FriendsFrameSendMessageButton_OnClick(FriendsFrameSendMessageButton)
            local box = ChatEdit_GetActiveWindow()
            ChatEdit_OnUpdate(box, 0)
            assert(box:GetAttribute("chatType") == "BN_WHISPER", box:GetAttribute("chatType"))
            assert(box:GetAttribute("tellTarget") == "Uther Lightbringer")
            box:SetText("see you at eight")
            ChatEdit_SendText(box)
            assert(printed("To ", "Uther Lightbringer", "see you at eight"))
        "#,
        );
        let sim = env.state().borrow();
        let sent = sim.message_log.last().expect("logged whisper");
        assert_eq!(
            (
                sent.kind.as_str(),
                sent.target.as_str(),
                sent.message.as_str()
            ),
            ("bnet_whisper", "100001", "see you at eight")
        );
    });
}

#[test]
fn wrath_invite_dialog_creates_a_conversation_and_slash_commands_use_it() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        add_online_friend(&env);
        run(
            &env,
            r#"
            assert(BNGetConversationInfo(1) == nil and BNGetNumConversationMembers(1) == 0)
            BNConversationInvite_NewConversation(100001, 100003)
            BNConversationInviteDialogInviteButton:Click()
            assert(BNConversationInviteDialog.actionsLocked == true)
        "#,
        );
        process_pending_timers(&env);
        run(
            &env,
            r#"
            assert(BNConversationInviteDialog.actionsLocked == false)
            assert(BNGetNumConversationMembers(1) == 2)
            local account, toon, name = BNGetConversationMemberInfo(1, 2)
            assert(account == 100003 and toon == 200003 and name == "Jaina")
            assert(printed("You joined ", "[11. Conversation]"))

            SlashCmdList["LIST_CHANNEL"]("11")
            assert(printed("[11. Conversation]", "Uther, Jaina"))

            typed("/11 ready")
            SlashCmdList["LEAVE"]("11")
            assert(printed("You left ", "[11. Conversation]"))
            assert(BNGetConversationInfo(1) == nil)
        "#,
        );
        let sim = env.state().borrow();
        let sent = sim.message_log.last().expect("logged conversation message");
        assert_eq!(
            (
                sent.kind.as_str(),
                sent.channel.as_str(),
                sent.message.as_str()
            ),
            ("bnet_conversation", "1", "ready")
        );
    });
}

#[test]
fn wrath_supplied_conversation_accepts_invites_and_is_removed() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        add_online_friend(&env);
        run(
            &env,
            r#"
            A_Admin.SetBattleNetConversation(2, 100001)
            assert(BNGetConversationInfo("2") == true and BNGetNumConversationMembers(2) == 1)
            assert(printed("You joined ", "[12. Conversation]"))
            BNInviteToConversation(2, 100003)
            BNInviteToConversation(2, 100002)
            assert(BNGetNumConversationMembers(2) == 2, "an offline friend cannot join")
            assert(printed("Jaina", "has joined the conversation"))
            assert(BNCreateConversation(100001, 100002) == false)
            A_Admin.SetBattleNetConversation(2)
            assert(BNGetConversationInfo(2) == nil)
        "#,
        );
    });
}

#[test]
fn wrath_removed_friend_leaves_the_conversation() {
    common::with_timeout(90, || {
        let env = load_game_ui();
        add_online_friend(&env);
        run(
            &env,
            r#"
            A_Admin.SetBattleNetConversation(2, 100001, 100003)
            BNRemoveFriend(100003)
            assert(BNGetNumConversationMembers(2) == 1)
            assert(printed("Jaina", "left the conversation"))
            BNRemoveFriend(100001)
            assert(BNGetConversationInfo(2) == nil)
        "#,
        );
    });
}
