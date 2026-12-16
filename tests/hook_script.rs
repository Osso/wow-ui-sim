//! Tests for HookScript return value and GetScript integration.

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
        addon()
        local first, gap, third = HookOriginFunction(7)
        assert(first == 7 and gap == nil and third == 3)
        assert(originalSecure == true and hookSecure == false)
        assert(not issecretvalue(HookOriginFunction))
        assert(issecurevariable('HookOriginFunction'))
        local function call_from_addon() HookOriginFunction(8) end
        debug.setobjecttaint(call_from_addon, 'HookCallerAddon')
        call_from_addon()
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
    assert!(
        err.contains("OnNotARealScript"),
        "Error message should name the invalid handler, got: {err}"
    );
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

#[test]
fn test_set_script_allows_ondoubleclick_on_plain_frame() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame("Frame")
        f:SetScript("OnDoubleClick", function() end)
    "#,
    )
    .unwrap();
    let has_script: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame")
        f:SetScript("OnDoubleClick", function() end)
        return f:HasScript("OnDoubleClick")
    "#,
        )
        .unwrap();
    assert!(has_script, "Plain Frame should accept OnDoubleClick");
}

#[test]
fn hook_script_hook_error_is_reported_and_outer_hooks_continue() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
        "#,
    )
    .unwrap();
    let order: String = env
        .eval("return table.concat(HookScriptOrder, ',')")
        .unwrap();
    let error_count: i32 = env.eval("return #HookScriptErrors").unwrap();
    let error: String = env.eval("return HookScriptErrors[1] or ''").unwrap();
    assert_eq!(order, "original,hook1,hook2");
    assert_eq!(error_count, 1, "hook error should report once");
    assert!(error.contains("hook1 boom"), "error was: {error}");
}

#[test]
fn hook_script_original_error_stops_all_hooks_and_propagates() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        HookScriptOriginalErrors = {}
        seterrorhandler(function(msg) table.insert(HookScriptOriginalErrors, msg) end)
        HookScriptOriginalOrder = {}
        local frame = CreateFrame('Frame')
        frame:Hide()
        frame:SetScript('OnShow', function()
            table.insert(HookScriptOriginalOrder, 'original')
            error('original boom')
        end)
        frame:HookScript('OnShow', function() table.insert(HookScriptOriginalOrder, 'hook1') end)
        frame:HookScript('OnShow', function() table.insert(HookScriptOriginalOrder, 'hook2') end)
        frame:Show()
        assert(table.concat(HookScriptOriginalOrder, ',') == 'original')
        assert(#HookScriptOriginalErrors == 1)
        local handler = frame:GetScript('OnShow')
        HookScriptOriginalOk, HookScriptOriginalErr = pcall(handler, frame)
        "#,
    )
    .unwrap();
    let (ok, error, order, errors): (bool, String, String, i32) = env
        .eval(
            r#"
            return HookScriptOriginalOk,
                tostring(HookScriptOriginalErr or ''),
                table.concat(HookScriptOriginalOrder, ','),
                #HookScriptOriginalErrors
        "#,
        )
        .unwrap();
    assert!(!ok, "original error must propagate");
    assert!(error.contains("original boom"), "error was: {error}");
    assert_eq!(order, "original,original");
    assert_eq!(errors, 1, "dispatch error should report once");
}

#[test]
fn hook_script_taint_uses_own_tag_or_caller_and_restores() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
        "#,
    )
    .unwrap();
    let seen: (String, bool, String, bool, String, bool, String, bool) = env
        .eval(
            r#"
            local s = HookScriptSeen
            return s.original.taint or '', s.original.secure,
                s.tagged.taint or '', s.tagged.secure,
                s.untagged.taint or '', s.untagged.secure,
                s.after.taint or '', s.after.secure
        "#,
        )
        .unwrap();
    assert_eq!(
        seen.0, "HookScriptCallerAddon",
        "untagged original inherits caller"
    );
    assert!(!seen.1);
    assert_eq!(
        seen.2, "HookScriptOwnAddon",
        "tagged hook runs under its own tag"
    );
    assert!(!seen.3);
    assert_eq!(
        seen.4, "HookScriptCallerAddon",
        "untagged hook inherits caller"
    );
    assert!(!seen.5);
    assert_eq!(
        seen.6, "HookScriptCallerAddon",
        "caller taint restored after hooks"
    );
    assert!(!seen.7);
}

#[test]
fn hooksecurefunc_untagged_hook_inherits_caller_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
        "#,
    )
    .unwrap();
    let seen: (String, bool, String, bool, String, bool) = env
        .eval(
            r#"
            local s = HookSecureSeen
            return s.original.taint or '', s.original.secure,
                s.hook.taint or '', s.hook.secure,
                s.after.taint or '', s.after.secure
        "#,
        )
        .unwrap();
    assert_eq!(
        seen.0, "HookSecureCallerAddon",
        "original inherits caller taint"
    );
    assert!(!seen.1);
    assert_eq!(
        seen.2, "HookSecureCallerAddon",
        "hook inherits caller taint"
    );
    assert!(!seen.3);
    assert_eq!(seen.4, "HookSecureCallerAddon", "caller taint restored");
    assert!(!seen.5);
}

#[test]
fn hooksecurefunc_tagged_hook_uses_own_tag_and_ignores_original_tag() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
        caller()
        function HookSecureTaggedOriginalTwo()
            HookSecureTagSeen.originalTwo = { taint = debug.getstacktaint(), secure = issecure() }
        end
        debug.setobjecttaint(HookSecureTaggedOriginalTwo, 'HookSecureOriginalAddon')
        hooksecurefunc('HookSecureTaggedOriginalTwo', function()
            HookSecureTagSeen.untaggedHook = { taint = debug.getstacktaint(), secure = issecure() }
        end)
        HookSecureTaggedOriginalTwo()
        "#,
    )
    .unwrap();
    let seen: (String, bool, String, bool, String, bool, String, bool) = env
        .eval(
            r#"
            local s = HookSecureTagSeen
            return s.original.taint or '', s.original.secure,
                s.own.taint or '', s.own.secure,
                s.originalTwo.taint or '', s.originalTwo.secure,
                s.untaggedHook.taint or '', s.untaggedHook.secure
        "#,
        )
        .unwrap();
    assert_eq!(seen.0, "HookSecureCallerAddon");
    assert!(!seen.1);
    assert_eq!(seen.2, "HookSecureOwnAddon", "tagged hook uses its own tag");
    assert!(!seen.3);
    assert_eq!(
        seen.4, "HookSecureOriginalAddon",
        "tagged original keeps its own tag"
    );
    assert!(!seen.5);
    assert_eq!(
        seen.6, "",
        "original tag must not transfer to untagged hook"
    );
    assert!(
        seen.7,
        "untagged hook runs under secure caller, not original tag"
    );
}

#[test]
fn xml_inherit_chain_stops_on_first_error_and_runs_under_dispatch_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        HookXmlLog = {}
        HookXmlSeen = {}
        HookXmlFail = nil
        function HookXmlRecord(label)
            table.insert(HookXmlLog, label)
            HookXmlSeen[label] = { taint = debug.getstacktaint(), secure = issecure() }
            if HookXmlFail == label then error(label .. ' boom') end
        end
        "#,
    )
    .unwrap();
    register_hook_xml_template(
        r#"<Ui><Frame name="HookTaintXmlBaseTemplate" virtual="true">
            <Scripts><OnShow>HookXmlRecord('base')</OnShow></Scripts>
        </Frame></Ui>"#,
        "HookTaintXmlBaseTemplate",
        "Frame",
    );
    create_hook_xml_frame(
        &env,
        r#"<Ui><Frame name="HookTaintXmlPrependFrame" parent="UIParent" inherits="HookTaintXmlBaseTemplate">
            <Scripts><OnShow inherit="prepend">HookXmlRecord('new')</OnShow></Scripts>
        </Frame></Ui>"#,
        "Frame",
    );
    create_hook_xml_frame(
        &env,
        r#"<Ui><Frame name="HookTaintXmlAppendFrame" parent="UIParent" inherits="HookTaintXmlBaseTemplate">
            <Scripts><OnShow inherit="append">HookXmlRecord('new')</OnShow></Scripts>
        </Frame></Ui>"#,
        "Frame",
    );
    env.exec(
        r#"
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
        caller()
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
        "#,
    )
    .unwrap();
}
