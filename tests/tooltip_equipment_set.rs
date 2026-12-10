//! WM94 §6, Forever R88h218 and Retail R88h243: saved-set tooltip projections.

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

tooltip_selection_getters_fixture! {
    fn exec_equipment_fixture(env: &wow_ui_sim::lua_api::WowLuaEnv, script: &str) {
        let owned = cfg!(any(feature = "client-retail", feature = "client-wowforever"));
        env.exec(&format!("local owned={owned}\n{script}")).unwrap();
    }

    fn setup_sets(env: &wow_ui_sim::lua_api::WowLuaEnv) {
        exec_equipment_fixture(env, include_str!("fixtures/forever_visible_ui_43/legacy-equipment-setup.lua"));
    }

    #[test]
    fn tooltip_equipment_set_original_accessor_reports_the_saved_set() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        setup_sets(&env);
        exec_equipment_fixture(&env, include_str!("fixtures/forever_visible_ui_43/legacy-equipment-counts.lua"));
    }

    #[test]
    fn tooltip_equipment_set_missing_slots_use_labels_in_reverse_order() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        setup_sets(&env);
        exec_equipment_fixture(&env, include_str!("fixtures/forever_visible_ui_43/legacy-equipment-order.lua"));
    }
    #[cfg(feature = "client-retail")]
    #[test]
    fn tooltip_equipment_set_original_filter_distinguishes_disabled_and_error_rows() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        setup_sets(&env);
        env.exec(include_str!("fixtures/keep_models_77/tooltip-line-kinds.lua")).unwrap();
    }
}
