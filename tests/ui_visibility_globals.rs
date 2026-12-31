//! Integration tests for `SetUIVisibility` / `SetInWorldUIVisibility`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn ui_visibility_globals_are_registered() {
    let env = env();
    let (set_ui_ty, set_in_world_ty): (String, String) = env
        .eval("return type(SetUIVisibility), type(SetInWorldUIVisibility)")
        .unwrap();
    assert_eq!(set_ui_ty, "function");
    assert_eq!(set_in_world_ty, "function");
}

#[test]
fn set_ui_visibility_toggles_ui_parent_visibility() {
    let env = env();

    env.exec("SetUIVisibility(false)").unwrap();
    let hidden: bool = env.eval("return not UIParent:IsShown()").unwrap();
    assert!(
        hidden,
        "UIParent should be hidden after SetUIVisibility(false)"
    );

    env.exec("SetUIVisibility(true)").unwrap();
    let shown: bool = env.eval("return UIParent:IsShown()").unwrap();
    assert!(
        shown,
        "UIParent should be shown after SetUIVisibility(true)"
    );
}

/// Clean room answer 546: the scripts run as for `UIParent:Hide()`, a child before its parent.
#[test]
fn set_ui_visibility_runs_the_scripts_of_the_visible_frames() {
    env()
        .exec(
            r#"
            local log = {}
            local function watched(name, parent)
                local frame = CreateFrame("Frame", nil, parent)
                frame:SetScript("OnShow", function() log[#log + 1] = name .. ":show" end)
                frame:SetScript("OnHide", function() log[#log + 1] = name .. ":hide" end)
                return frame
            end
            local window = watched("window", UIParent)
            watched("child", window)
            watched("hidden", window):Hide()
            local function events_of(visible)
                log = {}
                SetUIVisibility(visible)
                return table.concat(log, ",")
            end
            assert(events_of(false) == "child:hide,window:hide", table.concat(log, ","))
            assert(events_of(false) == "", "no change, no script")
            assert(window:IsShown() and not window:IsVisible())
            assert(events_of(true) == "child:show,window:show", table.concat(log, ","))
            "#,
        )
        .unwrap();
}

/// As a plain `UIParent:Show()`: an addon can read the state again.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn set_ui_visibility_clears_a_secret_shown_state() {
    env()
        .exec(
            r#"
            local function addon() return pcall(UIParent.IsShown, UIParent) end
            debug.setobjecttaint(addon, "VisibilityProbe")
            UIParent:SetShown(secretwrap(false))
            assert(not securecall(addon), "a secret state is not readable")
            SetUIVisibility(true)
            local is_readable, is_shown = securecall(addon)
            assert(is_readable and is_shown)
            "#,
        )
        .unwrap();
}

#[test]
fn open_world_map_maximized_does_not_error_on_set_ui_visibility() {
    let env = env();
    env.exec("SetCVar('miniWorldMap', 0)").unwrap();
    env.exec("OpenWorldMap()")
        .expect("OpenWorldMap maximize path should not error on SetUIVisibility");
}
