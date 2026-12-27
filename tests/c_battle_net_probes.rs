//! Tests for `C_BattleNet` probes backed by `SimState.bnet_friends`.

use wow_ui_sim::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BnetFriend, BnetGameAccount};

#[cfg(feature = "client-wowforever")]
use std::fs;

/// Wrath has no API documentation; the simulator keeps its older name there.
const GAME_ACCOUNT_COUNT: &str = if cfg!(feature = "client-wrath") {
    "GetFriendNumAccounts"
} else {
    "GetFriendNumGameAccounts"
};

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(feature = "client-wowforever")]
fn load_bnet_show_toast(env: &WowLuaEnv) {
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join("Blizzard_BNet/Mainline/BNet.lua");
    let source = fs::read_to_string(&path).unwrap();
    let start = source.find("function BNToastMixin:ShowToast()").unwrap();
    let body = &source[start..];
    let end = body.find("\nfunction BNToastMixin:").unwrap();
    env.exec(&body[..end])
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

#[cfg(feature = "client-wowforever")]
const BNET_OFFLINE_TOAST_FIXTURE: &str = r#"
local function line()
    return {
        Hide = function(self) self.shown = false end,
        Show = function(self) self.shown = true end,
        SetText = function(self, text) self.text = text end,
        SetFormattedText = function(self, text, ...) self.text = string.format(text, ...) end,
        SetTextColor = function() end,
        IsShown = function(self) return self.shown end,
        SetPoint = function() end,
    }
end
tremove = table.remove
BN_TOAST_TYPE_OFFLINE, BN_TOAST_OFFLINE = "offline", "Offline"
FRIENDS_BNET_NAME_COLOR = { WrapTextInColorCode = function(_, text) return "friend:" .. text end }
FRIENDS_GRAY_COLOR = { r = 0.5, g = 0.5, b = 0.5 }
SOUNDKIT = { UI_BNET_TOAST = 1 }
PlaySound, AlertFrame_ShowNewAlert = function() end, function() end
BNToastMixin = {
    BNToasts = { { toastType = "offline", toastData = 100001 } },
    TopLine = line(), MiddleLine = line(), BottomLine = line(), DoubleLine = line(),
    IconTexture = { SetTexCoord = function() end },
    SetHeight = function() end,
}
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn bnet_offline_toast_reads_friend_account_by_id() {
    let env = env();
    crate::common::load_color_globals(&env);
    env.exec(BNET_OFFLINE_TOAST_FIXTURE).unwrap();
    load_bnet_show_toast(&env);
    env.exec("BNToastMixin:ShowToast()")
        .expect("original offline toast consumer must resolve its account ID");
    let (top, bottom): (String, String) = env
        .eval("return BNToastMixin.TopLine.text, BNToastMixin.BottomLine.text")
        .unwrap();
    assert_eq!(top, "friend:Uther");
    assert_eq!(bottom, "Offline");
    let uther = crate::common::bnet_friend_index(&env, "Uther");
    let (count, character_name): (i32, String) = env
        .eval(&format!(
            "return C_BattleNet.GetFriendNumGameAccounts({uther}), C_BattleNet.GetFriendGameAccountInfo({uther}, 1).characterName"
        ))
        .unwrap();
    assert_eq!(count, 2);
    assert_eq!(character_name, "Uther");
}

#[test]
fn get_num_friends_returns_seeded_count() {
    let env = env();
    let count: i32 = env.eval("return (BNGetNumFriends())").unwrap();
    assert_eq!(count, 2, "two seeded friends");
}

#[test]
fn get_friend_account_info_returns_table_for_valid_index() {
    let env = env();
    let uther = crate::common::bnet_friend_index(&env, "Uther");
    let (battle_tag, account_name, is_friend, is_battle_tag): (String, String, bool, bool) = env
        .eval(&format!(
            r#"
            local info = C_BattleNet.GetFriendAccountInfo({uther})
            return info.battleTag, info.accountName, info.isFriend, info.isBattleTagFriend
            "#
        ))
        .unwrap();
    assert_eq!(battle_tag, "Uther#1000");
    assert_eq!(account_name, "Uther");
    assert!(is_friend);
    assert!(is_battle_tag);
}

#[test]
fn get_friend_account_info_returns_nested_game_account() {
    let env = env();
    let uther = crate::common::bnet_friend_index(&env, "Uther");
    let (character_name, realm_name, class_id, level, faction): (String, String, i32, i32, String) =
        env.eval(&format!(
            r#"
            local info = C_BattleNet.GetFriendAccountInfo({uther})
            local ga = info.gameAccountInfo
            return ga.characterName, ga.realmName, ga.classID, ga.characterLevel, ga.factionName
            "#
        ))
        .unwrap();
    assert_eq!(character_name, "Uther");
    assert_eq!(realm_name, "Stormwind");
    assert_eq!(class_id, 2, "Paladin");
    assert_eq!(level, DEFAULT_MAX_PLAYER_LEVEL.min(70));
    assert_eq!(faction, "Alliance");
}

#[test]
fn get_friend_account_info_returns_nil_for_index_zero() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_BattleNet.GetFriendAccountInfo(0) == nil")
        .unwrap();
    assert!(is_nil, "index 0 is out of range");
}

#[test]
fn get_friend_account_info_returns_nil_for_out_of_range_index() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_BattleNet.GetFriendAccountInfo(999) == nil")
        .unwrap();
    assert!(is_nil, "index beyond list length returns nil");
}

#[test]
fn get_account_info_by_guid_found() {
    let env = env();
    let (battle_tag, bnet_id): (String, i32) = env
        .eval(
            r#"
            local info = C_BattleNet.GetAccountInfoByGUID("BNet-0-100001")
            return info.battleTag, info.bnetAccountID
            "#,
        )
        .unwrap();
    assert_eq!(battle_tag, "Uther#1000");
    assert_eq!(bnet_id, 100001);
}

/// The unit menus and the social queue pass the GUID of a character.
#[test]
fn a_character_guid_finds_the_friend_and_that_game_account() {
    let env = env();
    env.exec(
        r#"
        local second = C_BattleNet.GetGameAccountInfoByGUID("Player-1-00000002")
        local info = C_BattleNet.GetAccountInfoByGUID("Player-1-00000002")
        assert(info.bnetAccountID == 100001)
        assert(info.gameAccountInfo.gameAccountID == second.gameAccountID)
        assert(info.gameAccountInfo.characterName == second.characterName)
        assert(C_BattleNet.GetAccountInfoByGUID("Player-1-UNKNOWN") == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn get_account_info_by_guid_not_found_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval(r#"return C_BattleNet.GetAccountInfoByGUID("BNet-0-UNKNOWN") == nil"#)
        .unwrap();
    assert!(is_nil);
}

#[test]
fn get_game_account_info_by_guid_found() {
    let env = env();
    let (character_name, is_online, client): (String, bool, String) = env
        .eval(
            r#"
            local ga = C_BattleNet.GetGameAccountInfoByGUID("Player-1-00000001")
            return ga.characterName, ga.isOnline, ga.clientProgram
            "#,
        )
        .unwrap();
    assert_eq!(character_name, "Uther");
    assert!(is_online);
    assert_eq!(client, "WoW");
}

#[test]
fn get_game_account_info_by_guid_not_found_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval(r#"return C_BattleNet.GetGameAccountInfoByGUID("Player-0-DEADBEEF") == nil"#)
        .unwrap();
    assert!(is_nil);
}

#[test]
fn get_friend_num_accounts_returns_correct_count() {
    let env = env();
    let uther = crate::common::bnet_friend_index(&env, "Uther");
    let thrall = crate::common::bnet_friend_index(&env, "Thrall");
    let (first, second, out_of_range): (i32, i32, i32) = env
        .eval(&format!(
            r#"
            return C_BattleNet.{GAME_ACCOUNT_COUNT}({uther}),
                   C_BattleNet.{GAME_ACCOUNT_COUNT}({thrall}),
                   C_BattleNet.{GAME_ACCOUNT_COUNT}(99)
            "#
        ))
        .unwrap();
    assert_eq!(first, 2, "Uther has two game accounts");
    assert_eq!(second, 0, "Thrall is offline with no game accounts");
    assert_eq!(out_of_range, 0, "out-of-range returns 0");
}

#[test]
fn bnet_friends_reflect_sim_state_mutation() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.bnet_friends.clear();
        state.bnet_friends.push(BnetFriend {
            friend_index: 1,
            bnet_account_guid: "BNet-0-999".into(),
            bnet_account_id: 999,
            battle_tag: "Custom#9999".into(),
            account_name: "Custom".into(),
            note: String::new(),
            custom_title_friend_name: None,
            friend_tags: Vec::new(),
            custom_message: String::new(),
            custom_message_time: 0,
            appear_offline: false,
            is_battle_tag_friend: true,
            friend_level: 1,
            is_friend: true,
            is_favorite: false,
            is_afk: false,
            is_dnd: false,
            last_online_time: 0,
            raf_link_type: 0,
            game_accounts: vec![BnetGameAccount {
                wow_account_guid: "Player-9-00000099".into(),
                game_account_id: 9001,
                character_name: "CustomChar".into(),
                surname: String::new(),
                name_separator: wow_ui_sim::lua_api::state::CharacterNameSeparator::Hyphen,
                realm_name: "Test".into(),
                realm_display_name: "Test".into(),
                realm_id: 9,
                class_id: 5,
                class_name: "Priest".into(),
                character_level: 60,
                area_name: "Test Zone".into(),
                is_online: true,
                is_game_afk: false,
                is_game_busy: false,
                client_program: "WoW".into(),
                faction_name: "Alliance".into(),
                race_name: "Night Elf".into(),
                rich_presence: String::new(),
                can_summon: false,
                is_in_current_region: true,
                has_focus: false,
                wow_project_id: 1,
                timerunning_season_id: 0,
                region_id: 1,
                player_guid: String::new(),
            }],
        });
    }
    let (count, tag, char_name, num_accounts): (i32, String, String, i32) = env
        .eval(&format!(
            r#"
            local info = C_BattleNet.GetFriendAccountInfo(1)
            return (BNGetNumFriends()),
                   info.battleTag,
                   info.gameAccountInfo.characterName,
                   C_BattleNet.{GAME_ACCOUNT_COUNT}(1)
            "#
        ))
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(tag, "Custom#9999");
    assert_eq!(char_name, "CustomChar");
    assert_eq!(num_accounts, 1);
}

/// `UnitPopupSharedUtil.GetBNetAccountInfo` asks for the account of the menu's unit.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_shipped_player_is_not_a_battle_net_friend() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        assert(C_BattleNet.GetAccountInfoByGUID(UnitGUID("player")) == nil)
        assert(C_BattleNet.GetAccountInfoByGUID("Player-1-00000100").bnetAccountID == 100001)
        "#,
    )
    .unwrap();
}

/// `FriendsFrame_BattlenetInviteByIndex` and the unit menu pass `playerGuid` on.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_player_guid_of_each_game_account_finds_its_friend() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local friend = C_BattleNet.GetAccountInfoByID(100001)
        for i, expected in ipairs({ "Player-1-00000100", "Player-1-00000002" }) do
            local account = C_BattleNet.GetGameAccountInfoByID(200000 + i)
            assert(account.playerGuid == expected, tostring(account.playerGuid))
            assert(account.playerGuid ~= UnitGUID("player"))
            local found = C_BattleNet.GetAccountInfoByGUID(account.playerGuid)
            assert(found.bnetAccountID == friend.bnetAccountID)
            assert(found.gameAccountInfo.gameAccountID == account.gameAccountID)
        end
        "#,
    )
    .unwrap();
}
