//! The cooldown texts of a spell tooltip, from the client tables and the running cooldowns.
//! See `docs/specs/tooltip-spell-composition.md`.

use wow_ui_sim::c_api::charge_state::SpellChargeState;
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

const FLASH_OF_LIGHT: u32 = 19750;
const DIVINE_SHIELD: u32 = 642;
const HAMMER_OF_JUSTICE: u32 = 853;
const NOW: f64 = 100.0;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!("A_Admin.SetManualClock({NOW})")).unwrap();
    env
}

/// The rows between the name and the description, as `left|right`.
fn detail_rows(env: &WowLuaEnv, spell_id: u32) -> Vec<String> {
    env.exec(&format!("GameTooltip:SetSpellByID({spell_id})"))
        .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let lines = &state.tooltips[&id].lines;
    lines[1..lines.len() - 1]
        .iter()
        .map(|line| {
            let right = line.right_text.clone().unwrap_or_default();
            format!("{}|{right}", line.left_text)
        })
        .collect()
}

fn start_cooldown(env: &WowLuaEnv, spell_id: u32, seconds_left: f64) {
    let cooldown = SpellCooldownState {
        start: NOW + seconds_left - 300.0,
        duration: 300.0,
    };
    let mut state = env.state().borrow_mut();
    state.spell_cooldowns.insert(spell_id, cooldown);
}

#[test]
fn the_full_cooldown_is_that_of_the_spell_or_of_its_category() {
    let env = env();
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), ["5 min cooldown|"]);
    let hammer = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        "45 sec cooldown|"
    } else {
        "1 min cooldown|"
    };
    assert_eq!(detail_rows(&env, HAMMER_OF_JUSTICE), [hammer]);
}

#[test]
fn the_global_cooldown_alone_gives_no_text() {
    let env = env();
    env.state().borrow_mut().gcd = Some((NOW, 1.5));
    assert_eq!(detail_rows(&env, FLASH_OF_LIGHT), ["1.5 sec cast|"]);
}

#[test]
fn the_full_cooldown_is_on_the_right_side_of_the_cast_time() {
    let env = env();
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(DIVINE_SHIELD)
        .or_default()
        .cast_ms = Some(1500);
    assert_eq!(
        detail_rows(&env, DIVINE_SHIELD),
        ["1.5 sec cast|5 min cooldown"]
    );
}

#[test]
fn a_spell_without_a_cast_row_has_no_full_cooldown() {
    let env = env();
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(DIVINE_SHIELD)
        .or_default()
        .attributes_0 = Some(64);
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), Vec::<String>::new());
}

#[test]
fn a_running_cooldown_has_its_own_row_until_it_ends() {
    let env = env();
    start_cooldown(&env, DIVINE_SHIELD, 89.4);
    let left = if ACTIVE.shares_retail_12_api() {
        "Cooldown remaining: 90 sec|"
    } else {
        "Cooldown remaining: 2 min|"
    };
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), ["5 min cooldown|", left]);
    env.exec("A_Admin.AdvanceTime(90)").unwrap();
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), ["5 min cooldown|"]);
}

/// No Wrath spell has charges.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_spell_with_charges_shows_its_recharge_below_the_maximum() {
    let env = env();
    let charges = |current_charges, charge_mod_rate| SpellChargeState {
        current_charges,
        max_charges: 2,
        recharge_start: NOW,
        recharge_duration: 30.0,
        charge_mod_rate,
    };
    let rows = |state| {
        let mut sim = env.state().borrow_mut();
        sim.spell_charges.insert(DIVINE_SHIELD, state);
        drop(sim);
        detail_rows(&env, DIVINE_SHIELD)
    };
    let full = "30 sec recharge|";
    assert_eq!(rows(charges(2, 1.0)), [full]);
    assert_eq!(rows(charges(1, 1.0)), [full, "Recharging: 30 sec|"]);
    assert_eq!(rows(charges(0, 1.0)), [full, "Recharging: 30 sec|"]);
    assert_eq!(rows(charges(1, 2.0)), [full, "Recharging: 15 sec|"]);
}
