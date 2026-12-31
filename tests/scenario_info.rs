//! Scenario queries of the documentation of each client except Wrath.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const SCENARIO_INFO_SCRIPT: &str = r#"
    if C_ScenarioInfo.IsTieredEntranceScenario() ~= false then
        return "wrong_tiered_entrance_flag"
    end

    if C_ScenarioInfo.GetDisplayInfo() ~= nil then
        return "wrong_display_info"
    end

    if C_ScenarioInfo.GetTieredEntranceActiveSpells() ~= nil then
        return "wrong_active_spells"
    end

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn scenario_info_tiered_entrance_methods_match_no_active_scenario_state() {
    let env = env();
    let result: String = env
        .eval(SCENARIO_INFO_SCRIPT)
        .expect("C_ScenarioInfo tiered entrance methods should be callable");
    assert_eq!(result, "ok");
}

#[test]
fn scenario_display_info_wraps_theme_color_only_inside_themed_scenario() {
    let env = env();
    env.exec("assert(select('#', C_ScenarioInfo.GetDisplayInfo()) == 0)")
        .expect("no scenario, no display info");
    {
        let mut state = env.state().borrow_mut();
        state.scenario.in_scenario = true;
    }
    env.exec("assert(select('#', C_ScenarioInfo.GetDisplayInfo()) == 0)")
        .expect("unthemed scenario has no display info");
    env.state().borrow_mut().scenario.display_theme_color = Some((0.25, 0.5, 1.0));
    env.exec(
        r#"
        local info = C_ScenarioInfo.GetDisplayInfo()
        local r, g, b = info.themeColor.r, info.themeColor.g, info.themeColor.b
        assert(r == 0.25 and g == 0.5 and b == 1.0)
        "#,
    )
    .expect("the theme color has its channels");
    env.state().borrow_mut().scenario.in_scenario = false;
    env.exec("assert(select('#', C_ScenarioInfo.GetDisplayInfo()) == 0)")
        .expect("leaving the scenario drops display info");
}

#[test]
fn scenario_tiered_entrance_spells_require_tiered_entrance_scenario() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.scenario.in_scenario = true;
        state.scenario.tiered_entrance_active_spells = vec![1239523, 1239524];
    }
    env.exec("assert(C_ScenarioInfo.GetTieredEntranceActiveSpells() == nil)")
        .expect("ordinary scenarios have no challenge spells");
    env.state().borrow_mut().scenario.is_tiered_entrance = true;
    env.exec(
        r#"
        local spells = C_ScenarioInfo.GetTieredEntranceActiveSpells()
        assert(#spells == 2 and spells[1] == 1239523 and spells[2] == 1239524)
        "#,
    )
    .expect("tiered entrance scenario lists its active spells");
}
