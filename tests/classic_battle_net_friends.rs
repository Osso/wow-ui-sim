//! Legacy `BN*` globals behind the stock Mists, Era and Anniversary friends panel.
#![cfg(classic_client_api)]

use wow_ui_sim::loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn load_game_ui() -> WowLuaEnv {
    let ui = crate::common::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .unwrap_or_else(|error| panic!("load {:?}: {error}", addon.toc_path));
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

/// The classic `BNGetInfo` default has no BattleTag, and the stock add-friend and
/// unit-menu paths require one.
const OWN_BATTLE_TAG: &str = r#"BNGetInfo = function() return 1, "Me#1000" end"#;

/// Runs a script with `button(index)`, the Battle.net row of the open friends list.
fn run(env: &WowLuaEnv, script: &str) {
    let prelude = r#"
        local function button(index)
            for _, b in ipairs(FriendsFrameFriendsScrollFrame.buttons) do
                if b:IsShown() and b.buttonType == FRIENDS_BUTTON_TYPE_BNET and b.id == index then
                    return b
                end
            end
            error("no Battle.net row " .. index)
        end
    "#;
    env.exec(&format!("{prelude}\n{script}")).unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

/// Gives the second friend, who has none, a game account.
fn supply_game_account(env: &WowLuaEnv) {
    let friends = &mut env.state().borrow_mut().bnet_friends;
    let mut account = friends[0].game_accounts[0].clone();
    account.game_account_id = 200003;
    friends[1].game_accounts.push(account);
}

/// The stock lists take the first `numOnline` indices as online.
#[test]
fn friend_indices_put_online_friends_first_and_the_selection_follows() {
    let env = WowLuaEnv::new().expect("Lua environment");
    // The setter changes only the game accounts that a friend has.
    supply_game_account(&env);
    env.exec(
        r#"
        BNSetSelectedFriend(1)
        A_Admin.SetBattleNetFriendState(1, true, false, false)
        A_Admin.SetBattleNetFriendState(2, true, true, false)
        assert(BNGetFriendInfo(1) == 100002 and BNGetFriendInfo(2) == 100001)
        assert(BNGetFriendIndex(100002) == 1 and BNGetFriendIndex(100001) == 2)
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
fn account_info_returns_the_supplied_local_account() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        assert(select(3, BNGetInfo()) == 0)
        A_Admin.SetBattleNetLocalAccountID(7)
        assert(select(3, BNGetInfo()) == 7 and BNIsSelf(7))
        "#,
    )
    .unwrap();
}

/// Clean-room answer 197: the 22 game-account values and an offline friend.
#[test]
fn game_account_info_has_the_native_types_with_and_without_wow_data() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r##"
        assert(select("#", BNGetFriendGameAccountInfo(1, 1)) == 22)
        local info = { BNGetFriendGameAccountInfo(1, 1) }
        assert(info[9] == "" and type(info[11]) == "string", tostring(info[11]))
        assert(info[20]:find("^Player%-") and type(info[21]) == "number")

        assert(BNGetNumFriendGameAccounts(2) == 0)
        assert(select("#", BNGetFriendGameAccountInfo(2, 1)) == 0)
        local character, gameAccount, client, online = select(5, BNGetFriendInfo(2))
        assert(character == nil and gameAccount == nil and client == nil and online == false)
        "##,
    )
    .unwrap();
    for account in &mut env.state().borrow_mut().bnet_friends[0].game_accounts {
        account.client_program = "S2".into();
    }
    env.exec(
        r##"
        local info = { BNGetFriendGameAccountInfo(1, 1) }
        for _, position in ipairs({ 2, 4, 6, 7, 8, 9, 10, 11, 22 }) do
            assert(info[position] == "", position .. ": " .. tostring(info[position]))
        end
        assert(info[3] == "S2" and info[5] == 0 and info[21] == 0 and info[20] == nil)
        "##,
    )
    .unwrap();
}

#[test]
fn friends_list_and_tooltip_show_the_supplied_friends() {
    let env = load_game_ui();
    run(
        &env,
        r#"
        ToggleFriendsFrame(1)
        FriendsList_Update(true)
        local uther = C_BattleNet.GetFriendAccountInfo(1)
        local character = uther.gameAccountInfo.characterName
        local online = button(1).name:GetText()
        assert(online:find(uther.accountName, 1, true) and online:find(character, 1, true), online)
        local offline = button(2).name:GetText()
        assert(offline:find("Thrall", 1, true) and not offline:find("(", 1, true), offline)

        FriendsFrameTooltip_Show(button(1))
        local area = FriendsTooltipGameAccount1Info:GetText()
        assert(area == uther.gameAccountInfo.richPresence, tostring(area))
        FriendsFrameTooltip_Show(button(2))
        assert(not FriendsTooltipGameAccount1Info:IsShown(), "an offline friend has no game account")

        assert(BNGetNumFriendGameAccounts(2) == 0 and BNGetFriendInfo(3) == nil)
        local guid = FriendsFrame_GetPlayerGUIDFromIndex(1)
        assert(guid and guid:find("^Player%-"), tostring(guid))
        local name, _, relationship = SocialQueueUtil_GetRelationshipInfo(guid)
        assert(name == uther.accountName and relationship == "bnfriend", tostring(name))
        "#,
    );
}

#[test]
fn pending_invites_are_accepted_and_blocked() {
    let env = load_game_ui();
    run(
        &env,
        r#"
        ToggleFriendsFrame(1)
        SetCVar("friendInvitesCollapsed", false)
        A_Admin.SetBattleNetFriendInvite(1, 501, "First", "First#5", 1, 123)
        FriendsList_Update(true)
        local invite = FriendsFrameFriendsScrollFrame.invitePool:EnumerateActive()()
        assert(invite.Name:GetText() == "First" and invite.inviteID == 501)
        invite.AcceptButton:Click()
        assert(BNGetNumFriendInvites() == 0 and BNIsFriend(501))

        A_Admin.SetBattleNetFriendInvite(1, 502, "Second", "Second#6", 1, 456)
        StaticPopup_Show("CONFIRM_BLOCK_INVITES", "Second", nil, 502):GetButton1():Click()
        assert(BNGetNumFriendInvites() == 0 and BNIsBlocked(502) and not BNIsFriend(502))
        "#,
    );
}

#[test]
fn popups_save_the_note_and_remove_the_friend() {
    let env = load_game_ui();
    run(
        &env,
        r#"
        ToggleFriendsFrame(1)
        local first = C_BattleNet.GetFriendAccountInfo(1).bnetAccountID
        local second = C_BattleNet.GetFriendAccountInfo(2).bnetAccountID
        FriendsFrame.NotesID = first
        local dialog = StaticPopup_Show("SET_BNFRIENDNOTE", "Uther")
        dialog:GetEditBox():SetText("tank")
        dialog:GetButton1():Click()
        assert(select(13, BNGetFriendInfoByID(first)) == "tank")

        StaticPopup_Show("CONFIRM_REMOVE_BN_FRIEND", "Thrall", nil, second):GetButton1():Click()
        assert(not BNIsFriend(second) and BNGetNumFriends() == 1)
        "#,
    );
}

#[test]
fn player_links_tell_friends_and_skip_the_local_account() {
    let env = load_game_ui();
    run(
        &env,
        r#"
        local tells, menus = {}, 0
        hooksecurefunc(ChatFrameUtil, "SendBNetTell", function(name) tells[#tells + 1] = name end)
        hooksecurefunc("FriendsFrame_ShowBNDropdown", function() menus = menus + 1 end)
        local function click(id, mouse)
            SetItemRef("BNplayer:Uther:" .. id .. ":0:BN_WHISPER:Uther", "[Uther]", mouse, ChatFrame1)
        end
        click(100001, "LeftButton")
        assert(tells[1] == "Uther", tostring(tells[1]))
        click(100001, "RightButton")
        assert(menus == 1, "another account opens its menu")
        A_Admin.SetBattleNetLocalAccountID(100001)
        click(100001, "RightButton")
        assert(menus == 1, "the local account has no menu")

        A_Admin.SetBattleNetFriendInvite(1, 501, "First", "First#5", 1, 123)
        click(501, "LeftButton")
        assert(tells[2] == "First", tostring(tells[2]))
        "#,
    );
}

#[test]
fn add_friend_and_friends_of_friends_record_requests() {
    let env = load_game_ui();
    env.exec(OWN_BATTLE_TAG).unwrap();
    run(
        &env,
        r#"
        ToggleFriendsFrame(1)
        AddFriendFrame.BNconnected = true
        AddFriendNameEditBox:SetText("Jaina#1234")
        AddFriendNoteEditBox:SetText("from the raid")
        AddFriendFrame_Accept()

        A_Admin.SetBattleNetFriendOfFriend(100001, 900, "Arthas", false)
        A_Admin.SetBattleNetFriendOfFriend(100001, 901, "Muradin", true)
        FriendsFriendsFrame_Show(100001)
        assert(FriendsFriendsButton1.name:GetText() == "Arthas", FriendsFriendsButton1.name:GetText())
        assert(not FriendsFriendsButton2:IsEnabled(), "a mutual friend cannot be requested")
        FriendsFriendsButton1:Click()
        FriendsFriendsFrame_SendRequest()
        "#,
    );
    let state = env.state().borrow();
    let sent: Vec<_> = state
        .bnet_outgoing_friend_requests
        .iter()
        .map(|(name, note)| (name.as_str(), note.as_str()))
        .collect();
    assert_eq!(sent, [("Jaina#1234", "from the raid"), ("Arthas", "")]);
}

const SEND_BATTLE_TAG_INVITE_SCRIPT: &str = r##"
A_Admin.SetPartySize(1)
A_Admin.SetPartyMember(1, "Jaina", 8, 60)
local payload
local listener = CreateFrame("Frame")
listener:RegisterEvent("BATTLETAG_INVITE_SHOW")
listener:SetScript("OnEvent", function(_, _, ...) payload = { select("#", ...), ... } end)
UnitPopupAddBtagFriendButtonMixin:OnClick({ unit = "party1" })
assert(payload[1] == 1 and payload[2] == "Jaina", "one string, the character name")
assert(BattleTagInviteFrame:IsShown() and BattleTagInviteFrame.BattleTag:GetText() == "Jaina")
for _, child in ipairs({ BattleTagInviteFrame:GetChildren() }) do
    if child:IsObjectType("Button") and child:GetText() == SEND_REQUEST then
        child:Click()
    end
end
assert(not BattleTagInviteFrame:IsShown(), "the send button closes the frame")
UnitPopupAddGuildBtagFriendButtonMixin:OnClick({ name = "Muradin" })
assert(BattleTagInviteFrame.BattleTag:GetText():find("Muradin", 1, true))
BNCheckBattleTagInviteToUnit("player")
"##;

#[test]
fn unit_menus_offer_and_send_a_battle_tag_invite() {
    let env = load_game_ui();
    env.exec(OWN_BATTLE_TAG).unwrap();
    run(&env, SEND_BATTLE_TAG_INVITE_SCRIPT);
    assert_sent_and_offered_invite(&env);
}

fn assert_sent_and_offered_invite(env: &WowLuaEnv) {
    let state = env.state().borrow();
    let sent = &state.bnet_outgoing_friend_requests;
    assert_eq!(sent.len(), 1, "only the sent invite is recorded: {sent:?}");
    assert_eq!(sent[0].0, "Jaina");
    let offered = state.legacy_bnet.battle_tag_target.as_deref();
    assert!(
        offered.is_some_and(|name| name.contains("Muradin")),
        "{offered:?}"
    );
}

#[test]
fn travel_pass_and_summon_record_requests() {
    let env = load_game_ui();
    run(
        &env,
        r#"
        ToggleFriendsFrame(1)
        FriendsList_Update(true)
        assert(BNGetFriendIndex(100001) == 1)
        local account = select(6, BNGetFriendInfo(1))
        GetDisplayedInviteType = function() return "REQUEST_INVITE" end
        FriendsFrame_InviteOrRequestToJoin(select(20, BNGetGameAccountInfo(account)), account)
        FriendsFrame_ClickSummonButton(button(1).summonButton)
        "#,
    );
    let state = env.state().borrow();
    assert_eq!(state.legacy_bnet.group_invite_requests, [200001]);
    assert_eq!(state.legacy_bnet.summon_requests, [100001]);
}
