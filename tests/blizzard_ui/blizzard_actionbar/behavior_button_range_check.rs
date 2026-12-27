//! Behavior pin: action range-check events tint registered button hotkeys.

use crate::common;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use rilua::Val;
use wow_ui_sim::lua_api::WowLuaEnv;

const ROOT: &str = "Blizzard_ActionBar";
const ACTION_SLOT: f64 = 1.0;

#[test]
fn range_check_event_updates_registered_button_hotkey_color() {
    wrath_action_case!(range_color);

    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        register_action_button_for_range_checks(env);

        fire_range_check_update(env, false, true);
        assert_hotkey_matches_red_font_color(env);

        fire_range_check_update(env, true, true);
        assert_hotkey_matches_actionbar_font_color(env);

        fire_range_check_update(env, false, false);
        assert_hotkey_matches_actionbar_font_color(env);
    });
    }
}

/// Slot 1 is Hammer of Justice (853) and slot 13, on page 2, is Fireball (133). The stock button
/// enables the check of its own slot. Wrath: `wrath_action_case!(range_color)` above.
#[cfg(not(feature = "client-wrath"))]
fn show_stock_button(env: &WowLuaEnv, hotkey: &str) {
    env.exec(&format!(
        r#"
        A_Admin.SetActionSlot(1, 853)
        A_Admin.SetActionSlot(13, 133)
        TargetUnit("enemy1")
        MainActionBar:Show()
        ActionButton1:Show()
        assert(ActionButton1:IsVisible() and ActionButton1.action == 1)
        ActionButton1.HotKey:SetText({hotkey})
        "#
    ))
    .expect("the stock button must show slot 1");
}

/// Run `lua`, then one world update.
#[cfg(not(feature = "client-wrath"))]
fn update_after(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("range input must run cleanly");
    env.fire_on_update(0.01).expect("world update must run");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_supplied_range_colors_the_hotkey_of_the_stock_button() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        show_stock_button(env, "'1'");

        update_after(env, "A_Admin.SetSpellInRange(853, 'target', false)");
        assert_hotkey_matches_red_font_color(env);

        update_after(env, "A_Admin.SetSpellInRange(853, 'target', true)");
        assert_hotkey_matches_actionbar_font_color(env);
    });
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_button_without_a_key_shows_the_range_dot_only_with_a_check() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        show_stock_button(env, "RANGE_INDICATOR");

        update_after(env, "A_Admin.SetSpellInRange(853, 'target', false)");
        env.exec("assert(ActionButton1.HotKey:IsShown())")
            .expect("a checked action shows the dot");
        assert_hotkey_matches_red_font_color(env);

        update_after(env, "ClearTarget()");
        env.exec("assert(not ActionButton1.HotKey:IsShown())")
            .expect("an action without a check hides the dot");
    });
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_page_change_gives_the_hotkey_the_color_of_the_new_slot() {
    // The controller gives the page of the API to the main bar.
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT, "Blizzard_ActionBarController"], &[], |env, _loaded| {
        show_stock_button(env, "'1'");
        update_after(
            env,
            "A_Admin.SetSpellInRange(853, 'target', true) A_Admin.SetSpellInRange(133, 'target', false)",
        );
        assert_hotkey_matches_actionbar_font_color(env);

        update_after(env, "C_ActionBar.SetActionBarPage(2)");
        env.exec("assert(ActionButton1.action == 13)")
            .expect("the button must have the slot of page 2");
        assert_hotkey_matches_red_font_color(env);

        update_after(env, "C_ActionBar.SetActionBarPage(1)");
        assert_hotkey_matches_actionbar_font_color(env);
    });
    }
}

/// `Blizzard_GamepadActionBars` is for the Forever game type only (its TOC, line 5).
#[cfg(feature = "client-wowforever")]
#[test]
fn a_supplied_range_colors_the_dot_of_a_gamepad_button() {
    let source = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .expect("source cache")
        .join("Blizzard_GamepadActionBars/ActionBarButton.lua");
    let source = std::fs::read_to_string(source).expect("stock gamepad button");
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        env.exec(&source).expect("the stock gamepad button must load");
        env.exec(
            r#"
            A_Admin.SetActionSlot(181, 853)
            TargetUnit("enemy1")
            pad = Mixin(CreateFrame("CheckButton"), GamepadActionBarStandardButtonMixin)
            pad.action = 181
            pad.HotKey = pad:CreateFontString(nil, "ARTWORK", "GameFontNormal")
            pad.RangeIndicator = pad:CreateFontString(nil, "ARTWORK", "GameFontNormal")
            ActionBarButtonRangeCheckFrame:RegisterFrame(181, pad)
            function expectDot(color)
                assert(pad.RangeIndicator:IsShown() == (color ~= nil))
                if color then
                    local r, g = pad.RangeIndicator:GetVertexColor()
                    local er, eg = color:GetRGB()
                    assert(math.abs(r - er) < 0.001 and math.abs(g - eg) < 0.001, r .. ", " .. g)
                end
            end
            "#,
        )
        .expect("the gamepad button must register its slot");
        update_after(env, "A_Admin.SetSpellInRange(853, 'target', false)");
        update_after(env, "expectDot(RED_FONT_COLOR) A_Admin.SetSpellInRange(853, 'target', true)");
        update_after(env, "expectDot(ACTIONBAR_HOTKEY_FONT_COLOR) ClearTarget()");
        env.exec("expectDot(nil)").expect("no check, no dot");
    });
    }
}

fn register_action_button_for_range_checks(env: &WowLuaEnv) {
    env.exec(
        r#"
        ActionButton1.HotKey:SetText("1")
        ActionButton1.HotKey:Show()
        ActionBarButtonRangeCheckFrame:RegisterFrame(1, ActionButton1)
        "#,
    )
    .expect("range-check registration fixture must run cleanly");
}

fn fire_range_check_update(env: &WowLuaEnv, in_range: bool, checks_range: bool) {
    env.fire_event_with_args(
        "ACTION_RANGE_CHECK_UPDATE",
        &[
            Val::Num(ACTION_SLOT),
            Val::Bool(in_range),
            Val::Bool(checks_range),
        ],
    )
    .expect("ACTION_RANGE_CHECK_UPDATE must dispatch cleanly");
}

fn assert_hotkey_matches_red_font_color(env: &WowLuaEnv) {
    let (r, g, b, expected_r, expected_g, expected_b): (f64, f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local r, g, b = ActionButton1.HotKey:GetVertexColor()
            local er, eg, eb = RED_FONT_COLOR:GetRGB()
            return r, g, b, er, eg, eb
            "#,
        )
        .expect("red hotkey color probe must run cleanly");
    assert_color_matches(
        (r, g, b),
        (expected_r, expected_g, expected_b),
        "out-of-range action must tint the hotkey red",
    );
}

fn assert_hotkey_matches_actionbar_font_color(env: &WowLuaEnv) {
    let (r, g, b, expected_r, expected_g, expected_b): (f64, f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local r, g, b = ActionButton1.HotKey:GetVertexColor()
            local er, eg, eb = ACTIONBAR_HOTKEY_FONT_COLOR:GetRGB()
            return r, g, b, er, eg, eb
            "#,
        )
        .expect("normal hotkey color probe must run cleanly");
    assert_color_matches(
        (r, g, b),
        (expected_r, expected_g, expected_b),
        "in-range or unchecked action must restore the actionbar hotkey color",
    );
}

fn assert_color_matches(actual: (f64, f64, f64), expected: (f64, f64, f64), context: &str) {
    let epsilon = 0.001;
    let matches = (actual.0 - expected.0).abs() < epsilon
        && (actual.1 - expected.1).abs() < epsilon
        && (actual.2 - expected.2).abs() < epsilon;
    assert!(
        matches,
        "{context}: expected rgb {:?}, got {:?}",
        expected, actual
    );
}
