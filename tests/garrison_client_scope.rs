//! `C_Garrison` exists on Retail, PTR and Forever only; `C_GarrisonInfo` exists on no client.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn garrison_namespace_exists_only_on_modern_clients() {
    let env = WowLuaEnv::new().unwrap();
    let kinds: (String, String, String) = env
        .eval("return type(C_Garrison), type(GetGarrisonTalentCostString), type(C_GarrisonInfo)")
        .unwrap();
    let expected = if cfg!(modern_retail_api) {
        ("table", "function", "nil")
    } else {
        ("nil", "nil", "nil")
    };
    assert_eq!(
        (kinds.0.as_str(), kinds.1.as_str(), kinds.2.as_str()),
        expected
    );
}

#[cfg(modern_retail_api)]
#[test]
fn garrison_plots_of_a_map_are_iterable() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("for _ in ipairs(C_Garrison.GetGarrisonPlotsInstancesForMap(947)) do end")
        .unwrap();
}

/// The stock map and player menu define garrison code on Mists but must not reach it.
#[cfg(feature = "client-mists")]
#[test]
fn mists_map_and_player_menu_open_without_the_garrison_namespace() {
    use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};

    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    clear_recorded_lua_errors(&env);
    env.exec("ToggleWorldMap()").unwrap();
    wow_ui_sim::startup::fire_one_on_update_tick(&env);
    env.exec(
        r#"
        assert(C_Garrison == nil and WorldMapFrame:IsShown())
        ToggleWorldMap()
        UnitPopup_OpenMenu("SELF", {fromPlayerFrame = true, unit = "player"})
        local rows = 0
        for _, row in ipairs({Menu.GetManager():GetOpenMenu():GetChildren()}) do
            if row.fontString then
                assert(row.fontString:GetText() ~= GARRISON_VISIT_LEADER)
                rows = rows + 1
            end
        end
        assert(rows > 1, "player menu rows " .. rows)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
