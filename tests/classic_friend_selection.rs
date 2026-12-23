//! The Classic friends panel edits character friends, notes and ignored names.
//! `Blizzard_UIPanels_Game/Classic/FriendsFrame.lua` reads the selection back by index.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

#[test]
fn classic_friends_panel_selects_and_removes_a_character_friend() {
    assert_panel_flow(
        r#"
        ToggleFriendsFrame(1)
        local total = C_FriendList.GetNumFriends()
        assert(FriendsFrame:IsShown() and total >= 2, "the panel lists friends")
        FriendsFrame_SelectFriend(FRIENDS_BUTTON_TYPE_WOW, 2)
        FriendsList_Update()
        assert(C_FriendList.GetSelectedFriend() == 2, "the second friend is selected")
        assert(FriendsFrame.selectedFriend == 2, "the panel reads the selection")

        local clicked
        for _, button in ipairs(FriendsFrameFriendsScrollFrame.buttons) do
            if button:IsShown() and button.buttonType == FRIENDS_BUTTON_TYPE_WOW and button.id == 1 then
                button:Click("LeftButton")
                clicked = true
            end
        end
        assert(clicked and C_FriendList.GetSelectedFriend() == 1, "a click selects the first friend")

        local name = C_FriendList.GetFriendInfoByIndex(1).name
        FriendsFrame_RemoveFriend()
        assert(C_FriendList.GetNumFriends() == total - 1, "the friend is removed")
        assert(not C_FriendList.IsFriend(name), name)
        assert(C_FriendList.GetSelectedFriend() == nil, "the removed friend is not selected")
        "#,
    );
}

#[test]
fn classic_ignore_tab_selects_and_removes_an_ignored_name() {
    assert_panel_flow(
        r#"
        ToggleFriendsFrame(1)
        FriendsTabHeaderTab2:Click()
        assert(IgnoreListFrame:IsShown() and not FriendsFrameUnsquelchButton:IsEnabled(), "an empty ignore list opens")
        assert(C_FriendList.AddIgnore("Spammer"), "the name is ignored")
        IgnoreList_Update()
        assert(FriendsFrameIgnoreButton2.name:GetText() == "Spammer", "the list shows the ignored name")
        assert(C_FriendList.GetSelectedIgnore() == 1, "the panel selects the first ignored name")
        FriendsFrameUnsquelchButton:Click()
        assert(C_FriendList.GetNumIgnores() == 0, "the button removes the ignored name")
        "#,
    );
}

#[test]
fn classic_ignore_tab_unblocks_a_battle_net_account() {
    assert_panel_flow(
        r#"
        local first = C_BattleNet.GetFriendAccountInfo(1)
        local second = C_BattleNet.GetFriendAccountInfo(2)
        ToggleFriendsFrame(1)
        FriendsTabHeaderTab2:Click()
        BNSetBlocked(first.bnetAccountID, true)
        BNSetBlocked(second.bnetAccountID, true)
        assert(BNGetNumBlocked() == 2 and BNIsBlocked(second.bnetAccountID), "both accounts are blocked")
        assert(FriendsFrameIgnoreButton3.name:GetText() == second.accountName, "the list shows the second account")
        FriendsFrameIgnoreButton3:Click()
        assert(BNGetSelectedBlock() == 2, "a click selects the second account")
        FriendsFrameUnsquelchButton:Click()
        assert(not BNIsBlocked(second.bnetAccountID), "the button unblocks the selected account")
        assert(BNIsBlocked(first.bnetAccountID) and BNGetNumBlocked() == 1, "the other account stays blocked")
        assert(not FriendsFrameIgnoreButton3:IsShown(), "the unblocked row is gone")
        FriendsFrame_UnBlock(nil, first.bnetAccountID)
        assert(BNGetNumBlocked() == 0 and not FriendsFrameUnsquelchButton:IsEnabled(), "an empty list disables the button")
        "#,
    );
}

#[test]
fn classic_friend_note_popup_shows_and_saves_the_note() {
    assert_panel_flow(
        r#"
        ToggleFriendsFrame(1)
        local name = C_FriendList.GetFriendInfoByIndex(1).name
        FriendsFrame.NotesID = name
        local dialog = StaticPopup_Show("SET_FRIENDNOTE", name)
        assert(dialog:GetEditBox():GetText() == C_FriendList.GetFriendInfo(name).notes, "the popup shows the saved note")
        dialog:GetEditBox():SetText("met in Stormwind")
        dialog:GetButton1():Click()
        assert(C_FriendList.GetFriendInfo(name).notes == "met in Stormwind", "the popup saves the note")
        assert(C_FriendList.GetFriendInfoByIndex(1).notes == "met in Stormwind", "the list shows the note")
        assert(C_FriendList.GetFriendInfo("Nobody") == nil, "an unknown name has no info")
        "#,
    );
}

fn assert_panel_flow(script: &str) {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors("classic friends panel", &stdout, &stderr);
}
