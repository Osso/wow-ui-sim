//! The Classic friends panel selects and removes character friends.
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
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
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
    lua_error_output::assert_no_lua_errors("classic friend selection", &stdout, &stderr);
}
