#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[test]
fn original_cod_confirmation_settles_bag_and_wallet() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MailFrame"]);
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/visible_ui_cod.lua"))
        .unwrap();
}
