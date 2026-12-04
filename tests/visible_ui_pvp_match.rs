#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

fn battlefield() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/visible_ui_pvp_setup.lua"))
        .unwrap();
    env
}

#[test]
fn original_damage_header_reorders_the_populated_scoreboard() {
    let stage = if cfg!(feature = "client-wowforever") {
        3
    } else {
        5
    };
    let input = format!(
        "local stage = {stage}\n{}",
        include_str!("fixtures/visible_ui_pvp_sort.lua")
    );
    battlefield().exec(&input).unwrap();
}

#[test]
fn original_match_results_show_both_winners_after_the_live_board() {
    battlefield()
        .exec(include_str!("fixtures/visible_ui_pvp_results.lua"))
        .unwrap();
}
