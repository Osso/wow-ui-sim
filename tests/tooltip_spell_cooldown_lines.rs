//! The cast and cooldown rows of a spell tooltip, from the client tables and the running cooldowns.
//! VERIFIED on Retail and Mists (clean room answer 314), INFERRED on the other clients.
//! See `docs/specs/tooltip-spell-composition.md`.

use crate::common::spell_tooltip::{DESCRIPTION, mana_cost_text, rows_after_name, set_spell};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

const FLASH_OF_LIGHT: u32 = 19750;
const DIVINE_SHIELD: u32 = 642;
const HAMMER_OF_JUSTICE: u32 = 853;
const NOW: f64 = 1000.0;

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
    let env = crate::common::env_with_tooltip_data();
    env.exec(&format!("A_Admin.SetManualClock({NOW})")).unwrap();
    // The stock GlobalStrings.lua:6919 of Wrath is not loaded here.
    #[cfg(feature = "client-wrath")]
    env.exec(&format!("SPELL_CAST_TIME_INSTANT = '{INSTANT}'"))
        .unwrap();
    env
}

/// The rows from the cast row on. The row of the cost and the range has its own tests: empty host
/// texts hide it.
fn rows_without_cost(env: &WowLuaEnv, spell_id: u32, script: &str) -> Vec<String> {
    {
        let mut state = env.state().borrow_mut();
        let input = state.spell_tooltip_inputs.entry(spell_id).or_default();
        input.cost = Some(String::new());
        input.ranges = vec![String::new()];
    }
    rows_after_name(env, script)
}

fn detail_rows(env: &WowLuaEnv, spell_id: u32) -> Vec<String> {
    rows_without_cost(env, spell_id, &set_spell(spell_id))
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
fn the_cost_has_its_own_row_before_the_cast_row() {
    let env = env();
    env.exec("A_Admin.SetPlayerPower(100000, 100000, 0)")
        .unwrap();
    let cost = format!("{}|10 yd range", mana_cost_text(&env, HAMMER_OF_JUSTICE));
    let rows = rows_after_name(&env, &set_spell(HAMMER_OF_JUSTICE));
    assert_eq!(rows[0], cost);
    assert!(rows[1].starts_with(INSTANT), "{rows:?}");
    let link = format!("GameTooltip:SetHyperlink('spell:{HAMMER_OF_JUSTICE}')");
    assert_eq!(rows_after_name(&env, &link)[0], cost);
}

#[test]
fn a_spell_without_a_cost_starts_with_the_cast_row() {
    const HEARTHSTONE: u32 = 8690;
    let rows = rows_after_name(&env(), &set_spell(HEARTHSTONE));
    assert!(rows[0].starts_with("10 sec cast|"), "{rows:?}");
}

/// All costs of Flash of Light need an aura of a specialization.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_cost_with_an_aura_shows_only_with_that_aura() {
    const RETRIBUTION_AURA: u32 = 137_027;
    let env = env();
    env.exec("A_Admin.ClearBuffs() A_Admin.SetPlayerPower(100000, 100000, 0)")
        .unwrap();
    let set_flash_of_light = set_spell(FLASH_OF_LIGHT);
    assert_eq!(
        rows_after_name(&env, &set_flash_of_light)[..2],
        ["40 yd range|", "1.5 sec cast|"]
    );
    env.exec(&format!(
        "A_Admin.AddBuff({RETRIBUTION_AURA}, 'Specialization', 135873, 0, 0, 'player')"
    ))
    .unwrap();
    let cost = format!("{}|40 yd range", mana_cost_text(&env, FLASH_OF_LIGHT));
    assert_eq!(
        rows_after_name(&env, &set_flash_of_light)[..2],
        [cost.as_str(), "1.5 sec cast|"]
    );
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

/// INFERRED: the running global cooldown counts, but it is no full cooldown. 1.2 seconds go up to 2.
#[test]
fn the_global_cooldown_alone_gives_a_remaining_row_only() {
    let env = env();
    assert_eq!(
        detail_rows(&env, FLASH_OF_LIGHT),
        ["1.5 sec cast|", DESCRIPTION]
    );
    env.state().borrow_mut().gcd = Some((NOW, 1.2));
    assert_eq!(
        detail_rows(&env, FLASH_OF_LIGHT),
        ["1.5 sec cast|", "Cooldown remaining: 2 sec|", DESCRIPTION]
    );
}

/// The left text of the cast row of a spell with one rule in the client data.
fn cast_text(env: &WowLuaEnv, spell_id: u32) -> String {
    let rows = detail_rows(env, spell_id);
    rows[0].split('|').next().unwrap().to_owned()
}

#[test]
fn a_channeled_spell_has_the_channel_text() {
    const TRANQUILITY: u32 = 740;
    let env = env();
    assert_eq!(cast_text(&env, TRANQUILITY), "Channeled");
    // Mind Control is channeled after a cast time. The cast time shows.
    assert!(cast_text(&env, 605).ends_with(" sec cast"));
}

/// The client text of Attack is empty on Forever, Era and Anniversary, so it has no row there.
#[test]
fn an_attack_spell_has_no_cast_row() {
    let has_text = !cfg!(any(
        feature = "client-wowforever",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    let expected: &[&str] = if has_text { &[DESCRIPTION] } else { &[] };
    assert_eq!(detail_rows(&env(), 6603), expected);
}

/// Cleave of the client with a "next melee" bit. Retail, PTR and Mists have no such spell record.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath",
    feature = "client-wowforever"
))]
#[test]
fn a_spell_of_the_next_swing_says_so() {
    assert_eq!(cast_text(&env(), 845), "Next melee");
}

/// The data of all clients have the bit for Multi-Shot.
#[test]
fn a_spell_of_the_next_ranged_attack_says_so_on_classic_clients() {
    let expected = if ACTIVE.shares_retail_12_api() {
        "Instant"
    } else {
        "Attack speed"
    };
    assert_eq!(cast_text(&env(), 2643), expected);
}

/// Concussive Shot has the bit of the next ranged attack too. The negative time comes first.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn a_negative_cast_time_is_instant() {
    assert_eq!(cast_text(&env(), 5116), "Instant cast");
}

/// Eternity Surge is empowered, and the time of the Classic spell changes with the level. Both
/// have a cooldown, which does not make a row.
#[cfg(not(any(feature = "client-mists", feature = "client-wowforever")))]
#[test]
fn a_spell_without_a_known_cast_text_has_no_cast_row() {
    let spell_id = if cfg!(modern_retail_api) {
        359_073
    } else {
        21_935
    };
    // The row of the reagents wraps as the description does.
    let rows = detail_rows(&env(), spell_id);
    assert!(
        !rows.is_empty() && rows.iter().all(|row| row == DESCRIPTION),
        "{rows:?}"
    );
}

/// Minute Glass has a cooldown of one hour, and Roll of Mists has a recharge of 20 seconds.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn a_spell_can_hide_its_full_cooldown_alone() {
    let spell_id = if cfg!(feature = "client-mists") {
        109_132
    } else {
        417_592
    };
    assert_eq!(detail_rows(&env(), spell_id)[0], "Instant|");
}

/// Venomous Hunt hides the cast text. Only a full time keeps the row then.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_hidden_cast_text_keeps_the_full_time() {
    const VENOMOUS_HUNT: u32 = 1_307_823;
    let env = env();
    assert_eq!(detail_rows(&env, VENOMOUS_HUNT), [DESCRIPTION]);
    charges::set_charges(&env, VENOMOUS_HUNT, 2, 2);
    assert_eq!(detail_rows(&env, VENOMOUS_HUNT)[0], " |30 sec recharge");
}

/// Era, Anniversary and Wrath have two texts. The other clients say "Instant" in both cases. The
/// Mists data has no spell 465.
#[cfg(not(feature = "client-mists"))]
#[test]
fn a_spell_without_a_cost_has_its_own_instant_text() {
    const DEVOTION_AURA: u32 = 465;
    let env = env();
    assert_eq!(cast_text(&env, DEVOTION_AURA), "Instant");
    let mut state = env.state().borrow_mut();
    let input = state.spell_tooltip_inputs.entry(DEVOTION_AURA).or_default();
    input.cost = Some("75 Mana".to_owned());
    drop(state);
    let rows = rows_after_name(&env, &set_spell(DEVOTION_AURA));
    assert_eq!(rows[..2], ["75 Mana|".to_owned(), format!("{INSTANT}|")]);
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
    let link_rows = rows_without_cost(&env, DIVINE_SHIELD, &link);
    assert_eq!(link_rows, [total.as_str(), DESCRIPTION]);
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
    use wow_ui_sim::c_api::charge_state::SpellChargeState;

    const FULL: &str = "1.5 sec cast|30 sec recharge";
    const RECHARGING: &str = "Recharging: 30 sec|";
    const MAXIMUM: &str = "Max 2 Charges|";

    pub(super) fn set_charges(
        env: &WowLuaEnv,
        spell_id: u32,
        current_charges: u32,
        max_charges: u32,
    ) {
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

    /// The state still has the spent charge when its recovery has ended.
    #[test]
    fn a_recovery_that_has_ended_has_no_row() {
        let env = env();
        set_charges(&env, FLASH_OF_LIGHT, 1, 2);
        env.exec("A_Admin.AdvanceTime(30)").unwrap();
        let rows = detail_rows(&env, FLASH_OF_LIGHT);
        assert_eq!(rows[1..], with_maximum(None, None));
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

/// VERIFIED on Retail and PTR (clean room answer 402). INFERRED: the right text is the subtext of the spell.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_passive_spell_has_one_of_three_lines_or_none() {
    let env = env();
    for (spell_id, global, right) in [
        (391_142, "SPELL_PASSIVE", ""),
        (231_055, "SPELL_UPGRADE", "Rank 2"),
        (231_565, "SPELL_UPGRADE", ""),
        (432_842, "SPELL_CURIO", "Rank 1/4"),
    ] {
        let text: String = env.eval(&format!("return {global}")).unwrap();
        assert_eq!(
            detail_rows(&env, spell_id)[0],
            format!("{text}|{right}"),
            "{spell_id}"
        );
    }
    // Sanctified Wrath has the attribute that hides the line.
    let texts: Vec<String> = ["SPELL_PASSIVE", "SPELL_UPGRADE", "SPELL_CURIO"]
        .map(|global| env.eval(&format!("return {global} .. '|'")).unwrap())
        .to_vec();
    let rows = detail_rows(&env, 53_376);
    assert!(rows.iter().all(|row| !texts.contains(row)), "{rows:?}");
}
