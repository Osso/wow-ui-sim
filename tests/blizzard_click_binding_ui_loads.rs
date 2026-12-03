#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn click_binding_ui_toc() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_ClickBindingUI/Blizzard_ClickBindingUI.toc")
}

const KNOWN_GET_MODIFIED_CLICK_GAP: &str =
    "attempt to call global 'GetModifiedClick' (a nil value)";
const KNOWN_CLICK_BINDING_PROFILE_GAP: &str =
    "bad argument #1 to 'ipairs' (table expected, got nil)";

fn unexpected_errors(env: &WowLuaEnv) -> Vec<String> {
    env.state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| {
            !message.contains(KNOWN_GET_MODIFIED_CLICK_GAP)
                && !message.contains(KNOWN_CLICK_BINDING_PROFILE_GAP)
        })
        .cloned()
        .collect()
}

prefork_full_ui_case! {
fn blizzard_click_binding_ui_loads_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &click_binding_ui_toc())
        .expect("Blizzard_ClickBindingUI should load via Rust loader");

    let load_errors = unexpected_errors(&env);
    assert!(
        load_errors.is_empty(),
        "Blizzard_ClickBindingUI emitted unexpected Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frame_present: bool = env
        .eval("return ClickBindingFrame ~= nil")
        .expect("ClickBindingFrame query should succeed");
    assert!(
        frame_present,
        "ClickBindingFrame should be defined after load"
    );

    let mixins_present: bool = env
        .eval(
            "return type(ClickBindingFrameMixin) == 'table' \
                and type(ClickBindingLineMixin) == 'table' \
                and type(ClickBindingHeaderMixin) == 'table' \
                and type(ClickBindingFramePortraitMixin) == 'table' \
                and type(ClickBindingTutorialMixin) == 'table' \
                and type(ClickableBindingsEnableMouseoverCastCheckboxMixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_ClickBindingUI mixin tables should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn click_binding_frame_show_and_hide_run_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &click_binding_ui_toc())
        .expect("Blizzard_ClickBindingUI should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("ClickBindingFrame:Show(); ClickBindingFrame:Hide()")
        .expect("ClickBindingFrame Show/Hide should run");

    let leftover = unexpected_errors(&env);
    assert!(
        leftover.is_empty(),
        "ClickBindingFrame Show/Hide emitted unexpected Lua errors:\n  {}",
        leftover.join("\n  ")
    );
}
}

const MODIFIER_LABELS: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_ClickBindingUI'))
    local interaction = Enum.ClickBindingType.Interaction
    C_ClickBindings.SetProfileByInfo({
        {type=interaction, actionID=Enum.ClickBindingInteraction.Target, button='LeftButton', modifiers=1},
        {type=interaction, actionID=Enum.ClickBindingInteraction.OpenContextMenu, button='RightButton', modifiers=4},
    })
    ClickBindingFrame:Show()
    local displayed = {}
    ClickBindingFrame.ScrollBox:ForEachFrame(function(row)
        if row.BindingText and row:IsShown() then displayed[row.BindingText:GetText()] = true end
    end)
    assert(displayed[CLICK_BINDINGS_BINDING_TEXT_FORMAT:format(SHIFT_KEY_TEXT, LEFT_BUTTON_STRING)], 'Shift target binding missing')
    assert(displayed[CLICK_BINDINGS_BINDING_TEXT_FORMAT:format(ALT_KEY_TEXT, RIGHT_BUTTON_STRING)], 'Alt menu binding missing')
"#;

prefork_full_ui_case! {
fn original_click_binding_rows_display_distinct_modifiers(env: &WowLuaEnv) {
    env.exec(MODIFIER_LABELS).unwrap();
}
}
