#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod selected_game_ui;

#[test]
fn original_cod_confirmation_settles_bag_and_wallet() {
    let env = selected_game_ui::startup();
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_MailFrame'))")
        .unwrap();
    env.exec(include_str!("fixtures/visible_ui_cod.lua"))
        .unwrap();
}
