#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod selected_game_ui;

#[test]
fn original_friend_report_opens_with_the_selected_sender_and_category() {
    let env = selected_game_ui::startup();
    let is_forever = cfg!(feature = "client-wowforever");
    let input = format!(
        "local isForever = {is_forever}\n{}",
        include_str!("fixtures/visible_ui_friend_report.lua")
    );
    env.exec(&input).unwrap();
}
