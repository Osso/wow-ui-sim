//! `SecureHandler*` functions of the client's `SecureHandlers.lua`, loaded with
//! the restricted environment. The `frame:CallMethod` tests cover the
//! simulator's own frame method and use a bare environment.

use crate::common::restricted_addon_env;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

/// Defines `header()`, `named(name)` and `ref_name(frame, label)`. The vendor
/// functions require an explicitly protected header, and frame refs are read
/// through the restricted handle.
const FRAME_REF_HELPERS: &str = r#"
    function header()
        return CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
    end
    function named(name)
        return CreateFrame("Frame", name, UIParent)
    end
    function ref_name(frame, label)
        SecureHandlerExecute(frame, "local ref = self:GetFrameRef('" .. label .. "'); "
            .. "self:SetAttribute('refName', ref and ref:GetName() or 'nil')")
        return frame:GetAttribute("refName")
    end
"#;

fn frame_ref_env() -> WowLuaEnv {
    let env = restricted_addon_env();
    env.exec(FRAME_REF_HELPERS).expect("frame ref helpers");
    env
}

#[test]
fn set_frame_ref_round_trips_via_get_frame_ref() {
    let env = frame_ref_env();
    let lookup: bool = env
        .eval(
            r#"
            local frame = header()
            SecureHandlerSetFrameRef(frame, "MyRef", named("RoundTripRef"))
            return ref_name(frame, "MyRef") == "RoundTripRef"
            "#,
        )
        .unwrap();
    assert!(
        lookup,
        "SetFrameRef must stash the ref so GetFrameRef retrieves it"
    );
}

#[test]
fn set_frame_ref_scopes_per_frame() {
    let env = frame_ref_env();
    let isolated: bool = env
        .eval(
            r#"
            local a, b = header(), header()
            SecureHandlerSetFrameRef(a, "Shared", named("ScopedRef"))
            -- b never had Shared set -> nil
            return ref_name(b, "Shared") == "nil" and ref_name(a, "Shared") == "ScopedRef"
            "#,
        )
        .unwrap();
    assert!(isolated);
}

#[test]
fn set_frame_ref_overwrites_same_label() {
    let env = frame_ref_env();
    let overwrote: bool = env
        .eval(
            r#"
            local owner = header()
            SecureHandlerSetFrameRef(owner, "Label", named("FirstRef"))
            SecureHandlerSetFrameRef(owner, "Label", named("SecondRef"))
            return ref_name(owner, "Label") == "SecondRef"
            "#,
        )
        .unwrap();
    assert!(overwrote);
}

#[test]
fn set_frame_ref_rejects_invalid_args() {
    let env = frame_ref_env();
    let rejected: bool = env
        .eval(
            r#"
            local no_frame = pcall(SecureHandlerSetFrameRef, nil, "MyRef", nil)
            local bad_label = pcall(SecureHandlerSetFrameRef, header(), 42, nil)
            return not no_frame and not bad_label
            "#,
        )
        .unwrap();
    assert!(
        rejected,
        "vendor SecureHandlerSetFrameRef raises on invalid args"
    );
}

#[test]
fn execute_runs_body_with_self_bound_to_frame() {
    let env = restricted_addon_env();
    let captured: String = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", "SecureExecuteOwner", UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerExecute(owner, "self:SetAttribute('capturedName', self:GetName())")
            return owner:GetAttribute('capturedName') or ""
            "#,
        )
        .unwrap();
    assert_eq!(captured, "SecureExecuteOwner");
}

#[test]
fn execute_passes_no_extra_arguments_to_body() {
    let env = restricted_addon_env();
    let sum: f64 = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerExecute(owner, "self:SetAttribute('sum', (a or 0) + (b or 0))", 3, 4)
            return owner:GetAttribute('sum')
            "#,
        )
        .unwrap();
    assert_eq!(sum, 0.0);
}

#[test]
fn execute_uses_restricted_environment_without_global_table_access() {
    let env = restricted_addon_env();
    let leaked: String = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            _G.__secure_leak = "clean"
            SecureHandlerExecute(owner, "_G.__secure_leak = 'leaked'; self:SetAttribute('afterLeak', true)")
            return _G.__secure_leak .. ":" .. tostring(owner:GetAttribute('afterLeak'))
            "#,
        )
        .unwrap();
    assert_eq!(leaked, "clean:true");
}

#[test]
fn execute_restricted_environment_allows_math_string_and_print() {
    let env = restricted_addon_env();
    let result: String = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerExecute(owner, "local text = string.upper('ok') .. ':' .. math.max(2, 5); print(text); self:SetAttribute('allowed', text)")
            return owner:GetAttribute('allowed') or ""
            "#,
        )
        .unwrap();
    assert_eq!(result, "OK:5");
}

#[test]
fn execute_restricted_environment_allows_table_maxn_for_click_cast_loops() {
    let env = restricted_addon_env();
    let applied: String = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerExecute(owner, [[
                local keybinds = newtable()
                local count = 0
                for i = 1, table.maxn(keybinds) do
                    count = count + 1
                end
                self:SetAttribute("loopCount", count)
            ]])
            return tostring(owner:GetAttribute("loopCount"))
            "#,
        )
        .unwrap();
    assert_eq!(applied, "0");
}

classic_secret_values_fixture! {
// R88ae.4 supersedes this legacy registry expectation on Retail only.
#[cfg(not(feature = "profile-retail"))]
#[test]
fn callmethod_propagates_tainted_args_to_insecure_method() {
    let env = env();
    let (called, returned_is_secret): (bool, bool) = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent)
            function owner:Echo(value)
                return value
            end

            local payload = "secret-unit-identity"
            debug.settaintmode("rw")
            debug.setstacktaint("evil-addon")
            owner:SetAttribute('callmethodReturned', owner:CallMethod('Echo', payload))
            debug.setstacktaint(nil)

            local returned = owner:GetAttribute('callmethodReturned')
            return returned == payload, issecretvalue(returned)
            "#,
        )
        .unwrap();
    assert!(called);
    // UNKNOWN (Forever 1.60.1.70707): taint-driven secrecy of CallMethod returns unverified; pending decomp R88bh
    if !cfg!(feature = "client-wowforever") {
        assert!(returned_is_secret);
    }
}
}

#[test]
fn callmethod_does_not_poison_table_args_or_results() {
    let env = env();
    let (called, returned_is_secret): (bool, bool) = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent)
            function owner:Echo(value)
                return value
            end

            local payload = {}
            debug.settaintmode("rw")
            debug.setstacktaint("evil-addon")
            owner:SetAttribute('callmethodReturned', owner:CallMethod('Echo', payload))
            debug.setstacktaint(nil)

            local returned = owner:GetAttribute('callmethodReturned')
            return returned == payload, issecretvalue(returned)
            "#,
        )
        .unwrap();
    assert!(called);
    assert!(!returned_is_secret);
}

#[test]
fn execute_swallows_compile_and_runtime_errors() {
    let env = restricted_addon_env();
    let still_true: bool = env
        .eval(
            r#"
            local owner = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            -- Syntax error: should not bubble.
            SecureHandlerExecute(owner, "return @@@@@")
            -- Runtime error: should not bubble.
            SecureHandlerExecute(owner, "error('nope')")
            return true
            "#,
        )
        .unwrap();
    assert!(still_true);
}

// The wrapped button is explicitly protected: the vendor `GetFrameHandle(frame, true)`
// gives no handle for another frame, and then no body runs (RestrictedInfrastructure.lua).
#[test]
fn wrap_script_installs_pre_and_post_around_existing_handler() {
    let env = restricted_addon_env();
    let order: String = env
        .eval(
            r#"
            local frame = CreateFrame("Button", "WrapScriptBtn", UIParent, "SecureHandlerBaseTemplate")
            local header = CreateFrame("Frame", "WrapScriptHeader", UIParent, "SecureHandlerBaseTemplate")
            local function record(tag)
                header:SetAttribute('log', (header:GetAttribute('log') or '') .. tag .. '|')
            end
            -- Original: records "mid"
            frame:SetScript("OnClick", function() record("mid") end)
            -- The post body runs only when the pre body returns a message.
            SecureHandlerWrapScript(frame, "OnClick", header,
                "owner:SetAttribute('log', (owner:GetAttribute('log') or '') .. 'pre:' .. owner:GetName() .. '|'); return nil, 'message'",
                "owner:SetAttribute('log', (owner:GetAttribute('log') or '') .. 'post:' .. owner:GetName() .. '|')"
            )
            frame:GetScript("OnClick")(frame)
            return header:GetAttribute('log') or ''
            "#,
        )
        .unwrap();
    assert_eq!(
        order, "pre:WrapScriptHeader|mid|post:WrapScriptHeader|",
        "wrapped handler should run pre(header)/original(frame)/post(header)"
    );
}

#[test]
fn wrap_script_runs_even_without_existing_handler() {
    let env = restricted_addon_env();
    let fired: bool = env
        .eval(
            r#"
            local frame = CreateFrame("Button", nil, UIParent, "SecureHandlerBaseTemplate")
            local header = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerWrapScript(frame, "OnClick", header,
                "owner:SetAttribute('fired', true)",
                nil
            )
            frame:GetScript("OnClick")(frame)
            return header:GetAttribute('fired') == true
            "#,
        )
        .unwrap();
    assert!(fired);
}

#[test]
fn wrap_script_post_body_is_optional() {
    let env = restricted_addon_env();
    let pre_only: bool = env
        .eval(
            r#"
            local frame = CreateFrame("Button", nil, UIParent, "SecureHandlerBaseTemplate")
            local header = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            SecureHandlerWrapScript(frame, "OnClick", header,
                "owner:SetAttribute('preCalled', true)"
                -- no postBody
            )
            frame:GetScript("OnClick")(frame)
            return header:GetAttribute('preCalled') == true
            "#,
        )
        .unwrap();
    assert!(pre_only);
}

#[test]
fn wrap_script_bad_pre_body_stops_the_click_but_bad_post_body_does_not() {
    let env = restricted_addon_env();
    let (pre_failed, post_original_ran): (bool, bool) = env
        .eval(
            r#"
            local header = CreateFrame("Frame", nil, UIParent, "SecureHandlerBaseTemplate")
            local function click(pre, post)
                local frame = CreateFrame("Button", nil, UIParent, "SecureHandlerBaseTemplate")
                local ran = false
                frame:SetScript("OnClick", function() ran = true end)
                SecureHandlerWrapScript(frame, "OnClick", header, pre, post)
                local ok = pcall(frame:GetScript("OnClick"), frame)
                return ok, ran
            end
            local pre_ok, pre_ran = click("error('bad pre')")
            local _, post_ran = click("return nil, 'message'", "error('bad post')")
            return not pre_ok and not pre_ran, post_ran
            "#,
        )
        .unwrap();
    assert!(pre_failed, "a failing pre body aborts before the original");
    assert!(post_original_ran, "the original runs before the post body");
}
