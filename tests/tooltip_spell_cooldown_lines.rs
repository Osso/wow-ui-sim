//! The cast and cooldown rows of a spell tooltip, from the client tables and the running cooldowns.
//! VERIFIED on Retail and Mists (clean room answer 314), INFERRED on the other clients.
//! See `docs/specs/tooltip-spell-composition.md`.

use wow_ui_sim::c_api::charge_state::SpellChargeState;
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

const FLASH_OF_LIGHT: u32 = 19750;
const DIVINE_SHIELD: u32 = 642;
const HAMMER_OF_JUSTICE: u32 = 853;
const NOW: f64 = 1000.0;
/// The place of the wrapped description in `detail_rows`.
const DESCRIPTION: &str = "description";

/// The global strings of a spell without a cast time.
const INSTANT: &str = if cfg!(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)) {
    "Instant cast"
} else {
    "Instant"
};

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!("A_Admin.SetManualClock({NOW})")).unwrap();
    env
}

/// The rows after the name, as `left|right`.
fn rows_after(env: &WowLuaEnv, script: &str) -> Vec<String> {
    env.exec(script).unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let details = state.tooltips[&id].lines.iter().skip(1);
    details
        .map(|line| {
            if line.wrap {
                return DESCRIPTION.to_owned();
            }
            let right = line.right_text.clone().unwrap_or_default();
            format!("{}|{right}", line.left_text)
        })
        .collect()
}

fn detail_rows(env: &WowLuaEnv, spell_id: u32) -> Vec<String> {
    rows_after(env, &format!("GameTooltip:SetSpellByID({spell_id})"))
}

fn shield_row() -> String {
    format!("{INSTANT}|5 min cooldown")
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
fn an_instant_spell_has_its_full_cooldown_on_the_right_side() {
    let env = env();
    assert_eq!(
        detail_rows(&env, DIVINE_SHIELD),
        [shield_row().as_str(), DESCRIPTION]
    );
    let hammer = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        "45 sec cooldown"
    } else {
        "1 min cooldown"
    };
    assert_eq!(
        detail_rows(&env, HAMMER_OF_JUSTICE)[0],
        format!("{INSTANT}|{hammer}")
    );
}

/// INFERRED: the running global cooldown counts, but it is no full cooldown.
#[test]
fn the_global_cooldown_alone_gives_a_remaining_row_only() {
    let env = env();
    assert_eq!(
        detail_rows(&env, FLASH_OF_LIGHT),
        ["1.5 sec cast|", DESCRIPTION]
    );
    env.state().borrow_mut().gcd = Some((NOW, 1.5));
    assert_eq!(
        detail_rows(&env, FLASH_OF_LIGHT),
        ["1.5 sec cast|", "Cooldown remaining: 2 sec|", DESCRIPTION]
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
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), [DESCRIPTION]);
}

/// The row stays on Retail when only the cast text is hidden.
#[test]
fn a_hidden_cast_text_keeps_the_full_cooldown_on_retail() {
    let env = env();
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(DIVINE_SHIELD)
        .or_default()
        .attributes_13 = Some(33_554_432);
    let expected: &[&str] = if ACTIVE.shares_retail_12_api() {
        &[" |5 min cooldown", DESCRIPTION]
    } else {
        &[DESCRIPTION]
    };
    assert_eq!(detail_rows(&env, DIVINE_SHIELD), expected);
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
    let total = shield_row();
    assert_eq!(
        detail_rows(&env, DIVINE_SHIELD),
        [total.as_str(), left, DESCRIPTION]
    );
    let link = format!("GameTooltip:SetHyperlink('spell:{DIVINE_SHIELD}')");
    assert_eq!(rows_after(&env, &link), [total.as_str(), DESCRIPTION]);
    env.exec("A_Admin.AdvanceTime(90)").unwrap();
    assert_eq!(
        detail_rows(&env, DIVINE_SHIELD),
        [total.as_str(), DESCRIPTION]
    );
}

/// No Wrath spell has charges.
#[cfg(not(feature = "client-wrath"))]
mod charges {
    use super::*;

    const FULL: &str = "1.5 sec cast|30 sec recharge";
    const RECHARGING: &str = "Recharging: 30 sec|";
    const MAXIMUM: &str = "Max 2 Charges|";

    fn set_charges(env: &WowLuaEnv, spell_id: u32, current_charges: u32, max_charges: u32) {
        let charges = SpellChargeState {
            current_charges,
            max_charges,
            recharge_start: NOW,
            recharge_duration: 30.0,
            charge_mod_rate: 1.0,
        };
        let mut state = env.state().borrow_mut();
        state.spell_charges.insert(spell_id, charges);
    }

    /// The rows after the cast row, with the maximum of the charges at the place of this client.
    fn with_maximum(recharge: Option<&str>, remaining: Option<&str>) -> Vec<String> {
        let (before, after) = if ACTIVE.shares_retail_12_api() {
            (Some(MAXIMUM), None)
        } else {
            (None, Some(MAXIMUM))
        };
        [recharge, before, remaining, Some(DESCRIPTION), after]
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn a_spell_with_charges_shows_their_maximum_and_the_recharge_below_it() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 2, 2);
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        assert_eq!(rows[0], FULL);
        assert_eq!(rows[1..], with_maximum(None, None));

        set_charges(&env, FLASH_OF_LIGHT, 1, 2);
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        assert_eq!(rows[0], FULL);
        assert_eq!(rows[1..], with_maximum(Some(RECHARGING), None));
    }

    /// The recharge row already shows this end.
    #[test]
    fn the_recovery_of_the_last_charge_has_no_second_row() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 0, 2);
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        assert_eq!(rows[1..], with_maximum(Some(RECHARGING), None));
    }

    #[test]
    fn a_cooldown_with_another_end_has_its_own_row() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 0, 2);
        start_cooldown(&env, FLASH_OF_LIGHT, 45.0);
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        let remaining = Some("Cooldown remaining: 45 sec|");
        assert_eq!(rows[1..], with_maximum(Some(RECHARGING), remaining));
    }

    #[test]
    fn a_rate_divides_both_recharge_times() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 1, 2);
        env.state()
            .borrow_mut()
            .spell_charges
            .get_mut(&FLASH_OF_LIGHT)
            .unwrap()
            .charge_mod_rate = 2.0;
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        assert_eq!(rows[0], "1.5 sec cast|15 sec recharge");
        assert_eq!(rows[1..], with_maximum(Some("Recharging: 15 sec|"), None));
    }

    /// Its recovery is a cooldown in the cast row.
    #[test]
    fn a_single_charge_has_no_maximum() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 0, 1);
        assert_eq!(
            detail_rows(&env, FLASH_OF_LIGHT),
            ["1.5 sec cast|30 sec cooldown", RECHARGING, DESCRIPTION]
        );
    }

    #[test]
    fn the_longer_of_cooldown_and_recharge_is_the_full_time() {
        let env = env();
        set_charges(&env, DIVINE_SHIELD, 2, 2);
        assert_eq!(detail_rows(&env, DIVINE_SHIELD)[0], shield_row());
    }
}
