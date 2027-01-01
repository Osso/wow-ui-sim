//! Tests for HookScript return value and GetScript integration.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::loader::{LoadTiming, create_frame_from_xml};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{XmlElement, parse_xml, register_template};

fn register_hook_xml_template(xml: &str, name: &str, widget_type: &str) {
    let ui = parse_xml(xml).unwrap();
    match &ui.elements[0] {
        XmlElement::Frame(frame) | XmlElement::Button(frame) | XmlElement::EditBox(frame) => {
            register_template(name, widget_type, frame.clone());
        }
        _ => panic!("expected frame-like element"),
    }
}

fn create_hook_xml_frame(env: &WowLuaEnv, xml: &str, widget_type: &str) {
    let ui = parse_xml(xml).unwrap();
    match &ui.elements[0] {
        XmlElement::Frame(frame) | XmlElement::Button(frame) | XmlElement::EditBox(frame) => {
            create_frame_from_xml(
                &env.loader_env(),
                frame,
                widget_type,
                None,
                None,
                None,
                &mut LoadTiming::default(),
            )
            .unwrap();
        }
        _ => panic!("expected frame-like element"),
    }
}

#[test]
fn hook_script_preserves_original_and_addon_hook_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:Hide()
        local originalSecure, hookSecure
        frame:SetScript('OnShow', function() originalSecure = issecure() end)
        local function addon()
            frame:HookScript('OnShow', function() hookSecure = issecure() end)
            assert(not issecure(), 'hook construction cleared addon caller')
        end
        debug.setobjecttaint(addon, 'HookOriginAddon')
        addon()
        frame:Show()
        assert(originalSecure == true, 'hook wrapper tainted the trusted original')
        assert(hookSecure == false, 'addon hook became secure')
    "#,
    )
    .unwrap();
}

#[test]
fn secure_function_hook_preserves_original_origin_and_results() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local originalSecure, hookSecure
        HookOriginFunction = function(value)
            originalSecure = issecure()
            return value, nil, 3
        end
        local function addon()
            hooksecurefunc('HookOriginFunction', function() hookSecure = issecure() end)
            assert(not issecure(), 'hook construction cleared addon caller')
        end
        debug.setobjecttaint(addon, 'HookOriginAddon')
        assert(securecall(pcall, addon))
        local first, gap, third = HookOriginFunction(7)
        assert(first == 7 and gap == nil and third == 3)
        assert(originalSecure == true and hookSecure == false)
        assert(not issecretvalue(HookOriginFunction))
        assert(issecurevariable('HookOriginFunction'))
        local function call_from_addon() HookOriginFunction(8) end
        debug.setobjecttaint(call_from_addon, 'HookCallerAddon')
        assert(securecall(pcall, call_from_addon))
        assert(originalSecure == false and hookSecure == false,
            'calling a hooked function must not clear its caller taint')
    "#,
    )
    .unwrap();
}

#[test]
fn test_hook_script_returns_true() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        f:SetScript("OnShow", function() end)
        return f:HookScript("OnShow", function() end)
    "#,
        )
        .unwrap();
    assert!(result, "HookScript should return true");
}

#[test]
fn test_get_script_returns_different_function_after_hook() {
    let env = WowLuaEnv::new().unwrap();
    let changed: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        f:SetScript("OnShow", function() end)
        local original = f:GetScript("OnShow")
        f:HookScript("OnShow", function() end)
        return original ~= f:GetScript("OnShow")
    "#,
        )
        .unwrap();
    assert!(
        changed,
        "GetScript should return a different function after HookScript"
    );
}

#[test]
fn test_hook_script_chains_original_then_hook() {
    let env = WowLuaEnv::new().unwrap();
    let order: Vec<String> = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        local order = {}
        f:SetScript("OnShow", function() table.insert(order, "original") end)
        f:HookScript("OnShow", function() table.insert(order, "hook") end)
        local handler = f:GetScript("OnShow")
        handler(f)
        return order
    "#,
        )
        .unwrap();
    assert_eq!(order, vec!["original", "hook"]);
}

#[test]
fn test_hook_script_with_no_existing_handler() {
    let env = WowLuaEnv::new().unwrap();
    let called: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        local called = false
        f:HookScript("OnShow", function() called = true end)
        local handler = f:GetScript("OnShow")
        handler(f)
        return called
    "#,
        )
        .unwrap();
    assert!(
        called,
        "Hook should be callable via GetScript when no prior handler exists"
    );
}

#[test]
fn test_hook_script_rejects_pre_and_post_binding_slots() {
    let env = WowLuaEnv::new().unwrap();
    let (
        hook0_empty,
        hook2_empty,
        get0_nil,
        get2_nil,
        normal_hook,
        hook0_after_set,
        hook2_after_set,
        called,
    ): (bool, bool, bool, bool, bool, bool, bool, Vec<String>) = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        local hook0Empty = f:HookScript("OnShow", function() end, 0)
        local hook2Empty = f:HookScript("OnShow", function() end, 2)
        local get0Nil = f:GetScript("OnShow", 0) == nil
        local get2Nil = f:GetScript("OnShow", 2) == nil

        local normalHook = f:HookScript("OnShow", function() end)
        local called = {}
        f:SetScript("OnShow", function() table.insert(called, "normalSet") end)
        local hook0AfterSet = f:HookScript("OnShow", function() table.insert(called, "slot0") end, 0)
        local hook2AfterSet = f:HookScript("OnShow", function() table.insert(called, "slot2") end, 2)
        f:GetScript("OnShow")(f)
        return hook0Empty, hook2Empty, get0Nil, get2Nil, normalHook, hook0AfterSet, hook2AfterSet, called
    "#,
        )
        .unwrap();

    assert!(!hook0_empty);
    assert!(!hook2_empty);
    assert!(get0_nil);
    assert!(get2_nil);
    assert!(normal_hook);
    assert!(!hook0_after_set);
    assert!(!hook2_after_set);
    assert_eq!(called, ["normalSet"]);
}

#[test]
fn test_multiple_hook_scripts_chain_in_order() {
    let env = WowLuaEnv::new().unwrap();
    let order: Vec<String> = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        local order = {}
        f:SetScript("OnShow", function() table.insert(order, "original") end)
        f:HookScript("OnShow", function() table.insert(order, "hook1") end)
        f:HookScript("OnShow", function() table.insert(order, "hook2") end)
        local handler = f:GetScript("OnShow")
        handler(f)
        return order
    "#,
        )
        .unwrap();
    assert_eq!(order, vec!["original", "hook1", "hook2"]);
}

#[test]
fn test_scroll_frame_accepts_horizontal_scroll_script() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local frame = CreateFrame("ScrollFrame", "HorizontalScrollScriptFrame", UIParent)
        frame:SetScript("OnHorizontalScroll", function() end)
        frame:HookScript("OnHorizontalScroll", function() end)
        return frame:HasScript("OnHorizontalScroll")
    "#,
        )
        .unwrap();

    assert!(result, "ScrollFrame should support OnHorizontalScroll");
}

#[test]
fn test_set_script_invalid_handler_errors() {
    let env = WowLuaEnv::new().unwrap();
    let result = env.exec(
        r#"
        local f = CreateFrame("Frame")
        f:SetScript("OnNotARealScript", function() end)
    "#,
    );
    assert!(
        result.is_err(),
        "SetScript with unknown handler name should error"
    );
    let err = result.unwrap_err().to_string();
    // Wrath names the handler, not the method.
    let expected = if ACTIVE == ClientProfile::Wrath {
        "OnNotARealScript"
    } else {
        "SetScript"
    };
    assert!(err.contains(expected), "expected {expected}, got: {err}");
}

#[test]
fn test_frame_supports_enable_disable_scripts() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
            local f = CreateFrame("Frame")
            f:SetScript("OnEnable", function() end)
            f:SetScript("OnDisable", function() end)
            return f:HasScript("OnEnable") and f:HasScript("OnDisable")
            "#,
        )
        .unwrap();
    assert!(result, "plain Frame should accept OnEnable and OnDisable");
}

#[test]
fn test_has_script_returns_false_for_onclick_on_plain_frame() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        return f:HasScript("OnClick")
    "#,
        )
        .unwrap();
    assert!(!result, "Plain Frame should not support OnClick");
}

#[test]
fn test_has_script_returns_true_for_onclick_on_button() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local b = CreateFrame("Button")
        return b:HasScript("OnClick")
    "#,
        )
        .unwrap();
    assert!(result, "Button should support OnClick");
}

#[test]
fn test_has_script_returns_false_for_bogus_name() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        return f:HasScript("OnNotARealScript")
    "#,
        )
        .unwrap();
    assert!(
        !result,
        "HasScript should return false for unknown handler names"
    );
}

#[test]
fn test_has_script_returns_true_for_base_handlers_on_frame() {
    let env = WowLuaEnv::new().unwrap();
    let result: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        return f:HasScript("OnShow") and f:HasScript("OnUpdate") and f:HasScript("OnEvent")
    "#,
        )
        .unwrap();
    assert!(
        result,
        "Frame should support base handlers OnShow, OnUpdate, OnEvent"
    );
}

/// The 3.3.5a `UI.xsd` (line 220) declares `OnDoubleClick` for each frame type. On the other
/// clients a plain frame does not have it (`tests/script_support.rs`).
#[cfg(feature = "client-wrath")]
#[test]
fn test_set_script_allows_ondoubleclick_on_plain_frame() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame("Frame")
        local function handler() end
        f:SetScript("OnDoubleClick", handler)
        assert(f:HasScript("OnDoubleClick") and f:GetScript("OnDoubleClick") == handler)
    "#,
    )
    .unwrap();
}

/// `tests/script_support.rs` has the other clients.
#[cfg(feature = "client-wrath")]
#[test]
fn has_script_combines_shared_and_type_scripts() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame, box = CreateFrame("Frame"), CreateFrame("EditBox")
        local model = CreateFrame("PlayerModel")
        for _, object in ipairs({ frame, box, model }) do assert(object:HasScript("OnShow")) end
        assert(box:HasScript("OnTextChanged") and not frame:HasScript("OnTextChanged"))
        assert(model:HasScript("OnModelLoaded") and not frame:HasScript("OnModelLoaded"))
    "#,
    )
    .unwrap();
}

const HOOK_ERROR_LUA: &str = r#"
HookScriptErrors = {}
seterrorhandler(function(msg) table.insert(HookScriptErrors, msg) end)
HookScriptOrder = {}
local frame = CreateFrame('Frame')
frame:SetScript('OnShow', function() table.insert(HookScriptOrder, 'original') end)
frame:HookScript('OnShow', function()
    table.insert(HookScriptOrder, 'hook1')
    error('hook1 boom')
end)
frame:HookScript('OnShow', function() table.insert(HookScriptOrder, 'hook2') end)
local handler = frame:GetScript('OnShow')
assert(type(handler) == 'function')
handler(frame)
"#;

const NUMERIC_HOOK_ERROR_LUA: &str = r#"
NumericHookErrors = {}
seterrorhandler(function(msg) table.insert(NumericHookErrors, msg) end)
NumericHookOrder = {}
local frame = CreateFrame('Frame')
frame:SetScript('OnShow', function() table.insert(NumericHookOrder, 'original') end)
frame:HookScript('OnShow', function()
    table.insert(NumericHookOrder, 'hook1')
    error(42, 0)
end)
frame:HookScript('OnShow', function() table.insert(NumericHookOrder, 'hook2') end)
frame:GetScript('OnShow')(frame)
"#;

fn assert_hook_error_frames(report: &str) {
    assert!(
        report.contains("[C]: in function 'error'"),
        "missing error frame: {report}"
    );
    assert!(
        report.contains("(string):9: in function <(string):7>"),
        "missing hook frame: {report}"
    );
}

#[test]
fn hook_script_hook_error_is_reported_and_outer_hooks_continue() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_ERROR_LUA).unwrap();
    let order: String = env
        .eval("return table.concat(HookScriptOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #HookScriptErrors").unwrap();
    let error: String = env.eval("return HookScriptErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "hook error should report once");
    let logged = env.state().borrow().lua_errors.join("\n");
    assert!(logged.contains("hook1 boom"), "error was: {logged}");
    assert_hook_error_frames(&logged);
    assert!(error.ends_with(": hook1 boom"), "handler got: {error}");
}

#[test]
fn hook_script_numeric_hook_error_preserves_value_and_traceback() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(NUMERIC_HOOK_ERROR_LUA).unwrap();
    let order: String = env
        .eval("return table.concat(NumericHookOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #NumericHookErrors").unwrap();
    let error: String = env.eval("return NumericHookErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "numeric hook error should report once");
    let logged = env.state().borrow().lua_errors.join("\n");
    let expected = if ACTIVE.shares_retail_12_api() {
        "UNKNOWN ERROR"
    } else {
        "42"
    };
    assert_eq!(error, expected, "the handler gets no traceback");
    assert!(
        logged.starts_with("42\nstack traceback:"),
        "value lost: {logged}"
    );
    assert!(!logged.contains("script error"), "substitution: {logged}");
    assert_hook_error_frames(&logged);
}

const NON_UTF8_HOOK_ERROR_LUA: &str = r#"
NonUtf8HookErrors = {}
seterrorhandler(function(msg) table.insert(NonUtf8HookErrors, msg) end)
NonUtf8HookOrder = {}
local frame = CreateFrame('Frame')
frame:SetScript('OnShow', function() table.insert(NonUtf8HookOrder, 'original') end)
frame:HookScript('OnShow', function()
    table.insert(NonUtf8HookOrder, 'hook1')
    RunScript("error(string.char(98, 111, 111, 109, 255), 0)")
end)
frame:HookScript('OnShow', function() table.insert(NonUtf8HookOrder, 'hook2') end)
frame:GetScript('OnShow')(frame)
"#;

#[test]
fn hook_script_non_utf8_string_hook_error_preserves_readable_frames() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(NON_UTF8_HOOK_ERROR_LUA).unwrap();
    let order: String = env
        .eval("return table.concat(NonUtf8HookOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #NonUtf8HookErrors").unwrap();
    let error: String = env.eval("return NonUtf8HookErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "non-UTF-8 hook error should report once");
    let logged = env.state().borrow().lua_errors.join("\n");
    for report in [&logged, &error] {
        assert!(report.starts_with("boom"), "readable prefix lost: {report}");
    }
    assert!(!error.contains("stack traceback:"), "handler got: {error}");
    assert!(
        logged.contains("(string):9: in function <(string):7>"),
        "missing hook frame: {logged}"
    );
}

const THREAD_HOOK_ERROR_LUA: &str = r#"
ThreadHookOrder = {}
ThreadHookErrors = {}
seterrorhandler(function(msg) table.insert(ThreadHookErrors, msg) end)
local frame = CreateFrame('Frame')
frame:SetScript('OnShow', function() table.insert(ThreadHookOrder, 'original') end)
frame:HookScript('OnShow', function()
    table.insert(ThreadHookOrder, 'hook1')
    error(coroutine.create(function() end), 0)
end)
frame:HookScript('OnShow', function() table.insert(ThreadHookOrder, 'hook2') end)
frame:GetScript('OnShow')(frame)
"#;

const FALSE_HOOK_ERROR_LUA: &str = r#"
FalseHookOrder = {}
FalseHookErrors = {}
seterrorhandler(function(msg) table.insert(FalseHookErrors, msg) end)
local frame = CreateFrame('Frame')
frame:SetScript('OnShow', function() table.insert(FalseHookOrder, 'original') end)
frame:HookScript('OnShow', function()
    table.insert(FalseHookOrder, 'hook1')
    error(false, 0)
end)
frame:HookScript('OnShow', function() table.insert(FalseHookOrder, 'hook2') end)
frame:GetScript('OnShow')(frame)
"#;

#[test]
fn hook_script_thread_hook_error_preserves_traceback_frames() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(THREAD_HOOK_ERROR_LUA).unwrap();
    let order: String = env
        .eval("return table.concat(ThreadHookOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #ThreadHookErrors").unwrap();
    let error: String = env.eval("return ThreadHookErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "thread hook error should report once");
    let logged = env.state().borrow().lua_errors.join("\n");
    assert_eq!(error, "UNKNOWN ERROR", "the handler gets no traceback");
    assert!(
        logged.starts_with("script error (thread)\nstack traceback:"),
        "value lost: {logged}"
    );
    assert_hook_error_frames(&logged);
}

#[test]
fn hook_script_false_hook_error_preserves_traceback_frames() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FALSE_HOOK_ERROR_LUA).unwrap();
    let order: String = env
        .eval("return table.concat(FalseHookOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #FalseHookErrors").unwrap();
    let error: String = env.eval("return FalseHookErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "false hook error should report once");
    let logged = env.state().borrow().lua_errors.join("\n");
    assert_eq!(error, "UNKNOWN ERROR", "the handler gets no traceback");
    assert!(
        logged.starts_with("script error (boolean)\nstack traceback:"),
        "value lost: {logged}"
    );
    assert_hook_error_frames(&logged);
}

const HOOK_SCRIPT_ORIGINAL_ERROR_LUA: &str = r#"
HookScriptOriginalErrors = {}
seterrorhandler(function(msg) table.insert(HookScriptOriginalErrors, msg) end)
HookScriptOriginalOrder = {}
HookScriptOriginalFail = false
local frame = CreateFrame('Frame')
frame:Hide()
frame:SetScript('OnShow', function()
    table.insert(HookScriptOriginalOrder, 'original')
    if HookScriptOriginalFail then error('original boom') end
end)
frame:HookScript('OnShow', function() table.insert(HookScriptOriginalOrder, 'hook1') end)
frame:HookScript('OnShow', function() table.insert(HookScriptOriginalOrder, 'hook2') end)
local handler = frame:GetScript('OnShow')
handler(frame)
HookScriptOriginalSuccessOrder = table.concat(HookScriptOriginalOrder, ',')
HookScriptOriginalOrder = {}
HookScriptOriginalFail = true
frame:Show()
HookScriptOriginalShowOrder = table.concat(HookScriptOriginalOrder, ',')
HookScriptOriginalErrorsAfterShow = #HookScriptOriginalErrors
HookScriptOriginalOrder = {}
HookScriptOriginalOk, HookScriptOriginalErr = pcall(handler, frame)
"#;

const HOOK_SCRIPT_ORIGINAL_PROBE: &str = r#"
return HookScriptOriginalOk,
    tostring(HookScriptOriginalErr or ''),
    HookScriptOriginalSuccessOrder,
    HookScriptOriginalShowOrder,
    table.concat(HookScriptOriginalOrder, ','),
    #HookScriptOriginalErrors
"#;

#[test]
fn hook_script_original_error_stops_all_hooks_and_propagates() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_SCRIPT_ORIGINAL_ERROR_LUA).unwrap();
    let (ok, error, success, show, order, errors): (bool, String, String, String, String, i32) =
        env.eval(HOOK_SCRIPT_ORIGINAL_PROBE).unwrap();
    assert!(!ok, "original error must propagate");
    assert!(error.contains("original boom"), "error was: {error}");
    assert_eq!(success, "original,hook1,hook2");
    assert_eq!(show, "original");
    assert_eq!(order, "original");
    assert_eq!(errors, 1, "dispatch error should report once");
}

const HOOK_SCRIPT_TAINT_LUA: &str = r#"
HookScriptSeen = {}
local frame = CreateFrame('Frame')
frame:Hide()
frame:SetScript('OnShow', function()
    HookScriptSeen.original = { taint = debug.getstacktaint(), secure = issecure() }
end)
local function taggedHook()
    HookScriptSeen.tagged = { taint = debug.getstacktaint(), secure = issecure() }
    debug.setstacktaint('HookScriptLeakAddon')
end
debug.setobjecttaint(taggedHook, 'HookScriptOwnAddon')
frame:HookScript('OnShow', taggedHook)
frame:HookScript('OnShow', function()
    HookScriptSeen.untagged = { taint = debug.getstacktaint(), secure = issecure() }
end)
local function caller()
    frame:Show()
    HookScriptSeen.after = { taint = debug.getstacktaint(), secure = issecure() }
end
debug.setobjecttaint(caller, 'HookScriptCallerAddon')
caller()
"#;

const HOOK_SCRIPT_TAINT_PROBE: &str = r#"
local s = HookScriptSeen
return s.original.taint or '', s.original.secure,
    s.tagged.taint or '', s.tagged.secure,
    s.untagged.taint or '', s.untagged.secure,
    s.after.taint or '', s.after.secure
"#;

#[test]
fn hook_script_runs_under_entry_source_or_own_tag_and_restores_caller() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_SCRIPT_TAINT_LUA).unwrap();
    let seen: (String, bool, String, bool, String, bool, String, bool) =
        env.eval(HOOK_SCRIPT_TAINT_PROBE).unwrap();
    assert_hook_script_taint(seen);
}

fn assert_hook_script_taint(seen: (String, bool, String, bool, String, bool, String, bool)) {
    assert_eq!(
        (seen.0.as_str(), seen.1, seen.2.as_str(), seen.3),
        ("", true, "HookScriptOwnAddon", false),
        "secure code installed the original; the tagged hook keeps its own tag"
    );
    assert_eq!(
        (seen.4.as_str(), seen.5, seen.6.as_str(), seen.7),
        ("", true, "HookScriptCallerAddon", false),
        "untagged hook of secure code is secure; caller taint restored after hooks"
    );
}

const HOOK_SECURE_UNTAGGED_LUA: &str = r#"
HookSecureSeen = {}
function HookSecureTarget()
    HookSecureSeen.original = { taint = debug.getstacktaint(), secure = issecure() }
    return 9, nil, 7
end
hooksecurefunc('HookSecureTarget', function()
    HookSecureSeen.hook = { taint = debug.getstacktaint(), secure = issecure() }
end)
local first, gap, third = HookSecureTarget()
assert(first == 9 and gap == nil and third == 7)
assert(HookSecureSeen.original.secure and HookSecureSeen.hook.secure)
local function caller()
    HookSecureTarget()
    HookSecureSeen.after = { taint = debug.getstacktaint(), secure = issecure() }
end
debug.setobjecttaint(caller, 'HookSecureCallerAddon')
caller()
"#;

const HOOK_SECURE_UNTAGGED_PROBE: &str = r#"
local s = HookSecureSeen
return s.original.taint or '', s.original.secure,
    s.hook.taint or '', s.hook.secure,
    s.after.taint or '', s.after.secure
"#;

#[test]
fn hooksecurefunc_untagged_hook_inherits_caller_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_SECURE_UNTAGGED_LUA).unwrap();
    let seen: (String, bool, String, bool, String, bool) =
        env.eval(HOOK_SECURE_UNTAGGED_PROBE).unwrap();
    assert_untagged_hooksecure_taint(seen);
}

fn assert_untagged_hooksecure_taint(seen: (String, bool, String, bool, String, bool)) {
    assert_eq!(
        (seen.0.as_str(), seen.1, seen.2.as_str(), seen.3),
        (
            "HookSecureCallerAddon",
            false,
            "HookSecureCallerAddon",
            false
        )
    );
    assert_eq!(
        (seen.4.as_str(), seen.5),
        ("HookSecureCallerAddon", false),
        "caller taint restored"
    );
}

#[test]
fn hooksecurefunc_replacement_is_native_and_reports_the_error_of_the_hook() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local messages, calls = {}, {}
        seterrorhandler(function(message) messages[#messages + 1] = message end)
        local object = { Run = function(value) calls[#calls + 1] = 'original'; return value, nil end }
        hooksecurefunc(object, 'Run', function() error('first hook', 0) end)
        hooksecurefunc(object, 'Run', function(value) calls[#calls + 1] = 'second ' .. value end)
        assert(not pcall(coroutine.create, object.Run), 'a native function')
        assert(select('#', object.Run(5)) == 2 and object.Run(6) == 6)
        assert(table.concat(calls, ',') == 'original,second 5,original,second 6')
        assert(#messages == 2 and messages[1]:find('first hook', 1, true), tostring(messages[1]))
        "#,
    )
    .unwrap();
}

const HOOK_SECURE_TAGGED_LUA: &str = r#"
HookSecureTagSeen = {}
function HookSecureTaggedOriginal()
    HookSecureTagSeen.original = { taint = debug.getstacktaint(), secure = issecure() }
end
local function ownHook()
    HookSecureTagSeen.own = { taint = debug.getstacktaint(), secure = issecure() }
end
debug.setobjecttaint(ownHook, 'HookSecureOwnAddon')
hooksecurefunc('HookSecureTaggedOriginal', ownHook)
local function caller() HookSecureTaggedOriginal() end
debug.setobjecttaint(caller, 'HookSecureCallerAddon')
assert(securecall(pcall, caller))
function HookSecureTaggedOriginalTwo() end
debug.setobjecttaint(HookSecureTaggedOriginalTwo, 'HookSecureOriginalAddon')
hooksecurefunc('HookSecureTaggedOriginalTwo', function()
    HookSecureTagSeen.untaggedHook = { taint = debug.getstacktaint(), secure = issecure() }
end)
HookSecureTaggedOriginalTwo()
"#;

const HOOK_SECURE_TAGGED_PROBE: &str = r#"
local s = HookSecureTagSeen
return s.original.taint or '', s.original.secure,
    s.own.taint or '', s.own.secure,
    s.untaggedHook.taint or '', s.untaggedHook.secure
"#;

#[test]
fn hooksecurefunc_hook_uses_its_own_tag_or_the_source_that_the_original_left() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_SECURE_TAGGED_LUA).unwrap();
    let seen: (String, bool, String, bool, String, bool) =
        env.eval(HOOK_SECURE_TAGGED_PROBE).unwrap();
    assert_tagged_hooksecure_taint(seen);
}

fn assert_tagged_hooksecure_taint(seen: (String, bool, String, bool, String, bool)) {
    assert_eq!(
        (seen.0.as_str(), seen.1, seen.2.as_str(), seen.3),
        ("HookSecureCallerAddon", false, "HookSecureOwnAddon", false)
    );
    assert_eq!(
        (seen.4.as_str(), seen.5),
        ("HookSecureOriginalAddon", false),
        "a hook without a source runs under the source that the original left (answer 593)"
    );
}

const HOOK_XML_SETUP_LUA: &str = r#"
HookXmlLog = {}
HookXmlSeen = {}
HookXmlFail = nil
function HookXmlRecord(label)
    table.insert(HookXmlLog, label)
    HookXmlSeen[label] = { taint = debug.getstacktaint(), secure = issecure() }
    if HookXmlFail == label then error(label .. ' boom') end
end
"#;

const HOOK_XML_BASE_TEMPLATE: &str = r#"<Ui><Frame name="HookTaintXmlBaseTemplate" virtual="true">
    <Scripts><OnShow>HookXmlRecord('base')</OnShow></Scripts>
</Frame></Ui>"#;

const HOOK_XML_PREPEND_FRAME: &str = r#"<Ui><Frame name="HookTaintXmlPrependFrame" parent="UIParent" inherits="HookTaintXmlBaseTemplate">
    <Scripts><OnShow inherit="prepend">HookXmlRecord('new')</OnShow></Scripts>
</Frame></Ui>"#;

const HOOK_XML_APPEND_FRAME: &str = r#"<Ui><Frame name="HookTaintXmlAppendFrame" parent="UIParent" inherits="HookTaintXmlBaseTemplate">
    <Scripts><OnShow inherit="append">HookXmlRecord('new')</OnShow></Scripts>
</Frame></Ui>"#;

const HOOK_XML_ASSERT_LUA: &str = r#"
local prepend = HookTaintXmlPrependFrame:GetScript('OnShow')
local append = HookTaintXmlAppendFrame:GetScript('OnShow')
assert(type(prepend) == 'function' and type(append) == 'function')
local function caller()
    HookXmlLog = {}
    prepend(HookTaintXmlPrependFrame)
    assert(table.concat(HookXmlLog, ',') == 'base,new', table.concat(HookXmlLog, ','))
    assert(HookXmlSeen.base.taint == 'HookTaintXmlCaller' and not HookXmlSeen.base.secure)
    assert(HookXmlSeen.new.taint == 'HookTaintXmlCaller' and not HookXmlSeen.new.secure)
    HookXmlLog = {}
    append(HookTaintXmlAppendFrame)
    assert(table.concat(HookXmlLog, ',') == 'new,base', table.concat(HookXmlLog, ','))
end
debug.setobjecttaint(caller, 'HookTaintXmlCaller')
assert(securecall(pcall, caller))
assert(issecure(), 'caller taint restored after XML chain')
HookXmlLog = {}
HookXmlFail = 'base'
local ok, err = pcall(prepend, HookTaintXmlPrependFrame)
assert(not ok and tostring(err):find('base boom', 1, true))
assert(table.concat(HookXmlLog, ',') == 'base', table.concat(HookXmlLog, ','))
HookXmlLog = {}
HookXmlFail = 'new'
ok, err = pcall(append, HookTaintXmlAppendFrame)
assert(not ok and tostring(err):find('new boom', 1, true))
assert(table.concat(HookXmlLog, ',') == 'new', table.concat(HookXmlLog, ','))
"#;

fn create_hook_xml_chain_frames(env: &WowLuaEnv) {
    register_hook_xml_template(HOOK_XML_BASE_TEMPLATE, "HookTaintXmlBaseTemplate", "Frame");
    create_hook_xml_frame(env, HOOK_XML_PREPEND_FRAME, "Frame");
    create_hook_xml_frame(env, HOOK_XML_APPEND_FRAME, "Frame");
}

#[test]
fn xml_inherit_chain_stops_on_first_error_and_takes_a_direct_callers_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HOOK_XML_SETUP_LUA).unwrap();
    create_hook_xml_chain_frames(&env);
    env.exec(HOOK_XML_ASSERT_LUA).unwrap();
}

const SCOPED_CHAIN_ADDON_LUA: &str = r#"local _, addon = ...
addon.ScopedAddonValue = "scoped-addon"
"#;

const SCOPED_CHAIN_ADDON_XML: &str = r#"<Ui>
    <ScopedModifier scriptsUseGivenEnv="true">
        <Frame name="HookScopedBaseTemplate" virtual="true">
            <Scripts><OnShow>self.order = (self.order or "") .. "base,"; self.baseValue = ScopedAddonValue</OnShow></Scripts>
        </Frame>
        <Frame name="HookScopedPrependFrame" inherits="HookScopedBaseTemplate">
            <Scripts><OnShow inherit="prepend">self.order = (self.order or "") .. "new,"; self.newValue = ScopedAddonValue</OnShow></Scripts>
        </Frame>
        <Frame name="HookScopedAppendFrame" inherits="HookScopedBaseTemplate">
            <Scripts><OnShow inherit="append">self.order = (self.order or "") .. "new,"; self.newValue = ScopedAddonValue</OnShow></Scripts>
        </Frame>
    </ScopedModifier>
</Ui>"#;

fn load_addon_fixture(env: &WowLuaEnv, name: &str, lua: &str, xml: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.toc")), "Setup.lua\nFixture.xml\n").unwrap();
    std::fs::write(dir.join("Setup.lua"), lua).unwrap();
    std::fs::write(dir.join("Fixture.xml"), xml).unwrap();
    let toc = dir.join(format!("{name}.toc"));
    let _ = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    root
}

#[test]
fn xml_scoped_modifier_chain_preserves_addon_environment() {
    let env = WowLuaEnv::new().unwrap();
    let _root = load_addon_fixture(
        &env,
        "HookScopedChainAddon",
        SCOPED_CHAIN_ADDON_LUA,
        SCOPED_CHAIN_ADDON_XML,
    );
    let observed: (String, String) = env
        .eval(
            r#"
            local p, a = HookScopedPrependFrame, HookScopedAppendFrame
            assert(type(p:GetScript('OnShow')) == 'function')
            assert(type(a:GetScript('OnShow')) == 'function')
            p.order, p.baseValue, p.newValue = nil, nil, nil
            a.order, a.baseValue, a.newValue = nil, nil, nil
            p:GetScript('OnShow')(p)
            a:GetScript('OnShow')(a)
            return p.order .. '|' .. tostring(p.baseValue) .. '|' .. tostring(p.newValue),
                a.order .. '|' .. tostring(a.baseValue) .. '|' .. tostring(a.newValue)
        "#,
        )
        .unwrap();
    assert_eq!(observed.0, "base,new,|scoped-addon|scoped-addon");
    assert_eq!(observed.1, "new,base,|scoped-addon|scoped-addon");
    assert!(env.state().borrow().lua_errors.is_empty());
}

const HELPER_SLOT_TAINT_LUA: &str = r#"
HookSlotTaint = "unset"
local f = CreateFrame('Frame')
f:SetScript('OnShow', function() end)
f:HookScript('OnShow', function() HookSlotTaint = debug.getstacktaint() end)
local h = f:GetScript('OnShow')
local function mark() debug.traceback = debug.traceback end
debug.setobjecttaint(mark, 'Writer')
assert(securecall(pcall, mark))
h(f)
assert(f:GetScript('OnShow') == h)
"#;

#[test]
fn hook_script_ignores_tainted_helper_slot() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HELPER_SLOT_TAINT_LUA).unwrap();
    let taint: Option<String> = env.eval("return HookSlotTaint").unwrap();
    assert_eq!(taint, None, "hook saw helper slot taint: {taint:?}");
}

#[cfg(feature = "forbidden-aspects")]
const UNTRUSTED_XML_TEMPLATES: &str = r#"<Ui>
    <Frame name="HookTaintAddonBaseTemplate" virtual="true">
        <Scripts><OnShow>self.baseRan = true</OnShow></Scripts>
    </Frame>
    <Frame name="HookTaintAddonNewTemplate" virtual="true" inherits="HookTaintAddonBaseTemplate">
        <Scripts><OnShow inherit="prepend">self.newRan = true</OnShow></Scripts>
    </Frame>
</Ui>"#;

#[cfg(feature = "forbidden-aspects")]
const ADDON_XML_CHAIN_PROBE: &str = r#"
    HookTaintAddonCleanHookRan = false
    local frame = CreateFrame('Frame', 'HookTaintAddonInstance', UIParent, 'HookTaintAddonNewTemplate')
    frame:Hide()
    frame:HookScript('OnShow', function() HookTaintAddonCleanHookRan = true end)
    frame:Show()
    local baseRan, newRan = frame.baseRan == true, frame.newRan == true
    local hookBefore = HookTaintAddonCleanHookRan == true
    frame:Hide()
    frame.baseRan, frame.newRan, HookTaintAddonCleanHookRan = nil, nil, false
    frame:AddForbiddenAspects(Enum.ForbiddenAspect.UntrustedScriptExecution)
    frame:Show()
    return baseRan, newRan, hookBefore, frame.baseRan, frame.newRan, HookTaintAddonCleanHookRan == true
"#;

#[cfg(feature = "forbidden-aspects")]
fn assert_addon_xml_chain_probe(state: (bool, bool, bool, Option<bool>, Option<bool>, bool)) {
    let (base_before, new_before, hook_before, base, new, hook) = state;
    assert!(
        base_before,
        "addon base chain did not run before restriction"
    );
    assert!(new_before, "addon new chain did not run before restriction");
    assert!(hook_before, "clean hook did not run before restriction");
    assert!(
        !base.unwrap_or(false),
        "addon base chain ran after restriction"
    );
    assert!(
        !new.unwrap_or(false),
        "addon new chain ran after restriction"
    );
    assert!(hook, "clean hook must run");
}

#[cfg(feature = "forbidden-aspects")]
#[test]
fn addon_xml_chain_stays_addon_installed_under_untrusted_execution() {
    let env = WowLuaEnv::new().unwrap();
    let _root = load_addon_fixture(
        &env,
        "HookTaintAddonFilter",
        "-- fixture",
        UNTRUSTED_XML_TEMPLATES,
    );
    let result = env.eval(ADDON_XML_CHAIN_PROBE).unwrap();
    assert_addon_xml_chain_probe(result);
}
