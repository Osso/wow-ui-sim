//! The primary power of a class: player, party, target and the stock windows that show it.
//! Spec: `docs/specs/unit-primary-power.md`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const HUNTER: i32 = 3;

fn hunter_power() -> (i32, &'static str) {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => (2, "FOCUS"),
        _ => (0, "MANA"),
    }
}

/// The class is chosen before the UI loads, as for a character that logs in.
fn startup_game_as_hunter() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().select_player_class(HUNTER);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

fn power_of(env: &WowLuaEnv, unit: &str) -> (i32, String) {
    env.eval(&format!("return UnitPowerType('{unit}')"))
        .unwrap()
}

#[test]
fn a_hunter_has_the_power_of_the_client_as_player_party_member_and_target() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "A_Admin.SetPlayerClass({HUNTER}); A_Admin.SetPartySize(1); \
         A_Admin.SetPartyMember(1, 'Rexxar', {HUNTER}, 20); A_Admin.SetTarget('Nathanos', 20, {HUNTER}, false)"
    ))
    .unwrap();
    let (power_type, token) = hunter_power();
    for unit in ["player", "party1", "target"] {
        assert_eq!(
            power_of(&env, unit),
            (power_type, token.to_string()),
            "{unit}"
        );
    }
}

#[test]
fn the_player_as_his_own_target_keeps_the_name_of_his_power() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPlayerClass(1); TargetUnit('player')")
        .unwrap();
    assert_eq!(power_of(&env, "target"), (1, "RAGE".to_string()));
}

/// Without this, the amount goes to a second pool that no bar shows.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn an_amount_of_runic_power_is_the_primary_power_of_a_death_knight() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPlayerClass(6); A_Admin.SetPlayerPower(40, 100, 6)")
        .unwrap();
    let power: (i32, i32) = env
        .eval("return UnitPower('player'), UnitPower('player', 6)")
        .unwrap();
    assert_eq!(power, (40, 40));
}

#[test]
fn the_player_bar_shows_the_power_of_a_hunter() {
    let env = startup_game_as_hunter();
    let power_type: i32 = env.eval("return PlayerFrame.manabar.powerType").unwrap();
    assert_eq!(power_type, hunter_power().0);
}

/// Only the Forever window has a line for the power.
#[cfg(feature = "client-wowforever")]
#[test]
fn the_character_window_names_the_power_of_a_hunter() {
    let env = startup_game_as_hunter();
    env.exec("ToggleCharacter('PaperDollFrame')").unwrap();
    let label: String = env.eval(CHARACTER_WINDOW_POWER).unwrap();
    assert_eq!(label, "Mana");
}

/// The visible line of the stock window that has the maximum power as its number.
#[cfg(feature = "client-wowforever")]
const CHARACTER_WINDOW_POWER: &str = r#"
    local names = { [MANA] = true, [FOCUS] = true }
    local frame = EnumerateFrames()
    while frame do
        local label = frame:IsVisible() and frame.Label
        if label and label.GetText and frame.numericValue == UnitPowerMax('player') then
            local name = (label:GetText() or ''):gsub(':$', '')
            if names[name] then return name end
        end
        frame = EnumerateFrames(frame)
    end
    return 'no power line'
"#;
