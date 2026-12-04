#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[test]
fn original_friend_report_opens_with_the_selected_sender_and_category() {
    let env = selected_game_ui::load_selected_game_ui(
        "",
        &["Blizzard_FriendsFrame", "Blizzard_ReportFrame"],
    );
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/visible_ui_friend_report.lua"))
        .unwrap();
}
