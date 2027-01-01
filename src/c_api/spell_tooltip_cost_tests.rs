//! WM98 outer eligibility, exercised through both public data getters.
use super::spell_tooltip_cost::{CostText, SpellTooltipCostContext, cost_text, table_cost_texts};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use crate::spell_power::{CostName, get_spell_power};

const FLASH_OF_LIGHT: u32 = 19750;
const FROSTBOLT: u32 = 116;

fn has_cost(env: &WowLuaEnv, spell_id: u32) -> (bool, bool) {
    env.eval(&format!(
        r#"
        local function hasCost(data)
            for _, line in ipairs(data.lines) do
                if line.leftText and line.leftText:find('^%S+ M[Aa][Nn][Aa]') then return true end
            end
            return false
        end
        return hasCost(C_TooltipInfo.GetSpellByID({spell_id})),
            hasCost(C_TooltipInfo.GetHyperlink('spell:{spell_id}'))
    "#
    ))
    .unwrap()
}

#[test]
fn spell_cost_eligibility_matches_wm98() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(FLASH_OF_LIGHT)
        .or_default()
        .cost = Some("host MANA cost".into());
    check_eligibility(&env, FLASH_OF_LIGHT);
    // The cost of the client table has the same conditions.
    check_eligibility(&env, FROSTBOLT);
}

fn check_eligibility(env: &WowLuaEnv, spell_id: u32) {
    for (mode, suppress_content, attributes_9, expected) in [
        (0, false, 0, true),
        (1, false, 0, false),
        (2, false, 0, true),
        (0, true, 0, false),
        (0, false, 32768, false),
        (0, false, 65536, true),
    ] {
        env.state().borrow_mut().spell_tooltip_cost_contexts.insert(
            spell_id,
            SpellTooltipCostContext {
                mode,
                suppress_content,
                attributes_9: Some(attributes_9),
            },
        );
        assert_eq!(
            has_cost(env, spell_id),
            (expected, expected),
            "spell={spell_id} mode={mode} suppressed={suppress_content} attributes_9={attributes_9}"
        );
    }
    env.state().borrow_mut().spell_tooltip_cost_contexts.clear();
    assert_eq!(has_cost(env, spell_id), (true, true));
}

#[test]
fn an_empty_host_text_hides_the_cost_of_the_table() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    assert_eq!(has_cost(&env, FROSTBOLT), (true, true));
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(FROSTBOLT)
        .or_default()
        .cost = Some(String::new());
    assert_eq!(has_cost(&env, FROSTBOLT), (false, false));
}

/// VERIFIED on Forever (clean room answer 325, D): Warriors and Mages have no combo points.
#[cfg(feature = "client-wowforever")]
#[test]
fn some_forever_classes_do_not_see_combo_points() {
    const KIDNEY_SHOT: u32 = 408;
    let env = WowLuaEnv::new().unwrap();
    for (class_index, cost_count) in [(1, 1), (4, 2), (8, 1)] {
        env.exec(&format!("A_Admin.SetPlayerClass({class_index})"))
            .unwrap();
        let costs = table_costs(&env, KIDNEY_SHOT);
        assert_eq!(costs.len(), cost_count, "class {class_index}: {costs:?}");
    }
}

/// The texts of the costs of the client table.
fn table_costs(env: &WowLuaEnv, spell_id: u32) -> Vec<CostText> {
    table_cost_texts(&env.state().borrow(), spell_id)
}

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(|&value| value.to_owned()).collect()
}

/// VERIFIED code on Retail, PTR, Forever and Mists (clean room answer 325, A).
#[test]
fn an_alternate_power_has_the_name_of_its_bar() {
    let env = WowLuaEnv::new().unwrap();
    let expected: &[(u32, &str)] = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &[
            (122_395, "8 Willpower"),
            (398_222, "1 Vigor"),
            (153_059, "10 Steam Power"),
            (188_214, "5 Tempest"),
        ],
        ClientProfile::Mists => &[(122_395, "8 Willpower")],
        _ => &[],
    };
    for &(spell_id, text) in expected {
        let costs = table_costs(&env, spell_id);
        assert_eq!(costs, [CostText::Plain(text.to_owned())], "{spell_id}");
    }
}

/// 101695 costs 1 of an alternate power without a `UnitPowerBar` row, 372608 costs 0.
#[test]
fn an_alternate_power_without_a_bar_or_an_amount_has_no_text() {
    let env = WowLuaEnv::new().unwrap();
    for spell_id in [101_695, 372_608] {
        assert!(table_costs(&env, spell_id).is_empty(), "{spell_id}");
    }
}

/// The code is VERIFIED on Retail, PTR and Forever, the texts are INFERRED (clean room answer 329, C).
/// 218813 has no `UnitPowerBar` row; the row of 228300 has an empty text.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_percentage_of_an_alternate_power_uses_the_bar_of_the_player() {
    let env = WowLuaEnv::new().unwrap();
    let expect_texts = |expected: [&[&str]; 3]| {
        for (spell_id, texts) in [207_099, 218_813, 228_300].into_iter().zip(expected) {
            let texts: Vec<_> = texts
                .iter()
                .map(|&text| CostText::Plain(text.to_owned()))
                .collect();
            assert_eq!(table_costs(&env, spell_id), texts, "{spell_id}");
        }
    };
    expect_texts([&[], &[], &[]]);
    env.exec(
        r#"A_Admin.SetUnitPowerBarCatalog([[{"units":{"player":371},"bars":{"371":{
            "maxPower":100,"barType":0,"minPower":0,"startInset":0,"endInset":0,"smooth":false,
            "hideFromOthers":false,"showOnRaid":false,"opaqueSpark":false,"opaqueFlash":false,
            "anchorTop":false,"forcePercentage":false,"sparkUnderFrame":false,
            "flashAtMinPower":false,"fractionalCounter":false,"animateNumbers":false,
            "attachTooltipToBar":false,"textures":{}}}}]])"#,
    )
    .unwrap();
    expect_texts([&["33 Holy Wrath"], &[], &["100 "]]);
    env.exec("A_Admin.SetUnitPowerBarCatalog('{}')").unwrap();
    expect_texts([&[], &[], &[]]);
}

/// VERIFIED on Retail, PTR, Forever and Mists (answer 325, B): the base amount is in the text also if
/// it is 0.
#[test]
fn a_power_display_shows_its_base_amount_and_its_name() {
    let env = WowLuaEnv::new().unwrap();
    let sim = env.state().borrow();
    // 10 Mana.
    let mut cost = get_spell_power(3).unwrap()[0].with_display("MANA");
    let named = |values| Some(CostText::global("POWER_DISPLAY_COST", texts(values)));
    let per_time = |values| {
        let name = "POWER_DISPLAY_COST_PER_TIME";
        Some(CostText::global(name, texts(values)))
    };
    assert_eq!(cost_text(&sim, &cost), named(&["10", "Mana"]));
    cost.cost_per_sec = 5;
    assert_eq!(cost_text(&sim, &cost), per_time(&["10", "Mana", "5"]));
    cost.mana_cost = 0;
    assert_eq!(cost_text(&sim, &cost), per_time(&["0", "Mana", "5"]));
    cost.name = CostName::PowerType;
    // Wrath does not have the string.
    let expected = CostText::global("MANA_COST_PER_TIME_NO_BASE", texts(&["5"]));
    let expected = (!cfg!(feature = "client-wrath")).then_some(expected);
    assert_eq!(cost_text(&sim, &cost), expected);
}

/// VERIFIED on Retail, PTR, Forever and Mists (answer 325, C). The first number is that of the client
/// table of Retail and Mists.
#[test]
fn a_percentage_of_the_health_has_the_float_error_of_the_client() {
    let env = WowLuaEnv::new().unwrap();
    let mut cost = get_spell_power(1454).unwrap()[0];
    // (maximum health, flat part, percent of the row, Retail text, Mists text)
    for (health, flat, percent, retail, mists) in [
        (100_000, 0, 15.0, "15.0", "15"),
        (1_000, 100, 10.0, "20", "10"),
        // 150.6 health is 151.
        (1_004, 0, 15.0, "15.0", "15"),
        (100, 0, 12.6, "13", "13"),
    ] {
        env.exec(&format!("A_Admin.SetPlayerHealth({health}, {health})"))
            .unwrap();
        cost.mana_cost = flat;
        cost.cost_max_pct = percent;
        let text = if ACTIVE.shares_retail_12_api() {
            retail
        } else {
            mists
        };
        let expected = CostText::global("HEALTH_COST_PCT", texts(&[text]));
        assert_eq!(cost_text(&env.state().borrow(), &cost), Some(expected));
    }
}

/// INFERRED: a flat part is a cost also without a maximum health, but it has no percentage.
#[test]
fn a_percentage_of_no_health_has_no_text() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPlayerHealth(0, 0)").unwrap();
    let mut cost = get_spell_power(1454).unwrap()[0];
    cost.mana_cost = 100;
    cost.cost_max_pct = 15.0;
    let sim = env.state().borrow();
    assert_eq!(sim.player.health_max, 0);
    assert_eq!(cost_text(&sim, &cost), None);
}
