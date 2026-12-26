//! WM98 outer eligibility, exercised through both public data getters.
use super::spell_tooltip_cost::{SpellTooltipCostContext, plain_cost};
use crate::client_profile::ACTIVE;
use crate::lua_api::WowLuaEnv;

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

/// The texts of several costs and of a cost per second are UNKNOWN.
#[test]
fn only_a_single_plain_cost_has_a_text() {
    const CHARGE: u32 = 100;
    const KIDNEY_SHOT: u32 = 408;
    const EVISCERATE: u32 = 2098;
    let env = WowLuaEnv::new().unwrap();
    let state = env.state().borrow();
    assert_eq!(plain_cost(&state, CHARGE), None);
    let energy = |points| (!ACTIVE.shares_retail_12_api()).then_some(("ENERGY_COST", points));
    assert_eq!(plain_cost(&state, KIDNEY_SHOT), energy(25));
    assert_eq!(plain_cost(&state, EVISCERATE), energy(35));
    #[cfg(feature = "client-wowforever")]
    assert_eq!(
        plain_cost(&state, 755),
        None,
        "Health Funnel costs health per second"
    );
}
