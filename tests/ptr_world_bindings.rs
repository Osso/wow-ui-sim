//! PTR runs the bodies of its own `Blizzard_FrameXML/Bindings_Standard.xml`.
//! ENTER is covered by `chat_enter_binding.rs`.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn default_keys_run_the_bodies_of_the_ptr_binding_file() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        env.set_display_size(1920.0, 1080.0).expect("display input");
        crate::edit_mode_restart::load_whole_game_ui(&env);
        assert_l_runs_the_group_finder_body(&env);
        assert_o_opens_the_friends_panel(&env);
        assert_a_number_key_holds_its_action_button(&env);
    }
}

/// Only the file's TOGGLEGROUPFINDER body calls `ToggleGroupFinderFrame`.
fn assert_l_runs_the_group_finder_body(env: &WowLuaEnv) {
    env.exec(
        "GroupFinderToggles = 0; \
         hooksecurefunc('ToggleGroupFinderFrame', function() \
             GroupFinderToggles = GroupFinderToggles + 1 \
         end)",
    )
    .expect("observe the group finder toggle");
    env.send_key_press("L", None).expect("L key press");
    env.exec(
        "assert(GroupFinderToggles == 1, GroupFinderToggles); \
         assert(PVEFrame:IsShown(), 'L opens the group finder')",
    )
    .expect("L runs the PTR body");
}

fn assert_o_opens_the_friends_panel(env: &WowLuaEnv) {
    env.send_key_press("O", None).expect("O key press");
    env.exec("assert(FriendsFrame:IsShown(), 'O opens the friends panel')")
        .expect("O runs the PTR body");
}

fn assert_a_number_key_holds_its_action_button(env: &WowLuaEnv) {
    env.exec(
        "A_Admin.SetActionSlot(1, 19750); \
         assert(ActionButton1:GetButtonState() == 'NORMAL')",
    )
    .expect("action slot");
    env.send_key_down("1", None).expect("press 1");
    env.exec("assert(ActionButton1:GetButtonState() == 'PUSHED', 'held 1 pushes the button')")
        .expect("key down runs ActionButtonDown");
    env.send_key_up("1");
    env.exec("assert(ActionButton1:GetButtonState() == 'NORMAL', 'release lets it go')")
        .expect("key up runs ActionButtonUp");
}
