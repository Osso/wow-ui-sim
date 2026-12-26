//! WM98 outer eligibility, exercised through both public data getters.
#[cfg(feature = "client-wowforever")]
use super::spell_tooltip_cost::table_cost_texts;
use super::spell_tooltip_cost::{CostText, SpellTooltipCostContext, cost_text};
use crate::lua_api::WowLuaEnv;
use crate::spell_power::get_spell_power;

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
    assert_eq!(has_cost(&env, FROSTBOLT), (true, true));
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(FROSTBOLT)
        .or_default()
        .cost = Some(String::new());
    assert_eq!(has_cost(&env, FROSTBOLT), (false, false));
}

/// VERIFIED on Forever (clean room answer 321, C2): Warriors and Mages have no combo points.
#[cfg(feature = "client-wowforever")]
#[test]
fn some_forever_classes_do_not_see_combo_points() {
    const KIDNEY_SHOT: u32 = 408;
    let env = WowLuaEnv::new().unwrap();
    for (class_index, cost_count) in [(1, 1), (4, 2), (8, 1)] {
        env.exec(&format!("A_Admin.SetPlayerClass({class_index})"))
            .unwrap();
        let costs = table_cost_texts(&env.state().borrow(), KIDNEY_SHOT);
        assert_eq!(costs.len(), cost_count, "class {class_index}: {costs:?}");
    }
}

/// The spells with such a name are test spells and spells of vehicles.
#[test]
fn a_cost_can_have_its_own_name() {
    let env = WowLuaEnv::new().unwrap();
    let sim = env.state().borrow();
    // 10 Mana.
    let cost = get_spell_power(3).unwrap()[0];
    let named = cost_text(&sim, &cost.with_display("MANA"));
    let values = vec!["10".to_owned(), "Mana".to_owned()];
    assert_eq!(named, Some(CostText::global("POWER_DISPLAY_COST", values)));
    let bar = cost_text(&sim, &cost.with_bar("%d Chi"));
    assert_eq!(bar, Some(CostText::Plain("10 Chi".to_owned())));
}
