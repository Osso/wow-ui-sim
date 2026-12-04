#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[test]
fn original_reincarnation_button_revives_only_with_a_usable_option() {
    let env = selected_game_ui::load_selected_game_ui(
        "A_Admin.SetPlayerClass(7)",
        &["Blizzard_StaticPopup_Game", "Blizzard_Game"],
    );
    env.exec(include_str!("fixtures/visible_ui_self_resurrect.lua"))
        .unwrap();
}
