#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_class_menu_constants_and_helper_are_defined(env: &WowLuaEnv) {

    let constants_present: bool = env
        .eval(
            "return UNSPECIFIED_CLASS_FILTER == 0 \
                and UNSPECIFIED_SPEC_FILTER == 0",
        )
        .expect("constants query should succeed");
    assert!(
        constants_present,
        "UNSPECIFIED_CLASS_FILTER and UNSPECIFIED_SPEC_FILTER should both equal 0 after load"
    );

    let helper_present: bool = env
        .eval(
            "return type(ClassMenu) == 'table' \
                and type(ClassMenu.InitClassSpecDropdown) == 'function'",
        )
        .expect("ClassMenu query should succeed");
    assert!(
        helper_present,
        "ClassMenu.InitClassSpecDropdown should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn class_menu_init_class_spec_dropdown_runs_against_intrinsic_dropdown(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec(
        "local dropdown = CreateFrame('DropdownButton', nil, UIParent, 'WowStyle1FilterDropdownTemplate'); \
         local classFilter, specFilter = UNSPECIFIED_CLASS_FILTER, UNSPECIFIED_SPEC_FILTER; \
         ClassMenu.InitClassSpecDropdown(dropdown, \
             function() return classFilter end, \
             function() return specFilter end, \
             function(c, s) classFilter, specFilter = c, s end, \
             false, false); \
         _G.__test_class_menu_dropdown = dropdown",
    )
    .expect("ClassMenu.InitClassSpecDropdown should run on a fresh dropdown");

    let dropdown_attached: bool = env
        .eval("return _G.__test_class_menu_dropdown ~= nil")
        .expect("dropdown handle query should succeed");
    assert!(
        dropdown_attached,
        "InitClassSpecDropdown should leave the dropdown reachable after setup"
    );

    let unexpected_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        unexpected_errors.is_empty(),
        "ClassMenu.InitClassSpecDropdown emitted Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}
