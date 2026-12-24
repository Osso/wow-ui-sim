//! Tests for security API functions (security_api.rs) and Elune taint tracking.

use crate::common::restricted_addon_env;
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::state::PowerRegen;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(feature = "client-retail")]
fn load_secure_types_source(env: &WowLuaEnv) {
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .expect("Retail Blizzard UI cache must be available")
        .join("Blizzard_SharedXMLBase/SecureTypes.lua");
    let source = std::fs::read_to_string(path).expect("Retail SecureTypes.lua must be readable");
    env.exec(&source).expect("Retail SecureTypes.lua must load");
}

// ============================================================================
// SecureCmdOptionParse
// ============================================================================

#[test]
fn test_securecmdoptionparse_uses_fallback_when_condition_is_false() {
    let env = env();
    let result: String = env
        .eval("return SecureCmdOptionParse('[mod:shift] action1; action2')")
        .unwrap();
    assert_eq!(result, "action2");
}

#[test]
fn test_securecmdoptionparse_matches_modifier_and_comma_conditions() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetShiftKeyDown(true)
        A_Admin.SetTarget("Friendly", 70, 2, false)
    "#,
    )
    .unwrap();
    let result: String = env
        .eval("return SecureCmdOptionParse('[mod:shift,noharm] Flash Heal; [combat] Crusader Strike; fallback')")
        .unwrap();
    assert_eq!(result, "Flash Heal");
}

#[test]
fn test_securecmdoptionparse_uses_first_matching_combat_clause() {
    let env = env();
    env.exec("A_Admin.SetInCombat(true)").unwrap();
    let result: String = env
        .eval("return SecureCmdOptionParse('[mod:shift] shifted; [combat] combat_spell; fallback')")
        .unwrap();
    assert_eq!(result, "combat_spell");
}

#[test]
fn test_securecmdoptionparse_selects_first_matching_adjacent_group() {
    env()
        .exec(
            r#"
        local function check(text, expectedAction, expectedUnit)
            local action, unit = SecureCmdOptionParse(text)
            assert(action == expectedAction, text .. ": action " .. tostring(action))
            assert(unit == expectedUnit, text .. ": unit " .. tostring(unit))
        end

        A_Admin.SetInCombat(false)
        A_Admin.ClearFocus()
        check('[@focus,exists][@player,exists] action; fallback', 'action', 'player')
        check('[combat][@focus,exists] skip; plain', 'plain', nil)
        A_Admin.SetFocus("Enemy", 70, 1, true)
        check('[@focus,exists][@player,exists] first; [@player] later', 'first', 'focus')
        check('[@focus,exists,combat][nocombat] action', 'action', nil)
        check('[@focus,exists,combat] [@player,exists] action', 'action', 'player')
        "#,
        )
        .unwrap();
}

#[test]
fn test_securecmdoptionparse_ellesmere_party_visibility_distinguishes_group_modes() {
    env()
        .exec(
            r#"
        local visibility = "[@raid1,exists] hide; [@party1,exists][group] show; hide"
        local groupMode = "[group:raid] raid; [group:party] party; solo"
        local function check(size, mode, action, selectedUnit)
            A_Admin.SetPartySize(size)
            assert(IsInGroup() == (mode ~= "solo"), mode .. ": IsInGroup")
            assert(IsInRaid() == (mode == "raid"), mode .. ": IsInRaid")
            assert(UnitExists("raid1") == (mode == "raid"), mode .. ": UnitExists")
            assert(SecureCmdOptionParse(groupMode) == mode, mode .. ": macro group mode")
            local value, unit = SecureCmdOptionParse(visibility)
            assert(value == action, mode .. ": visibility " .. tostring(value))
            assert(unit == selectedUnit, mode .. ": visibility unit " .. tostring(unit))
        end

        check(0, "solo", "hide", nil)
        check(1, "party", "show", "party1")
        check(6, "raid", "hide", "raid1")
        check(1, "party", "show", "party1")
        "#,
        )
        .unwrap();
}

#[test]
fn test_securecmdoptionparse_supports_harm_and_unit_override() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetTarget("Friendly", 70, 2, false)
        A_Admin.SetFocus("Enemy", 70, 1, true)
    "#,
    )
    .unwrap();
    let result: String = env
        .eval("return SecureCmdOptionParse('[@target,harm] target_harm; [@focus,harm] focus_harm; fallback')")
        .unwrap();
    assert_eq!(result, "focus_harm");
}

#[test]
fn test_securecmdoptionparse_returns_nil_when_no_clause_matches() {
    let env = env();
    let is_nil: bool = env
        .eval("return SecureCmdOptionParse('[combat] combat_only; [mod:alt] alt_only') == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_securecmdoptionparse_single_option() {
    let env = env();
    let result: String = env
        .eval("return SecureCmdOptionParse('just_this')")
        .unwrap();
    assert_eq!(result, "just_this");
}

#[test]
fn secure_cmd_option_empty_input_returns_two_values() {
    let env = env();
    env.exec(
        r#"
        local function check(...)
            assert(select('#', ...) == 2)
            local value, unit = ...
            assert(value == '' and unit == nil)
        end
        check(SecureCmdOptionParse(''))
        check(SecureCmdOptionParse(' '))
    "#,
    )
    .unwrap();
}

// ============================================================================
// hooksecurefunc
// ============================================================================

#[test]
fn test_hooksecurefunc_global() {
    let env = env();
    let (orig_ran, hook_ran): (bool, bool) = env
        .eval(
            r#"
            HOOK_TEST_ORIG = false
            HOOK_TEST_HOOK = false
            function MyTestFunc() HOOK_TEST_ORIG = true end
            hooksecurefunc("MyTestFunc", function() HOOK_TEST_HOOK = true end)
            MyTestFunc()
            return HOOK_TEST_ORIG, HOOK_TEST_HOOK
            "#,
        )
        .unwrap();
    assert!(orig_ran);
    assert!(hook_ran);
}

#[test]
fn test_hooksecurefunc_table() {
    let env = env();
    let (orig_ran, hook_ran): (bool, bool) = env
        .eval(
            r#"
            local t = {}
            HOOK_TABLE_ORIG = false
            HOOK_TABLE_HOOK = false
            function t.Foo() HOOK_TABLE_ORIG = true end
            hooksecurefunc(t, "Foo", function() HOOK_TABLE_HOOK = true end)
            t.Foo()
            return HOOK_TABLE_ORIG, HOOK_TABLE_HOOK
            "#,
        )
        .unwrap();
    assert!(orig_ran);
    assert!(hook_ran);
}

// ============================================================================
// securecall / securecallfunction
// ============================================================================

#[test]
fn test_securecall() {
    let env = env();
    let result: i32 = env
        .eval("return securecall(function(a) return a * 2 end, 5)")
        .unwrap();
    assert_eq!(result, 10);
}

#[test]
fn test_securecall_accepts_global_function_name() {
    let env = env();
    let (named_result, numeric_result): (i32, i32) = env
        .eval(
            r#"
            function SecureCallNameProbe(a, b)
                return a + b
            end
            function SecureCallNumericNameProbe(a, b)
                return a * b
            end
            _G["12345"] = SecureCallNumericNameProbe
            return securecall("SecureCallNameProbe", 3, 4), securecall(12345, 3, 4)
        "#,
        )
        .unwrap();
    assert_eq!(named_result, 7);
    assert_eq!(numeric_result, 12);
}

#[test]
fn test_securecall_missing_global_reports_function_expected() {
    let env = env();
    let message: String = env
        .eval(
            r#"
            local previous = geterrorhandler()
            local message
            seterrorhandler(function(error) message = tostring(error) end)
            securecall("SecureCallMissingGlobalProbe")
            securecall(987654321)
            seterrorhandler(previous)
            return message
            "#,
        )
        .unwrap();
    assert!(message.contains("securecall: function expected"));
}

#[test]
fn test_securecallfunction() {
    let env = env();
    let result: i32 = env
        .eval("return securecallfunction(function(a, b) return a + b end, 3, 4)")
        .unwrap();
    assert_eq!(result, 7);
}

#[test]
fn test_securecallfunction_passes_table_self_to_unbound_method() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local mixin = {}
            function mixin:GetName()
                return self.name
            end
            local object = { name = "category" }
            return securecallfunction(mixin.GetName, object)
            "#,
        )
        .unwrap();
    assert_eq!(result, "category");
}

// ============================================================================
// secureexecuterange
// ============================================================================

#[test]
fn test_secureexecuterange() {
    let env = env();
    let total: i32 = env
        .eval(
            r#"
            SECURE_TOTAL = 0
            local t = {10, 20, 30}
            secureexecuterange(t, function(key, value) SECURE_TOTAL = SECURE_TOTAL + value end)
            return SECURE_TOTAL
            "#,
        )
        .unwrap();
    assert_eq!(total, 60);
}

#[test]
fn secureexecuterange_raises_callback_errors_as_warnings() {
    let env = env();
    env.exec(
        r#"
        WARNINGS, HANDLED = {}, 0
        local visited = 0
        seterrorhandler(function() HANDLED = HANDLED + 1 end)
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("LUA_WARNING")
        listener:SetScript("OnEvent", function(_, _, text) WARNINGS[#WARNINGS + 1] = text end)
        secureexecuterange({ 1, 2, 3 }, function(key)
            visited = visited + 1
            if key == 1 then error("first entry failed", 0) end
            if key == 2 then local missing; missing() end
        end)
        assert(visited == 3, visited)
        assert(#WARNINGS == 0, "queued, not synchronous")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec(
        r#"
        assert(HANDLED == 0, HANDLED)
        assert(#WARNINGS == 2, #WARNINGS)
        assert(WARNINGS[1]:find("first entry failed\n|cffffd200Stack:|r\n", 1, true) == 1, WARNINGS[1])
        assert(WARNINGS[2]:find("attempt to call"), WARNINGS[2])
        "#,
    )
    .unwrap();

    let state = env.state().borrow();
    assert_eq!(state.lua_warnings[0], ("first entry failed".to_string(), 1));
    assert_eq!(state.lua_warnings.len(), 2);
    assert!(state.lua_error_records.is_empty());
}

// ============================================================================
// issecure / issecurevariable
// ============================================================================

#[test]
fn test_issecure_returns_true() {
    let env = env();
    let val: bool = env.eval("return issecure()").unwrap();
    assert!(val);
}

#[test]
fn test_issecurevariable_returns_true() {
    let env = env();
    // Elune's issecurevariable takes ("variable") or (table, "variable"), not nil
    let val: bool = env
        .eval("local s, t = issecurevariable('print'); return s")
        .unwrap();
    assert!(val);
}

#[test]
fn addon_tainted_global_helper_taints_blizzard_call_path() {
    let env = env();
    let (
        slot_secure,
        slot_owner,
        before_call_secure,
        callee_secure,
        callee_taint,
        after_call_secure,
    ): (bool, String, bool, bool, String, bool) = env
        .eval(
            r#"
            local function addonWriteGlobalHelper()
                debug.setstacktaint("TaintProbeAddon")
                CooldownFrame_Set = function()
                    return issecure(), debug.getstacktaint()
                end
                local secure, owner = issecurevariable(_G, "CooldownFrame_Set")
                debug.setstacktaint(nil)
                return secure, owner
            end

            local slotSecure, slotOwner = addonWriteGlobalHelper()
            local beforeCallSecure = issecure()
            local calleeSecure, calleeTaint = CooldownFrame_Set()
            local afterCallSecure = issecure()

            return slotSecure, slotOwner, beforeCallSecure, calleeSecure, calleeTaint or "", afterCallSecure
            "#,
        )
        .unwrap();

    assert!(
        !slot_secure,
        "addon writes to _G must taint the global slot"
    );
    assert_eq!(slot_owner, "TaintProbeAddon");
    assert!(
        before_call_secure,
        "Blizzard-style caller starts from a secure stack"
    );
    assert!(
        !callee_secure,
        "calling through the tainted global helper must run insecure"
    );
    assert_eq!(callee_taint, "TaintProbeAddon");
    assert!(
        !after_call_secure,
        "reading/calling a tainted global must taint the caller's execution path"
    );
}

// ============================================================================
// SecureHandler functions (vendor SecureHandlers.lua)
// ============================================================================

#[test]
fn test_secure_handler_functions_exist() {
    let env = restricted_addon_env();
    for func in &[
        "SecureHandlerSetFrameRef",
        "SecureHandlerExecute",
        "SecureHandlerWrapScript",
        "SecureHandlerUnwrapScript",
    ] {
        let is_func: bool = env
            .eval(&format!("return type({}) == 'function'", func))
            .unwrap();
        assert!(is_func, "{} should be a function", func);
    }
}

#[test]
fn test_secure_handlers_store_frame_refs_and_execute_snippets() {
    let env = restricted_addon_env();
    let (ran_original, updated_attribute, stored_ref): (bool, bool, bool) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, nil, "SecureHandlerBaseTemplate")
            local ref = CreateFrame("Frame", "SecurityFrameRefTarget")
            local originalRan = false

            frame:SetAttribute("testAttr", "before")
            frame:SetScript("OnShow", function() originalRan = true end)
            frame:Hide()

            SecureHandlerSetFrameRef(frame, "target", ref)
            SecureHandlerExecute(frame, "self:SetAttribute('testAttr', 'after')")
            SecureHandlerWrapScript(frame, "OnShow", frame, "self:SetAttribute('wrapped', true)")

            frame:Show()

            SecureHandlerExecute(frame,
                "self:SetAttribute('refName', self:GetFrameRef('target'):GetName())")
            return originalRan,
                frame:GetAttribute("testAttr") == "after",
                frame:GetAttribute("refName") == "SecurityFrameRefTarget"
            "#,
        )
        .unwrap();
    assert!(ran_original, "original script should still run");
    assert!(
        updated_attribute,
        "SecureHandlerExecute should run the snippet against the frame"
    );
    assert!(
        stored_ref,
        "SecureHandlerSetFrameRef should make the ref retrievable"
    );
}

#[test]
fn test_secure_handler_unwrap_script_restores_original_handler() {
    let env = restricted_addon_env();
    let order: String = env
        .eval(
            r#"
            local frame = CreateFrame("Button", "SecurityUnwrapScriptButton", UIParent)
            local header = CreateFrame(
                "Frame", "SecurityUnwrapScriptHeader", UIParent, "SecureHandlerBaseTemplate")
            local log = {}

            frame:SetScript("OnClick", function()
                log[#log + 1] = "original"
            end)

            SecureHandlerWrapScript(frame, "OnClick", header,
                "log[#log + 1] = 'pre'",
                "log[#log + 1] = 'post'"
            )

            SecureHandlerUnwrapScript(frame, "OnClick")
            frame:GetScript("OnClick")(frame, "LeftButton", false)

            return table.concat(log, "|")
            "#,
        )
        .unwrap();
    assert_eq!(order, "original");
}

#[test]
fn test_protect_methods_are_not_public_addon_surface() {
    let env = env();
    let (protect_type, set_protected_type, protect_errors, set_protected_errors): (
        String,
        String,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "ProtectMethodFrame", UIParent)
            local protectOk = pcall(function()
                frame:Protect()
            end)
            local setProtectedOk = pcall(function()
                frame:SetProtected(true)
            end)
            return type(frame.Protect), type(frame.SetProtected), not protectOk, not setProtectedOk
            "#,
        )
        .unwrap();
    assert_eq!(protect_type, "nil");
    assert_eq!(set_protected_type, "nil");
    assert!(protect_errors);
    assert!(set_protected_errors);
}

#[test]
fn test_admin_can_mark_frame_protected_for_internal_setup() {
    let env = env();
    let secure_protected: bool = env
        .eval(
            r#"
            ProtectMethodFrame = CreateFrame("Frame", "ProtectMethodFrame", UIParent)
            A_Admin.SetFrameProtected("ProtectMethodFrame", true)
            return ProtectMethodFrame:IsProtected()
            "#,
        )
        .unwrap();
    assert!(secure_protected);
}

#[test]
fn test_frame_identity_slots_dispatch_surrogate_methods() {
    let env = env();
    let (has_identity, zero_name, zero_protected, legacy_success): (bool, String, bool, bool) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "IdentitySlotFrame", UIParent)
            A_Admin.SetFrameProtected("IdentitySlotFrame", true)

            local zeroSlotSurrogate = { [0] = frame[0] }
            setmetatable(zeroSlotSurrogate, getmetatable(frame))

            local oneSlotSurrogate = { [1] = frame }
            setmetatable(oneSlotSurrogate, getmetatable(frame))
            local legacySuccess = pcall(function()
                return oneSlotSurrogate:GetName()
            end)

            return frame[0] ~= nil,
                zeroSlotSurrogate:GetName(),
                zeroSlotSurrogate:IsProtected(),
                legacySuccess
            "#,
        )
        .unwrap();

    assert!(
        has_identity,
        "frame[0] should expose a dispatch identity token"
    );
    assert_eq!(zero_name, "IdentitySlotFrame");
    assert!(zero_protected);
    assert!(!legacy_success, "[1]-only surrogates should not dispatch");
}

#[test]
fn test_frame_identity_slot_can_redirect_method_receiver() {
    let env = env();
    let (a_before, b_protected, redirected): (bool, bool, bool) = env
        .eval(
            r#"
            local a = CreateFrame("Frame", "IdentityRedirectA", UIParent)
            local b = CreateFrame("Frame", "IdentityRedirectB", UIParent)
            A_Admin.SetFrameProtected("IdentityRedirectB", true)
            local aBefore = a:IsProtected()
            local bProtected = b:IsProtected()

            a[0] = b[0]

            return aBefore, bProtected, a:IsProtected()
            "#,
        )
        .unwrap();

    assert!(!a_before);
    assert!(b_protected);
    assert!(
        redirected,
        "methods should dispatch through the frame[0] token"
    );
}

#[test]
fn test_execute_attribute_calls_function_attribute_and_returns_success_tuple() {
    let env = env();
    let (success, first, second, called): (bool, String, i64, bool) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            local seen = false
            frame:SetAttribute("menu-function", function(selfArg, unit, button, isKeyPress)
                seen = selfArg == frame and unit == "player" and button == "LeftButton" and isKeyPress == true
                return "ok", 42
            end)

            local success, first, second = frame:ExecuteAttribute("menu-function", frame, "player", "LeftButton", true)
            return success, first, second, seen
            "#,
        )
        .unwrap();

    assert!(success);
    assert_eq!(first, "ok");
    assert_eq!(second, 42);
    assert!(called);
}

#[test]
fn test_execute_attribute_runs_protected_string_body_with_frame_refs() {
    let env = env();
    env.exec(
        r#"
        local header = CreateFrame("Frame", "ExecuteAttributeProtectedHeader", UIParent)
        local target = CreateFrame("Frame", "ExecuteAttributeProtectedTarget", UIParent)
        header:SetFrameRef("target", target)
        header:SetAttribute("snippet", [[
            local ref = self:GetFrameRef("target")
            ref:SetAttribute("fromSnippet", ...)
            return "snippet-ok"
        ]])
        "#,
    )
    .unwrap();

    let header_id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("ExecuteAttributeProtectedHeader")
        .unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.widgets.get_mut(header_id).unwrap().is_protected = true;
    }

    let (success, returned, target_value): (bool, String, String) = env
        .eval(
            r#"
            local header = ExecuteAttributeProtectedHeader
            local target = ExecuteAttributeProtectedTarget
            local success, returned = header:ExecuteAttribute("snippet", "payload")
            return success, returned, target:GetAttribute("fromSnippet")
            "#,
        )
        .unwrap();

    assert!(success);
    assert_eq!(returned, "snippet-ok");
    assert_eq!(target_value, "payload");
}

#[test]
fn test_execute_attribute_rejects_unprotected_string_body() {
    let env = env();
    let (success, reason): (bool, String) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            frame:SetAttribute("snippet", "return 'nope'")
            local success, reason = frame:ExecuteAttribute("snippet")
            return success, reason
            "#,
        )
        .unwrap();

    assert!(!success);
    assert_eq!(reason, "unsupported-unprotected-snippet");
}

#[test]
fn test_can_change_protected_state_matches_lockdown_rules() {
    let env = env();
    let (plain, protected, parent, anchored): (bool, bool, bool, bool) = env
        .eval(
            r#"
            local parent = CreateFrame("Frame", "CanChangeParent", UIParent)
            local protected = CreateFrame("Frame", "CanChangeProtected", parent)
            local anchored = CreateFrame("Frame", "CanChangeAnchored", UIParent)
            local plain = CreateFrame("Frame", "CanChangePlain", UIParent)

            anchored:SetPoint("TOPLEFT", protected, "BOTTOMLEFT", 0, -4)

            A_Admin.SetFrameProtected("CanChangeProtected", true)
            A_Admin.SetInCombat(true)
            forceinsecure()

            return plain:CanChangeProtectedState(),
                   protected:CanChangeProtectedState(),
                   parent:CanChangeProtectedState(),
                   anchored:CanChangeProtectedState()
            "#,
        )
        .unwrap();

    assert!(plain, "plain frames should stay mutable");
    assert!(!protected, "protected frame should be blocked");
    assert!(!parent, "ancestor of protected frame should be blocked");
    assert!(
        anchored,
        "a frame anchored TO a protected frame is not protected"
    );
}

#[test]
fn test_can_change_protected_state_reports_lockdown_to_secure_callers() {
    let env = env();
    let (secure_in_combat, plain_in_combat, insecure_out_of_combat): (bool, bool, bool) = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "CanChangeSecureProtected", UIParent)
            local plain = CreateFrame("Frame", "CanChangeSecurePlain", UIParent)
            A_Admin.SetFrameProtected("CanChangeSecureProtected", true)

            A_Admin.SetInCombat(true)
            local secureInCombat = frame:CanChangeProtectedState()
            local plainInCombat = plain:CanChangeProtectedState()
            frame:SetSize(40, 20)
            assert(frame:GetWidth() == 40, "secure callers still change the frame")

            A_Admin.SetInCombat(false)
            forceinsecure()
            local insecureOutOfCombat = frame:CanChangeProtectedState()

            return secureInCombat, plainInCombat, insecureOutOfCombat
            "#,
        )
        .unwrap();

    assert!(!secure_in_combat, "lockdown covers secure callers too");
    assert!(plain_in_combat, "plain frames stay changeable");
    assert!(
        insecure_out_of_combat,
        "insecure callers should be allowed outside combat"
    );
}

#[test]
fn test_can_change_attribute_matches_set_attribute() {
    let env = env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "AttributeParent", UIParent)
        CreateFrame("Frame", "AttributeProtected", parent)
        CreateFrame("Frame", "AttributePlain", UIParent)
        A_Admin.SetFrameProtected("AttributeProtected", true)

        function AttributeAnswers(value)
            local answers = {}
            for _, frame in ipairs({ AttributePlain, AttributeProtected, AttributeParent }) do
                local answer = frame:CanChangeAttribute()
                frame:SetAttribute("probe", value)
                frame:SetAttributeNoHandler("quiet", value)
                assert((frame:GetAttribute("probe") == value) == answer)
                assert((frame:GetAttribute("quiet") == value) == answer)
                answers[#answers + 1] = tostring(answer)
            end
            return table.concat(answers, ",")
        end
        "#,
    )
    .unwrap();
    let answers = |code: &str| -> String { env.eval(code).unwrap() };

    let secure_in_combat = answers("A_Admin.SetInCombat(true); return AttributeAnswers(1)");
    let tainted_in_combat = answers("forceinsecure(); return AttributeAnswers(2)");
    let tainted_after_combat =
        answers("A_Admin.SetInCombat(false); forceinsecure(); return AttributeAnswers(3)");

    assert_eq!(secure_in_combat, "true,true,true");
    assert_eq!(tainted_in_combat, "true,false,false");
    assert_eq!(tainted_after_combat, "true,true,true");
}

// ============================================================================
// forceinsecure + taint tracking
// ============================================================================

#[test]
fn test_forceinsecure() {
    let env = env();
    let secure_after: bool = env.eval("forceinsecure(); return issecure()").unwrap();
    assert!(!secure_after, "forceinsecure() should taint execution");
}

#[test]
fn test_securecall_restores_taint() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            local function inner()
                forceinsecure()
            end
            securecall(inner)
            return issecure()
            "#,
        )
        .unwrap();
    assert!(result, "securecall should restore taint state after call");
}

#[test]
fn test_securecall_clears_taint_for_nested_closures() {
    let env = env();
    let (secure_inside, nested_secret): (bool, bool) = env
        .eval(
            r#"
            local secureInside
            local nestedSecret
            local function trustedTarget()
                secureInside = issecure()
                nestedSecret = issecretvalue(function() end)
            end
            debug.setstacktaint("TestAddon")
            securecall(trustedTarget)
            debug.setstacktaint(nil)
            return secureInside, nestedSecret
            "#,
        )
        .unwrap();

    assert!(
        secure_inside,
        "securecall should execute the target with a secure stack even when the caller is tainted"
    );
    assert!(
        !nested_secret,
        "closures created inside securecall should not inherit caller taint"
    );
}

#[test]
fn test_loadstring_taints() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            forceinsecure()
            local f = loadstring("return issecure()")
            return f()
            "#,
        )
        .unwrap();
    assert!(!result, "code from loadstring should be tainted");
}

#[test]
fn insecure_loadstring_uses_a_replacement_environment_and_keeps_taint() {
    let env = env();
    env.exec(
        r#"
        local function compile()
            forceinsecure()
            local fn = assert(loadstring('return value + 1, issecure()'))
            setfenv(fn, {value = 8, issecure = issecure})
            return fn
        end
        local fn = compile()
        local value, secure = fn()
        assert(value == 9 and secure == false)
    "#,
    )
    .unwrap();
}

#[test]
fn test_issecurevariable_detects_taint() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            forceinsecure()
            loadstring("_G.TAINTED_VAR = 1")()
            local secure = issecurevariable("TAINTED_VAR")
            return secure
            "#,
        )
        .unwrap();
    assert!(!result, "variable set by tainted code should be insecure");
}

#[cfg(feature = "client-retail")]
#[test]
fn addon_tainted_table_slot_does_not_make_table_secret() {
    let env = env();
    load_secure_types_source(&env);
    env.exec(
        r#"
        local existing = {}
        local function taintedTables()
            debug.setstacktaint("TaintProbeAddon")
            existing.field = "public"
            return { field = "created during taint" }
        end
        local created = taintedTables()
        assert(not issecretvalue(existing), "tainted field did not make table secret")
        assert(not issecretvalue(created), "tainted table constructor was secret")
        local map = SecureTypes.CreateSecureMap()
        map:SetValue(existing, "existing")
        map:SetValue(created, "created")
        assert(map:GetValue(existing) == "existing")
        assert(map:GetValue(created) == "created")
        assert(map:GetValue({}) == nil)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
const SECURE_MAP_SECURITY_PROBE: &str = r#"
    local map = SecureTypes.CreateSecureMap()
    local secretKeyOne, secretValueOne = GetPowerRegenForPowerType(0)
    local secretKeyTwo, secretValueTwo = GetPowerRegenForPowerType(3)
    assert(issecretvalue(secretKeyOne) and issecretvalue(secretKeyTwo))
    assert(issecretvalue(secretValueOne) and issecretvalue(secretValueTwo))
    forceinsecure()
    local keyReason = "attempted to store a secret key in a SecureMap"
    local valueReason = "attempted to store a secret value in a SecureMap"
    for _, key in ipairs({secretKeyOne, secretKeyTwo}) do
        local ok, reason = pcall(map.SetValue, map, key, "public")
        assert(not ok and reason:find(keyReason, 1, true), "shipped Lua key check")
    end
    for _, value in ipairs({secretValueOne, secretValueTwo}) do
        local ok, reason = pcall(map.SetValue, map, "public", value)
        assert(not ok and reason:find(valueReason, 1, true), "shipped Lua value check")
    end
    local bothOK, bothReason = pcall(map.SetValue, map, secretKeyOne, secretValueOne)
    assert(not bothOK and bothReason:find(keyReason, 1, true))
    assert(not bothReason:find(valueReason, 1, true), "shipped Lua checks key first")
    local loaded = loadstring("return 1")
    assert(type(loaded) == "function" and not issecretvalue(loaded))
    map:SetValue(loaded, "loadstring key")
    map:SetValue("loadstring value", loaded)
    assert(map:GetValue(loaded) == "loadstring key")
    assert(map:GetValue("loadstring value") == loaded)
    assert(map:GetValue("absent") == nil)
"#;

#[cfg(feature = "client-retail")]
fn secure_map_secret_input_env() -> WowLuaEnv {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.unit_stats_restricted = true;
        sim.player.power_regen.insert(
            0,
            PowerRegen {
                base: 11.0,
                casting: 7.0,
            },
        );
        sim.player.power_regen.insert(
            3,
            PowerRegen {
                base: 19.0,
                casting: 13.0,
            },
        );
    }
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn test_secure_map_rejects_secret_keys_and_values() {
    let env = secure_map_secret_input_env();
    load_secure_types_source(&env);
    // Error text and check order come from this cached Lua consumer, not native code.
    env.exec(SECURE_MAP_SECURITY_PROBE).unwrap();
}

// R88ae.3 verifies that Retail loadstring functions are not secret.
fn tainted_loadstring_is_secret() -> bool {
    let profile = wow_ui_sim::client_profile::ACTIVE;
    profile.uses_secret_values()
        && profile != wow_ui_sim::client_profile::ClientProfile::Retail
        && profile != wow_ui_sim::client_profile::ClientProfile::WowForever
}

// ============================================================================
// issecretvalue / canaccessvalue / canaccessallvalues / canaccesstable
// ============================================================================

#[test]
fn test_issecretvalue_untainted() {
    let env = env();
    let result: bool = env.eval("return issecretvalue(print)").unwrap();
    assert!(!result, "engine function should not be secret");
}

#[test]
fn test_issecretvalue_tainted() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            forceinsecure()
            local f = loadstring("return 1")
            return issecretvalue(f)
            "#,
        )
        .unwrap();
    assert_eq!(
        result,
        tainted_loadstring_is_secret(),
        "profile-specific loadstring secrecy"
    );
}

#[test]
fn test_canaccessvalue_untainted() {
    let env = env();
    let result: bool = env.eval("return canaccessvalue(print)").unwrap();
    assert!(result, "engine function should be accessible");
}

#[test]
fn test_canaccessvalue_tainted() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            forceinsecure()
            local f = loadstring("return 1")
            return canaccessvalue(f)
            "#,
        )
        .unwrap();
    assert_eq!(
        result,
        !tainted_loadstring_is_secret(),
        "WM91: a nonsecret loadstring closure remains accessible"
    );
}

#[test]
fn test_canaccessallvalues_all_clean() {
    let env = env();
    let result: bool = env
        .eval("return canaccessallvalues(print, type, tostring)")
        .unwrap();
    assert!(result, "all engine values should be accessible");
}

#[test]
fn test_canaccessallvalues_one_tainted() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            forceinsecure()
            local f = loadstring("return 1")
            return canaccessallvalues(print, f, type)
            "#,
        )
        .unwrap();
    assert_eq!(
        result,
        !tainted_loadstring_is_secret(),
        "WM91: nonsecret loadstring closures do not deny bulk access"
    );
}

#[test]
fn test_canaccesstable_clean() {
    let env = env();
    let result: bool = env.eval("return canaccesstable({1, 2, 3})").unwrap();
    assert!(result, "engine-created table should be accessible");
}

fn create_explicit_secret_party_env() -> WowLuaEnv {
    let env = env();
    env.exec("A_Admin.SetPartySize(1)").unwrap();
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    {
        let guid: String = env.eval("return UnitGUID('party1')").unwrap();
        env.state().borrow_mut().identity_secret_guids.insert(guid);
    }
    env
}

// WM91 §1: ordinary Forever group tokens bypass explicit identity secrecy.
// Retail fixtures above explicitly supply restricted identity GUIDs.
fn party_fixture_is_secret() -> bool {
    let profile = wow_ui_sim::client_profile::ACTIVE;
    profile.uses_secret_values() && profile != wow_ui_sim::client_profile::ClientProfile::WowForever
}

// UNKNOWN (pre-12.0.5 Retail): party identity secrecy unverified; pending decomp R88bi
fn party_identity_secrecy_is_verified() -> bool {
    !cfg!(all(
        feature = "profile-retail",
        not(feature = "retail-12-0-5")
    ))
}

#[test]
fn test_party_roster_name_is_secret_value() {
    let env = create_explicit_secret_party_env();
    let (secret, accessible): (bool, bool) = env
        .eval("local name = UnitName('party1'); return issecretvalue(name), canaccessvalue(name)")
        .unwrap();
    if !party_identity_secrecy_is_verified() {
        return;
    }
    let expected_secret = party_fixture_is_secret();
    assert_eq!(secret, expected_secret, "party roster identity secrecy");
    assert_eq!(accessible, !expected_secret, "party roster identity access");
}

#[test]
fn test_party_full_name_marks_name_and_realm_secret() {
    let env = create_explicit_secret_party_env();
    let (name_secret, realm_secret, all_accessible): (bool, bool, bool) = env
        .eval(
            r#"
            local name, realm = UnitFullName('party1')
            return issecretvalue(name), issecretvalue(realm), canaccessallvalues(name, realm)
            "#,
        )
        .unwrap();
    if !party_identity_secrecy_is_verified() {
        return;
    }
    let expected_secret = party_fixture_is_secret();
    assert_eq!(name_secret, expected_secret, "party full-name secrecy");
    // WM91: the same-realm Forever payload is UNKNOWN; do not choose nil or text here.
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::WowForever {
        assert_eq!(realm_secret, expected_secret, "party realm secrecy");
    }
    assert_eq!(all_accessible, !expected_secret, "party bulk access");
}

#[test]
fn test_table_containing_party_identity_is_not_accessible() {
    let env = create_explicit_secret_party_env();
    let accessible: bool = env
        .eval("local t = { name = UnitName('party1') }; return canaccesstable(t)")
        .unwrap();
    if !party_identity_secrecy_is_verified() {
        return;
    }
    assert_eq!(
        accessible,
        !party_fixture_is_secret(),
        "WM91: ordinary Forever party identity remains accessible in tables"
    );
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn native_secret_contents_remain_inaccessible_in_public_table() {
    let env = env();
    let (shallow_secret, shallow_access, deep_access, wrapper_secret, wrapper_access): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local wrapped = secretwrap("private")
            local publicTable = { nested = { value = wrapped } }
            return issecretvalue(publicTable), canaccessvalue(publicTable),
                canaccesstable(publicTable), issecretvalue(wrapped), canaccessvalue(wrapped)
            "#,
        )
        .unwrap();
    assert!(!shallow_secret);
    assert!(shallow_access);
    assert!(!deep_access);
    assert!(wrapper_secret);
    assert!(!wrapper_access);
}

classic_secret_values_fixture! {
#[test]
fn test_scrub_replaces_secret_and_non_scalar_values_with_nil() {
    let env = env();
    let rows: String = env
        .eval(
            r##"
            local t, f, secret = { marker = true }, print, secretwrap("private")
            local function describe(n, ...)
                local out = {}
                for i = 1, n do out[i] = tostring((select(i, ...))) end
                return table.concat(out, ",")
            end
            return describe(7, scrub(7, t, "ok", f, true, secret, nil))
                .. "|" .. describe(7, scrubsecretvalues(7, t, "ok", f, true, secret, nil))
                .. "|" .. select("#", scrub(1, nil, nil))
            "##,
        )
        .unwrap();
    let mut parts = rows.split('|');
    assert_eq!(parts.next(), Some("7,nil,ok,nil,true,nil,nil"), "scrub");
    let secret_scrub = parts.next().unwrap();
    assert!(
        secret_scrub.starts_with("7,table: ") && secret_scrub.contains(",ok,function: "),
        "scrubsecretvalues keeps non-secret values: {secret_scrub}"
    );
    assert!(
        secret_scrub.ends_with(",true,nil,nil"),
        "scrubsecretvalues drops the secret value: {secret_scrub}"
    );
    assert_eq!(parts.next(), Some("3"), "scrub keeps the argument count");
}
}

classic_secret_values_fixture! {
#[test]
fn test_issecretvalue_without_argument_ignores_stale_stack_slots() {
    let env = env();
    let (is_secret, accessible): (bool, bool) = env
        .eval(
            r#"
            local function leave_secret_in_slot() return issecretvalue(secretwrap("private")) end
            assert(leave_secret_in_slot())
            return issecretvalue(), canaccessvalue()
            "#,
        )
        .unwrap();
    assert!(!is_secret, "issecretvalue() with no argument returns false");
    assert!(accessible, "canaccessvalue() with no argument returns true");
}
}

#[cfg(feature = "client-wowforever")]
const PARTY_NAME_CONSUMER_ASSERTIONS: &str = r#"
    A_Admin.SetPartySize(4)
    local holder = CreateFrame('Frame')
    local text = holder:CreateFontString(nil, 'OVERLAY')
    local frame = {
        name = text, optionTable = {},
        ShouldShowName = function() return true end,
    }
    local previous
    for _, combat in ipairs({false, true}) do
        A_Admin.SetInCombat(combat)
        for _, token in ipairs({'party1', 'party2', 'party4'}) do
            frame.unit = token
            frame.displayedUnit = token
            CompactUnitFrame_UpdateName(frame)
            local name = UnitName(token)
            local fullName = UnitFullName(token)
            assert(type(name) == 'string' and name ~= 'Unknown')
            assert(name ~= previous, 'distinct party fixtures')
            previous = name
            assert(text:GetText() == name and text:IsShown(), 'rendered party name')
            assert(fullName == name, 'full-name first result')
            assert(not issecretvalue(name) and canaccessvalue(name), 'public party name')
            assert(not issecretvalue(fullName) and canaccessvalue(fullName), 'public full name')
            assert(canaccesstable({name = name}), 'nested public identity')
        end
    end
"#;

// WM91: exercise the unchanged, TOC-selected Shared name consumer. Distinct
// party fixtures reject constant/no-op identity producers; taint is not secrecy.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_party_name_consumer_keeps_public_identity_accessible() {
    let env = env();
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join("Blizzard_UnitFrame/Shared/CompactUnitFrame.lua");
    let source = std::fs::read_to_string(path).unwrap();
    for declaration in [
        "function CompactUnitFrame_IsTapDenied(frame)",
        "function CompactUnitFrame_UpdateName(frame)",
    ] {
        let tail = &source[source.find(declaration).unwrap()..];
        let end = tail.find("\nend").unwrap() + "\nend".len();
        env.exec(&tail[..end]).unwrap();
    }
    env.exec(PARTY_NAME_CONSUMER_ASSERTIONS).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_loadstring_literals_are_public_but_secret_results_stay_secret() {
    let env = env();
    env.exec(
        r#"
        local wrapped = secretwrap('private')
        forceinsecure()
        local f = loadstring("return 17, 'public', issecure()")
        local number, text, secure = f()
        assert(not secure and not issecure(), 'preserve execution taint')
        assert(number == 17 and text == 'public')
        assert(not issecretvalue(f) and canaccessvalue(f), 'public compiled closure')
        assert(not issecretvalue(number) and not issecretvalue(text), 'public literals')
        assert(canaccessallvalues(f, number, text), 'public values remain accessible')
        assert(canaccesstable({callback = f, value = text}), 'deep check ignores ordinary taint')
        local returned = loadstring('return ...')(wrapped)
        assert(issecretvalue(returned), 'loadstring does not declassify secret results')
        assert(not canaccessvalue(returned) and not canaccessallvalues(text, returned))
        assert(not canaccesstable({nested = {returned}}), 'nested secret remains inaccessible')
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_secure_map_rejects_vm_secret_keys_and_values() {
    let env = env();
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join("Blizzard_SharedXMLBase/SecureTypes.lua");
    env.exec(&std::fs::read_to_string(path).unwrap()).unwrap();
    env.exec(
        r#"
        local map = SecureTypes.CreateSecureMap()
        local secret = secretwrap('private')
        local ok, reason = pcall(function() map:SetValue(secret, 'public') end)
        assert(not ok and reason:find('attempted to store a secret key in a SecureMap', 1, true))
        ok, reason = pcall(function() map:SetValue('public', secret) end)
        assert(not ok and reason:find('attempted to store a secret value in a SecureMap', 1, true))
        map:SetValue('public', 19)
        assert(map:GetValue('public') == 19)
    "#,
    )
    .unwrap();
}

// R88ae.4: execution taint is not the value-slot secret marker.
#[cfg(feature = "profile-retail")]
#[test]
fn retail_tainted_callmethod_keeps_plain_strings_public() {
    let env = env();
    env.exec(
        r#"
        local owner = CreateFrame("Frame")
        function owner:Echo(value)
            assert(not issecretvalue(value), "plain argument became secret")
            return value, "plain-method-result", nil
        end
        local payload = "plain-method-argument"
        debug.settaintmode("rw")
        debug.setstacktaint("lt-3b33-addon")
        local echoed, result, trailing = owner:CallMethod("Echo", payload)
        debug.setstacktaint(nil)
        assert(echoed == payload and result == "plain-method-result" and trailing == nil)
        assert(not issecretvalue(payload), "argument identity was poisoned")
        assert(not issecretvalue(echoed), "echoed argument became secret")
        assert(not issecretvalue(result), "plain result became secret")
    "#,
    )
    .unwrap();
}
