//! The stock "Enable Gamepad UI" checkbox changes the interface style through a UI reload.
//! Spec: `docs/specs/forever-input-interface-style.md`.
#![cfg(feature = "client-wowforever")]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn load_game_ui(env: &WowLuaEnv) {
    event_log::install(env);
    crate::common::load_game_startup_inventory(env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
}

fn startup() -> WowLuaEnv {
    let mut env = WowLuaEnv::new().unwrap();
    env.set_reload_loader(|env, _| {
        load_game_ui(env);
        Ok(())
    });
    load_game_ui(&env);
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec("C_CVar.SetCVar('GamePadEnable', '1')").unwrap();
    env
}

/// `Blizzard_SettingsDefinitions_Shared/Gamepad.lua` owns the row.
const CLICK_CHECKBOX: &str = r#"
    local function find(categories)
        for _, category in ipairs(categories) do
            if category:GetName() == GAMEPAD_LABEL then return category end
            local child = category.subcategories and find(category.subcategories)
            if child then return child end
        end
    end
    local setting = assert(Settings.GetSetting('GAMEPAD_INTERFACE_TOGGLE'))
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(assert(find(SettingsPanel:GetAllCategories())), true)
    local frame = EnumerateFrames()
    while frame do
        if frame:IsVisible() and frame.Checkbox and frame.GetSetting and frame:GetSetting() == setting then
            return frame.Checkbox:Click()
        end
        frame = EnumerateFrames(frame)
    end
    error('the gamepad checkbox is not visible')
"#;

fn applied_style(env: &WowLuaEnv) -> i32 {
    env.eval("return C_InputInterfaceStyle.GetCurrentStyle()")
        .unwrap()
}

fn active_layout(env: &WowLuaEnv) -> i32 {
    env.eval("return C_EditMode.GetLayouts().activeLayout")
        .unwrap()
}

/// Click the checkbox and reload. Returns the events of the click and of the reload.
fn click_and_reload(env: &mut WowLuaEnv) -> (Vec<String>, Vec<String>) {
    let old_style = applied_style(env);
    event_log::take(env);
    env.exec(CLICK_CHECKBOX).unwrap();
    assert_eq!(applied_style(env), old_style, "the click only asks");
    assert!(env.state().borrow().ui_reload_requested);
    let click = event_log::take(env);
    assert!(env.service_headless_ui_transition(&mut None).unwrap());
    assert_eq!(applied_style(env), 1 - old_style);
    (click, event_log::take(env))
}

fn position(events: &[String], start: &str) -> usize {
    events
        .iter()
        .position(|event| event.starts_with(start))
        .unwrap_or_else(|| panic!("{start} is missing"))
}

fn assert_bars(env: &WowLuaEnv, gamepad: bool) {
    let visible: (bool, bool) = env
        .eval("return GamepadMainActionBarFrame:IsVisible(), MainActionBar:IsVisible()")
        .unwrap();
    assert_eq!(visible, (gamepad, !gamepad));
}

#[test]
fn the_stock_checkbox_changes_the_style_and_the_layout_through_a_reload() {
    let mut env = startup();
    let keyboard_layout = active_layout(&env);
    assert_bars(&env, false);

    let (click, reload) = click_and_reload(&mut env);
    assert!(click.contains(&"CVAR_UPDATE|InputDeviceInterfaceStyle|1".to_string()));
    let layouts = position(&reload, "EDIT_MODE_LAYOUTS_UPDATED|");
    let login = position(&reload, "PLAYER_LOGIN");
    let world = position(&reload, "PLAYER_ENTERING_WORLD|false|true");
    assert!(
        layouts < login && login < world,
        "{layouts} {login} {world}"
    );
    assert_eq!(active_layout(&env), 3, "the Gamepad preset");
    assert_bars(&env, true);

    let (back_click, back_reload) = click_and_reload(&mut env);
    assert_eq!(active_layout(&env), keyboard_layout);
    assert_bars(&env, false);
    for event in [click, reload, back_click, back_reload].iter().flatten() {
        assert!(!event.starts_with("INPUT_DEVICE_INTERFACE_TRANSITION"));
    }
}
