//! Tests for secure state drivers and secure frame helper globals.

#[cfg(feature = "client-wrath")]
use crate::common;
#[cfg(not(feature = "client-wrath"))]
use crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env;
#[cfg(feature = "client-wrath")]
use crate::common::blizzard_addon_harness::new_blizzard_addon_env;
use crate::common::blizzard_ui_dir;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// The restricted name that has `ChildUpdate`. Wrath frame handles do not; its
/// snippets call it on `control` (wrath/FrameXML/SecureHandlers.lua:869).
#[cfg(feature = "client-wrath")]
const CHILD_UPDATE_CALLER: &str = "control";
#[cfg(not(feature = "client-wrath"))]
const CHILD_UPDATE_CALLER: &str = "self";

/// The driver globals exist only through the client's SecureStateDriver.lua.
#[cfg(not(feature = "client-wrath"))]
fn driver_env() -> WowLuaEnv {
    let roots = ["Blizzard_RestrictedAddOnEnvironment"];
    build_blizzard_addon_closure_env(&blizzard_ui_dir(), &roots, &[]).0
}

/// Wrath loads the driver file from FrameXML.
#[cfg(feature = "client-wrath")]
fn driver_env() -> WowLuaEnv {
    let env = new_blizzard_addon_env(&blizzard_ui_dir());
    common::load_profile_framexml(&env);
    env
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_state_drivers_apply_visibility_and_attributes() {
    let env = driver_env();
    let (shown, state_hidden, custom_state, numeric_state, nil_state): (
        bool,
        bool,
        String,
        i32,
        bool,
    ) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            frame:Show()

            RegisterStateDriver(frame, "visibility", "hide")
            RegisterAttributeDriver(frame, "state-custom", "active")
            RegisterAttributeDriver(frame, "state-count", "17")
            RegisterAttributeDriver(frame, "state-empty", "nil")

            return frame:IsShown(),
                frame:GetAttribute("statehidden"),
                frame:GetAttribute("state-custom"),
                frame:GetAttribute("state-count"),
                frame:GetAttribute("state-empty") == nil
            "#,
        )
        .unwrap();
    assert!(
        !shown,
        "visibility drivers should immediately hide frames for the hide state"
    );
    assert!(
        state_hidden,
        "visibility drivers should mark hidden frames with statehidden"
    );
    assert!(
        custom_state == "active",
        "attribute drivers should resolve string values onto frame attributes"
    );
    assert_eq!(
        numeric_state, 17,
        "attribute drivers should coerce numeric strings to numbers"
    );
    assert!(
        nil_state,
        "attribute drivers should treat the literal nil token as an unset attribute"
    );
}

/// Wrath's FrameXML/SecureStateDriver.lua writes the clause text unchanged,
/// sets no `statehidden` and has no attribute-driver functions.
#[cfg(feature = "client-wrath")]
#[test]
fn test_state_drivers_apply_visibility_and_attributes() {
    let env = driver_env();
    let result: String = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            frame:Show()

            RegisterStateDriver(frame, "visibility", "hide")
            RegisterStateDriver(frame, "custom", "active")
            RegisterStateDriver(frame, "count", "17")
            RegisterStateDriver(frame, "empty", "nil")

            return table.concat({
                tostring(frame:IsShown()),
                tostring(frame:GetAttribute("statehidden")),
                frame:GetAttribute("state-custom"),
                type(frame:GetAttribute("state-count")),
                type(frame:GetAttribute("state-empty")),
                type(RegisterAttributeDriver),
                type(UnregisterAttributeDriver),
            }, ",")
            "#,
        )
        .unwrap();
    assert_eq!(result, "false,nil,active,string,string,nil,nil");
}

#[test]
fn test_state_driver_resolves_first_matching_clause_and_runs_state_snippet() {
    let env = driver_env();
    let (shown, state_value, fade_value): (bool, String, bool) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, nil, "SecureHandlerStateTemplate")
            frame:Show()
            frame:SetAttribute("_onstate-vis", [[
                if newstate == "show" then
                    self:Show()
                    self:SetAttribute("fade", false)
                elseif newstate == "hide" then
                    self:Hide()
                end
            ]])

            RegisterStateDriver(frame, "vis", "[petbattle]hide;hide;show")

            return frame:IsShown(),
                frame:GetAttribute("state-vis"),
                frame:GetAttribute("fade") == false
            "#,
        )
        .unwrap();

    assert!(
        !shown,
        "unconditional hide clauses should win over later fallback show clauses"
    );
    assert_eq!(state_value, "hide");
    assert!(
        !fade_value,
        "hide state should run the secure state snippet rather than the show branch"
    );
}

#[test]
fn test_state_attribute_set_runs_matching_state_snippet() {
    let env = driver_env();
    let (shown, ran_state): (bool, String) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, nil, "SecureHandlerStateTemplate")
            frame:Show()
            frame:SetAttribute("_onstate-vis", [[
                self:SetAttribute("ran", tostring(newstate))
                if newstate == "hide" then
                    self:Hide()
                end
            ]])

            frame:SetAttribute("state-vis", "hide")

            return frame:IsShown(),
                frame:GetAttribute("ran")
            "#,
        )
        .unwrap();

    assert!(
        !shown,
        "state attribute changes should execute matching _onstate snippets"
    );
    assert_eq!(ran_state, "hide");
}

#[test]
fn state_snippets_need_the_state_template() {
    let env = driver_env();
    let ignored: bool = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, nil, "SecureFrameTemplate")
            frame:SetAttribute("_onstate-vis", [[ self:SetAttribute("ran", true) ]])
            frame:SetAttribute("state-vis", "hide")
            return frame:GetAttribute("ran") == nil
            "#,
        )
        .unwrap();
    assert!(
        ignored,
        "only SecureHandlerStateTemplate runs _onstate snippets"
    );
}

#[test]
fn test_child_update_runs_matching_protected_child_snippet() {
    let env = driver_env();
    let action: i32 = env
        .eval(&format!(
            r#"
            local parent = CreateFrame(
                "Frame", "ChildUpdateParent", nil, "SecureHandlerBaseTemplate")
            local child = CreateFrame("Button", "ChildUpdateChild", parent)
            A_Admin.SetFrameProtected("ChildUpdateChild", true)

            child:SetAttributeNoHandler(
                "_childupdate-page",
                "self:SetAttribute('action', (tonumber(message) or 1) * 12)"
            )
            SecureHandlerExecute(parent, [[ {CHILD_UPDATE_CALLER}:ChildUpdate("page", 3) ]])

            return child:GetAttribute("action")
            "#
        ))
        .unwrap();

    assert_eq!(action, 36);
}

#[test]
fn test_state_driver_snippet_can_call_child_update() {
    let env = driver_env();
    let action: i32 = env
        .eval(&format!(
            r#"
            local parent = CreateFrame(
                "Frame", "StateDriverChildUpdateParent", nil, "SecureHandlerStateTemplate")
            local child = CreateFrame("Button", "StateDriverChildUpdateChild", parent)
            A_Admin.SetFrameProtected("StateDriverChildUpdateChild", true)

            parent:SetAttributeNoHandler("_onstate-page", [[
                local page = tonumber(newstate) or 1
                self:SetAttribute("actionpage", page)
                {CHILD_UPDATE_CALLER}:ChildUpdate("page", page)
            ]])
            child:SetAttributeNoHandler(
                "_childupdate-page",
                "self:SetAttribute('action', (tonumber(message) or 1) * 12)"
            )

            RegisterStateDriver(parent, "page", "3")

            return child:GetAttribute("action")
            "#
        ))
        .unwrap();

    assert_eq!(action, 36);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_unregister_state_drivers_leaves_last_resolved_values_in_place() {
    let env = driver_env();
    let (shown, custom_state): (bool, String) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            frame:Show()

            RegisterStateDriver(frame, "visibility", "hide")
            RegisterAttributeDriver(frame, "state-custom", "active")
            UnregisterStateDriver(frame, "visibility")
            UnregisterAttributeDriver(frame, "state-custom")

            return frame:IsShown(), frame:GetAttribute("state-custom")
            "#,
        )
        .unwrap();
    assert!(
        !shown,
        "unregister should stop future updates, not force a visibility reset"
    );
    assert_eq!(
        custom_state, "active",
        "unregister should preserve the last resolved attribute value"
    );
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_unregister_state_drivers_leaves_last_resolved_values_in_place() {
    let env = driver_env();
    let (shown, custom_state): (bool, String) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            frame:Show()

            RegisterStateDriver(frame, "visibility", "hide")
            RegisterStateDriver(frame, "custom", "active")
            UnregisterStateDriver(frame, "visibility")
            UnregisterStateDriver(frame, "custom")

            return frame:IsShown(), frame:GetAttribute("state-custom")
            "#,
        )
        .unwrap();
    assert!(
        !shown,
        "unregister should stop future updates, not force a visibility reset"
    );
    assert_eq!(
        custom_state, "active",
        "unregister should preserve the last resolved attribute value"
    );
}

#[test]
fn state_driver_globals_come_from_the_vendor_file() {
    let env = driver_env();
    let mut names = vec!["RegisterStateDriver", "UnregisterStateDriver"];
    if !cfg!(feature = "client-wrath") {
        names.extend(["RegisterAttributeDriver", "UnregisterAttributeDriver"]);
    }
    for func in names {
        let is_func: bool = env
            .eval(&format!("return type({func}) == 'function'"))
            .unwrap();
        assert!(is_func, "{func} should be a function");
    }
}

/// A protected `DriverProbe` frame that records its OnShow and OnHide calls.
const CREATE_DRIVER_PROBE: &str = r#"
    DriverLog = {}
    DriverProbe = CreateFrame("Frame", "DriverProbe", nil, "SecureFrameTemplate")
    DriverProbe:SetScript("OnShow", function() DriverLog[#DriverLog + 1] = "show" end)
    DriverProbe:SetScript("OnHide", function() DriverLog[#DriverLog + 1] = "hide" end)
"#;

fn driver_log(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(DriverLog, ' ')").unwrap()
}

#[test]
fn visibility_driver_runs_show_and_hide_scripts_only_on_a_change() {
    let env = driver_env();
    env.exec(CREATE_DRIVER_PROBE).unwrap();

    env.exec("RegisterStateDriver(DriverProbe, 'visibility', 'show')")
        .unwrap();
    assert_eq!(driver_log(&env), "");
    env.exec(
        r#"
        RegisterStateDriver(DriverProbe, "visibility", "hide")
        RegisterStateDriver(DriverProbe, "visibility", "hide")
        "#,
    )
    .unwrap();
    assert_eq!(driver_log(&env), "hide");
    env.exec(
        r#"
        RegisterStateDriver(DriverProbe, "visibility", "show")
        RegisterStateDriver(DriverProbe, "visibility", "show")
        "#,
    )
    .unwrap();
    assert_eq!(driver_log(&env), "hide show");
}

#[test]
fn visibility_driver_hides_and_shows_a_protected_frame_across_combat() {
    let env = driver_env();
    env.exec(CREATE_DRIVER_PROBE).unwrap();
    env.exec("RegisterStateDriver(DriverProbe, 'visibility', '[combat]hide;show')")
        .unwrap();

    env.exec("A_Admin.SetInCombat(true)").unwrap();
    env.fire_on_update(0.3).unwrap();
    env.fire_on_update(0.3).unwrap();
    assert_eq!(driver_log(&env), "hide");

    env.exec("A_Admin.SetInCombat(false)").unwrap();
    env.fire_on_update(0.3).unwrap();
    env.fire_on_update(0.3).unwrap();
    assert_eq!(driver_log(&env), "hide show");
}

#[test]
fn test_securecallmethod_returns_values() {
    let env = env();
    let result: i32 = env
        .eval(
            r#"
            local obj = { Add = function(self, a, b) return a + b end }
            return securecallmethod(obj, "Add", 3, 7)
            "#,
        )
        .unwrap();
    assert_eq!(result, 10);
}

#[test]
fn test_securecallmethod_swallows_errors() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            local obj = { Bad = function() error("boom") end }
            securecallmethod(obj, "Bad")
            return true
            "#,
        )
        .unwrap();
    assert!(result, "securecallmethod should swallow errors");
}

#[test]
fn test_securecallmethod_missing_method() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            local obj = {}
            local r = securecallmethod(obj, "Nope")
            return r == nil
            "#,
        )
        .unwrap();
    assert!(result, "missing method should return nil");
}

// ============================================================================
// CreateSecureDelegate
// ============================================================================

/// FrameScriptDocumentation declares CreateSecureDelegate on every profile
/// except Wrath and securecopy only on Retail, PTR and Forever.
#[test]
fn secure_helpers_publish_on_declaring_profiles_only() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let (delegate, copy): (String, String) = env()
        .eval("return type(CreateSecureDelegate), type(securecopy)")
        .unwrap();
    let declares_copy = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    assert_eq!(delegate == "function", ACTIVE != ClientProfile::Wrath);
    assert_eq!(copy == "function", declares_copy);
}

// Wrath's generated FrameScriptDocumentation does not declare CreateSecureDelegate.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_secure_delegate_passes_arguments_and_returns_values() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local function myFunc(a, b) return a + b end
            local delegate = CreateSecureDelegate(myFunc)
            local function addon() return delegate(40, 2) end
            debug.setobjecttaint(addon, 'DelegateProbe')
            local sum = addon()
            return tostring(delegate ~= myFunc) .. ':' .. sum
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "true:42",
        "delegates pass arguments and return values through for tainted callers"
    );
}

// Wrath's generated FrameScriptDocumentation does not declare CreateSecureDelegate.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_secure_delegate_survives_nil() {
    let env = env();
    // Simulate what EnvironmentCleanup does, then restore
    let result: bool = env
        .eval(
            r#"
            local function myFunc() return 42 end
            -- EnvironmentCleanup nils it
            CreateSecureDelegate = nil
            assert(CreateSecureDelegate == nil, "should be nil after cleanup")
            return true
            "#,
        )
        .unwrap();
    assert!(result);

    // Restore it (as the loader does after EnvironmentCleanup)
    env.restore_post_cleanup_globals();

    let result: bool = env
        .eval(
            r#"
            local function myFunc() return 42 end
            local delegate = CreateSecureDelegate(myFunc)
            return delegate() == 42
            "#,
        )
        .unwrap();
    assert!(
        result,
        "CreateSecureDelegate should work after restore_post_cleanup_globals"
    );
}

#[test]
fn test_post_cleanup_restore_preserves_existing_globals() {
    let env = env();
    env.exec(
        r#"
        GetTime = function() return "blizzard-gettime" end
        ToggleCharacter = function() return "blizzard-toggle-character" end
        "#,
    )
    .unwrap();

    env.restore_post_cleanup_globals();

    let result: (String, String) = env
        .eval(
            r#"
            return GetTime(), ToggleCharacter()
            "#,
        )
        .unwrap();

    assert_eq!(
        result,
        (
            "blizzard-gettime".to_string(),
            "blizzard-toggle-character".to_string()
        ),
        "EnvironmentCleanup restore must not rerun base global registration over loaded Blizzard globals"
    );
}

#[test]
fn test_post_cleanup_restore_does_not_create_character_subframes() {
    let env = env();
    env.exec("CHARACTERFRAME_SUBFRAMES = nil").unwrap();

    env.restore_post_cleanup_globals();

    let exists: bool = env
        .eval("return CHARACTERFRAME_SUBFRAMES ~= nil")
        .expect("character subframe global probe should run");

    assert!(
        !exists,
        "EnvironmentCleanup restore must not synthesize CharacterFrame.lua globals"
    );
}
