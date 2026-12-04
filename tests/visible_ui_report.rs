#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod selected_game_ui;

#[test]
fn original_friend_report_opens_with_the_selected_sender_and_category() {
    let env = selected_game_ui::startup();
    // Use the original pending-invite list in the Friends panel, not the optional Social UI.
    if env
        .eval::<bool>("return C_SocialUI.IsSystemEnabled()")
        .unwrap()
    {
        assert!(env.set_native_cvar("socialUIEnabledClient", "0").unwrap());
    }
    env.exec(include_str!("fixtures/visible_ui_friend_report.lua"))
        .unwrap();
}
