#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

fn run_slash_case(input: &str, commands: &str) {
    let env = selected_game_ui::load_selected_game_ui(input, &["Blizzard_ChatFrameBase"]);
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!(
        "{}\n{}",
        include_str!("fixtures/visible_ui_slash.lua"),
        commands
    ))
    .unwrap();
}

#[test]
fn original_afk_toggles_outside_a_rated_deserter_match() {
    run_slash_case("", include_str!("fixtures/visible_ui_afk.lua"));
}

#[test]
fn original_startattack_selects_the_requested_enemy() {
    run_slash_case("", include_str!("fixtures/visible_ui_startattack.lua"));
}

#[test]
fn original_cast_submits_spell_name_and_numeric_text() {
    run_slash_case(
        "A_Admin.SetPlayerClass(2)",
        include_str!("fixtures/visible_ui_cast.lua"),
    );
}
