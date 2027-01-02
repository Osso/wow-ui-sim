//! The costs and the range in a spell tooltip, and `C_Spell.GetSpellPowerCost`.
//! VERIFIED on Retail, Mists and Forever (clean room answer 321); INFERRED on Era, Anniversary and Wrath.
//! See `docs/specs/spell-tooltip-cost.md`.

use crate::common::spell_tooltip::{DESCRIPTION, mana_cost_text, rows_after_name, set_spell};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const FROSTBOLT: u32 = 116;

fn env() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    env.exec("A_Admin.SetPlayerPower(100000, 100000, 0)")
        .unwrap();
    env
}

/// The rows between the name and the description as `left|right`.
fn rows_of(env: &WowLuaEnv, script: &str) -> Vec<String> {
    let mut rows = rows_after_name(env, script);
    let end = rows.iter().position(|row| row == DESCRIPTION);
    rows.truncate(end.unwrap_or(rows.len()));
    rows
}

fn rows(env: &WowLuaEnv, spell_id: u32) -> Vec<String> {
    rows_of(env, &set_spell(spell_id))
}

fn eval_text(env: &WowLuaEnv, code: &str) -> String {
    env.eval(&format!("return {code}")).unwrap()
}

#[test]
fn several_costs_have_one_text_with_the_melee_range_beside_it() {
    let env = env();
    let combo_points = if ACTIVE.shares_retail_12_api() {
        eval_text(
            &env,
            r#""\n" .. COMBO_POINTS_COST:format("1 to 5"):gsub("|4Point:Points;", "Points")"#,
        )
    } else {
        String::new()
    };
    let expected = format!("25 Energy{combo_points}|Melee Range");
    assert_eq!(rows(&env, 408)[0], expected, "Kidney Shot");
}

/// The runic power that the spell gives has no text.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn army_of_the_dead_costs_runes() {
    let env = env();
    let expected = if ACTIVE.uses_retail_model() {
        eval_text(
            &env,
            r#"(RUNE_COST:format("1"):gsub("|4Rune:Runes;", "Rune"))"#,
        )
    } else {
        "1 Blood\n1 Frost\n1 Unholy".to_owned()
    };
    assert_eq!(rows(&env, 42650)[0], format!("{expected}|"));
}

/// Health Funnel has no such cost on Mists, Retail and PTR.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
#[test]
fn a_cost_per_second_is_in_the_text() {
    let range = if ACTIVE == ClientProfile::Wrath {
        45
    } else {
        20
    };
    let expected = format!("11 Health, plus 5 per sec|{range} yd range");
    assert_eq!(rows(&env(), 755)[0], expected);
}

/// Clean room answer 325, C. Life Tap has only zeros in the other tables.
#[test]
fn a_cost_of_the_maximum_health_is_a_percentage() {
    let env = env();
    let expected = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => "15.0% of Maximum Health|",
        ClientProfile::Mists => "15% of Maximum Health|",
        _ => "Instant|",
    };
    assert_eq!(rows(&env, 1454)[0], expected);
}

#[test]
fn an_unknown_spell_shows_its_cost_and_its_range() {
    let env = env();
    env.exec("assert(select(2, UnitClass('player')) == 'PALADIN')")
        .unwrap();
    let cost = mana_cost_text(&env, FROSTBOLT);
    let range = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => 40,
        _ => 30,
    };
    assert_eq!(rows(&env, FROSTBOLT)[0], format!("{cost}|{range} yd range"));
}

/// None of these spells has a cost.
#[test]
fn a_range_without_a_cost_is_on_the_left() {
    let env = env();
    assert_eq!(rows(&env, 100)[0], "8-25 yd range|", "Charge");
    assert_eq!(rows(&env, 265)[0], "Unlimited range|", "Area Death (TEST)");
}

/// An enemy and a friend have different ranges.
#[test]
fn two_ranges_have_two_rows() {
    let env = env();
    // (spell with a cost, its ranges, spell without a cost, its ranges)
    let (costly, near, far, free, free_near, free_far) = match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => (402_174, 30, 40, 1_230_090, 30, 40),
        ClientProfile::WowForever => (20_473, 20, 40, 1_230_090, 30, 40),
        ClientProfile::Wrath => (20_473, 20, 40, 57_642, 20, 30),
        ClientProfile::Mists | ClientProfile::Retail | ClientProfile::Ptr => {
            (65_546, 30, 40, 57_642, 20, 30)
        }
    };
    let found = rows(&env, costly);
    assert_eq!(found[0], format!("|Enemy: {near} yd range"));
    let (cost, range) = found[1].split_once('|').unwrap();
    assert!(cost.ends_with(" Mana"), "{found:?}");
    assert_eq!(range, format!("Friendly: {far} yd range"));
    assert_eq!(
        rows(&env, free)[..2],
        [
            format!("Enemy: {free_near} yd range|"),
            format!("Friendly: {free_far} yd range|")
        ]
    );
}

#[test]
fn a_spell_that_uses_all_mana_says_so_only_on_the_older_clients() {
    let found = rows(&env(), 5003);
    let shows = matches!(ACTIVE, ClientProfile::Mists | ClientProfile::Wrath);
    let is_shown = found.contains(&"Uses 100% mana|".to_owned());
    assert_eq!(is_shown, shows, "{found:?}");
}

/// The entry of an empty cost and range is in the data of the three modern clients (clean room answer 400), also on a
/// button without enhanced tooltips, but it has no row.
#[cfg(modern_retail_api)]
#[test]
fn a_spell_without_a_cost_and_a_range_has_no_row_for_them() {
    const SWIM_SPEED: u32 = 8747;
    let env = env();
    env.exec(&format!("A_Admin.SetActionSlot(1, {SWIM_SPEED})"))
        .unwrap();
    // The name, `Passive` and the description.
    for (enhanced, texts) in [(1, 3), (0, 1)] {
        env.exec(&format!("SetCVar('UberTooltips', '{enhanced}')"))
            .unwrap();
        let entries: i32 = env.eval("#C_TooltipInfo.GetAction(1).lines").unwrap();
        assert_eq!(entries as usize, texts + 1, "UberTooltips {enhanced}");
        let shown = rows_after_name(&env, "GameTooltip:SetAction(1)");
        assert_eq!(shown.len(), texts - 1, "{shown:?}");
        assert_eq!(
            shown.contains(&"Passive|".to_owned()),
            enhanced == 1,
            "{shown:?}"
        );
    }
}

#[test]
fn a_button_without_enhanced_tooltips_shows_only_the_name() {
    let env = env();
    // The second one uses all mana, which has a row on the older clients.
    for spell_id in [FROSTBOLT, 5003] {
        env.exec(&format!(
            "A_Admin.SetActionSlot(1, {spell_id}) SetCVar('UberTooltips', '1')"
        ))
        .unwrap();
        let details = rows(&env, spell_id);
        assert_eq!(rows_of(&env, "GameTooltip:SetAction(1)"), details);
        env.exec("SetCVar('UberTooltips', '0')").unwrap();
        let compact = rows_after_name(&env, "GameTooltip:SetAction(1)");
        assert!(compact.is_empty(), "{compact:?}");
        assert_eq!(rows(&env, spell_id), details, "a query is not a button");
    }
}

#[test]
fn the_optional_part_is_only_in_the_highest_cost() {
    let env = env();
    env.exec(&format!(
        r#"
        local costs = C_Spell.GetSpellPowerCost(408)
        assert(#costs == ({} and 2 or 1), #costs)
        assert(costs[1].minCost == 25 and costs[1].cost == 25 and costs[1].name == "ENERGY")
        assert(costs[1].hasRequiredAura == false and costs[1].requiredAuraID == 0)
        local points = costs[2]
        assert(not points or points.minCost == 1 and points.cost == 5)
        "#,
        ACTIVE.shares_retail_12_api()
    ))
    .unwrap();
}

/// A cost for each specialization. Only the cost of an aura that the player has is a price.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_costs_of_an_absent_aura_are_entries_without_an_amount() {
    const POWER_WORD_SHIELD: u32 = 17;
    let env = env();
    env.exec(
        r#"
        A_Admin.ClearBuffs()
        function Costs(expectedAura)
            local costs = C_Spell.GetSpellPowerCost(17)
            assert(#costs == 4, #costs)
            for index, aura in ipairs({ 137032, 137031, 137033, 417191 }) do
                local cost = costs[index]
                assert(cost.requiredAuraID == aura and cost.type == 0, index)
                assert(cost.hasRequiredAura == (aura == expectedAura), index)
                assert((cost.cost > 0) == cost.hasRequiredAura and cost.minCost == cost.cost, index)
            end
        end
        Costs(nil)
        "#,
    )
    .unwrap();
    assert_eq!(rows(&env, POWER_WORD_SHIELD)[0], "40 yd range|");
    env.exec("A_Admin.AddBuff(137031, 'Holy Priest', 135920, 0, 0, 'player')")
        .unwrap();
    env.exec("Costs(137031)").unwrap();
    let cost = mana_cost_text(&env, POWER_WORD_SHIELD);
    assert_eq!(
        rows(&env, POWER_WORD_SHIELD)[0],
        format!("{cost}|40 yd range")
    );
}

/// The player has the hidden passive spell of the active specialization: 137029 of Holy, 137028 of Protection and
/// 137027 of Retribution (clean room answer 321, C2). Lua does not show it as an aura.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_cost_of_the_active_specialization_is_in_the_tooltip() {
    const FLASH_OF_LIGHT: u32 = 19750;
    const FLASH_HEAL: u32 = 2061;
    let env = env();
    env.exec("A_Admin.ClearBuffs()").unwrap();
    for (place, aura) in [(1, 137029), (2, 137028), (3, 137027)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.player.class_index = 2;
            sim.player.active_spec_index = place;
        }
        env.exec(&format!(
            r#"
            assert(C_UnitAuras.GetPlayerAuraBySpellID({aura}) == nil)
            for _, cost in ipairs(C_Spell.GetSpellPowerCost({FLASH_OF_LIGHT})) do
                assert(cost.hasRequiredAura == (cost.requiredAuraID == {aura}), cost.requiredAuraID)
                assert((cost.cost > 0) == cost.hasRequiredAura, cost.requiredAuraID)
            end
            "#
        ))
        .unwrap();
        let cost = mana_cost_text(&env, FLASH_OF_LIGHT);
        let row = &rows(&env, FLASH_OF_LIGHT)[0];
        assert_eq!(*row, format!("{cost}|40 yd range"), "{aura}");
        // Each of its costs is of a priest.
        assert_eq!(rows(&env, FLASH_HEAL)[0], "40 yd range|");
    }
}
