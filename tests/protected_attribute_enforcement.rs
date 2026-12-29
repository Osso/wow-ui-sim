//! Protected-frame attribute write enforcement.
//!
//! Real WoW rejects `SetAttribute` / `SetAttributeNoHandler` on protected
//! frames when the caller is tainted (insecure). Secure callers can write
//! freely; an insecure write is dropped and reported with `ADDON_ACTION_BLOCKED`.
//!
//! These tests simulate insecure context by stamping the running chunk with
//! an addon taint via `debug.setstacktaint`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn mark_frame_protected(env: &WowLuaEnv, frame_global: &str) {
    let name = frame_global.to_string();
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name(&name)
        .unwrap_or_else(|| panic!("frame {name} should exist"));
    drop(state);
    let mut state = env.state().borrow_mut();
    state
        .widgets
        .get_mut(id)
        .expect("widget exists")
        .is_protected = true;
}

#[test]
fn get_attribute_wildcard_lookup_preserves_explicit_false() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Button', 'AttributeWildcardFalseProbe', UIParent)
            frame:SetAttribute('harmtype1', false)
            frame:SetAttribute('*type1', false)
            frame:SetAttribute('helptype1', true)
            frame:SetAttribute('*type2', 'spell')

            assert(frame:GetAttribute('harmtype1') == false, 'direct false')
            assert(frame:GetAttribute('harm', 'type', '1') == false, 'explicit false wins')
            assert(frame:GetAttribute(nil, 'type', '1') == false, 'wildcard false')
            assert(frame:GetAttribute('helptype1') == true, 'direct true')
            assert(frame:GetAttribute('help', 'type', '1') == true, 'explicit true wins')
            assert(frame:GetAttribute('help', 'type', '2') == 'spell', 'wildcard string')
            "#,
        )
        .unwrap();
}

#[test]
fn get_attribute_uses_prefixed_lookup_only_with_exactly_three_arguments() {
    // clean-room 2026-12-20 item 21 follow-up
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('help', 'direct')
            frame:SetAttribute('helptype', 'prefixed')
            frame:SetAttribute('32', 'numeric')
            assert(frame:GetAttribute('help', 'type') == 'direct', 'ignore the second argument')
            assert(frame:GetAttribute(32, {}) == 'numeric', 'ignore a non-string second argument')
            assert(frame:GetAttribute(string.char(255), {}) == nil, 'unmatched byte string is still a name')
            assert(frame:GetAttribute('help', 'type', nil) == 'prefixed', 'explicit nil third argument')
            assert(frame:GetAttribute('help', 'type', nil, {}) == 'direct', 'four arguments use direct lookup')
            assert(frame:GetAttribute(32, false, 1, 2, 3) == 'numeric', 'five arguments use numeric lookup')
            "#,
        )
        .unwrap();
}

/// Clean-room 426: numbers join as text; nil, booleans and tables count as an empty prefix or suffix.
#[test]
fn get_attribute_joins_numbers_and_ignores_other_prefix_and_suffix_types() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('1type2', 'numbers')
            frame:SetAttribute('a7b', 'number name')
            frame:SetAttribute('plain', 'plain')
            assert(frame:GetAttribute(1, 'type', 2) == 'numbers')
            assert(frame:GetAttribute('a', 7, 'b') == 'number name')
            for _, affix in ipairs({ true, false, {}, print }) do
                assert(frame:GetAttribute(affix, 'plain', affix) == 'plain', type(affix))
                assert(frame:GetAttribute(affix, 'plain', nil) == 'plain', type(affix))
                assert(frame:GetAttribute(nil, 'plain', affix) == 'plain', type(affix))
            end
            "#,
        )
        .unwrap();
}

/// Clean-room 426: without a string or number as the name, the first argument is the name.
#[test]
fn get_attribute_without_a_middle_name_reads_the_first_argument() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('a', 'one name')
            frame:SetAttribute('ab', 'joined')
            frame:SetAttribute('5', 'number')
            for _, name in ipairs({ true, false, {} }) do
                assert(frame:GetAttribute('a', name, 'b') == 'one name', type(name))
                assert(frame:GetAttribute(5, name, 'b') == 'number', type(name))
            end
            assert(frame:GetAttribute('a', nil, 'b') == 'one name')
            assert(frame:GetAttribute('a', nil, nil) == 'one name')
            for _, first in ipairs({ true, false, {} }) do
                local ok, err = pcall(frame.GetAttribute, frame, first, nil, 'b')
                assert(not ok and err == 'Arguments: ("name")\nNo Lua Taint', tostring(err))
            end
            debug.setstacktaint('AttributeFormProbe')
            local ok, err = pcall(frame.GetAttribute, frame, nil, nil, nil)
            debug.setstacktaint(nil)
            assert(not ok and err == 'Arguments: ("name")\nLua Taint: AttributeFormProbe', tostring(err))
            "#,
        )
        .unwrap();
}

/// Clean-room 426: the ASCII case of a name does not matter.
#[test]
fn attribute_names_ignore_ascii_case() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('helpType1', 'spell')
            assert(frame:GetAttribute('HELPTYPE1') == 'spell', 'one name')
            assert(frame:GetAttribute('Help', 'type', 1) == 'spell', 'three arguments')
            frame:SetAttribute('HelpType1', 'item')
            assert(frame:GetAttribute('helpType1') == 'item', 'one attribute, not two')

            local first, second = {}, function() end
            frame:SetAttribute('Reference', first)
            assert(frame:GetAttribute('reference') == first, 'table')
            frame:SetAttribute('reference', second)
            assert(frame:GetAttribute('Reference') == second, 'function')
            frame:SetAttribute('REFERENCE', nil)
            assert(frame:GetAttribute('Reference') == nil, 'nil removes it')

            frame:SetAttribute('\195\132', 'capital')
            assert(frame:GetAttribute('\195\164') == nil, 'only ASCII letters are equal')
            "#,
        )
        .unwrap();
}

#[test]
fn get_attribute_missing_name_and_ignored_arguments_report_stack_taint() {
    // clean-room 2026-12-20 item 21 follow-up
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            local prefix = 'Arguments: ("name")\n'
            local function expect_error(taint, ...)
                local ok, err = pcall(frame.GetAttribute, frame, ...)
                assert(not ok and err == prefix .. taint, tostring(err))
            end
            expect_error('No Lua Taint')
            expect_error('No Lua Taint', nil, 'type')
            debug.setstacktaint('AttributeArityProbeA')
            expect_error('Lua Taint: AttributeArityProbeA')
            debug.setstacktaint('AttributeArityProbeB')
            expect_error('Lua Taint: AttributeArityProbeB', false, 'a', 'b', 'c')
            debug.setstacktaint(nil)
            "#,
        )
        .unwrap();
}

#[test]
fn get_attribute_bad_name_reports_stack_taint() {
    // clean-room 2026-12-20 item 21
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            local untaintedOk, untaintedErr = pcall(frame.GetAttribute, frame, false)
            debug.setstacktaint('AttributeProbeA')
            local taintedOk, taintedErr = pcall(frame.GetAttribute, frame, {})
            debug.setstacktaint('AttributeProbeB')
            local secondOk, secondErr = pcall(frame.GetAttribute, frame, nil)
            debug.setstacktaint(nil)
            local prefix = 'Arguments: ("name")\n'
            assert(not untaintedOk and untaintedErr == prefix .. 'No Lua Taint', tostring(untaintedErr))
            assert(not taintedOk and taintedErr == prefix .. 'Lua Taint: AttributeProbeA', tostring(taintedErr))
            assert(not secondOk and secondErr == prefix .. 'Lua Taint: AttributeProbeB', tostring(secondErr))
            "#,
        )
        .unwrap();
}

#[test]
fn get_attribute_reads_numeric_names() {
    // clean-room 2026-12-20 item 21
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('348', 'first')
            frame:SetAttribute('3.25', 'second')
            assert(frame:GetAttribute(348) == 'first', 'integer name')
            assert(frame:GetAttribute(3.25) == 'second', 'fractional name')
            "#,
        )
        .unwrap();
}

#[test]
fn secure_caller_can_set_attribute_on_protected_frame() {
    let env = env();
    env.exec(
        r#"
        Protected = CreateFrame("Frame", "ProtectedSecureWrite", UIParent)
    "#,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedSecureWrite");

    env.exec(
        r#"
        Protected:SetAttribute("foo", "bar")
    "#,
    )
    .unwrap();

    let got: String = env
        .eval(r#"return tostring(Protected:GetAttribute("foo"))"#)
        .unwrap();
    assert_eq!(
        got, "bar",
        "secure caller's write must land on the protected frame"
    );
}

#[test]
fn insecure_caller_cannot_set_attribute_on_protected_frame() {
    let env = env();
    env.exec(
        r#"
        Protected = CreateFrame("Frame", "ProtectedInsecureWrite", UIParent)
        A_Admin.SetInCombat(true)
    "#,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedInsecureWrite");

    env.exec(
        r#"
        debug.setstacktaint("evil-addon")
        Protected:SetAttribute("foo", "attempted")
        debug.setstacktaint(nil)
        A_Admin.SetInCombat(false)
    "#,
    )
    .unwrap();

    let got: String = env
        .eval(r#"return tostring(Protected:GetAttribute("foo"))"#)
        .unwrap();
    assert_eq!(
        got, "nil",
        "insecure write on a protected frame must be dropped silently"
    );
}

#[test]
fn insecure_caller_can_set_attribute_on_protected_frame_out_of_combat() {
    let env = env();
    env.exec(
        r#"
        Protected = CreateFrame("Frame", "ProtectedOutOfCombatWrite", UIParent)
        A_Admin.SetInCombat(false)
    "#,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedOutOfCombatWrite");

    env.exec(
        r#"
        debug.setstacktaint("evil-addon")
        Protected:SetAttribute("foo", "allowed")
        debug.setstacktaint(nil)
    "#,
    )
    .unwrap();

    let got: String = env
        .eval(r#"return tostring(Protected:GetAttribute("foo"))"#)
        .unwrap();
    assert_eq!(
        got, "allowed",
        "insecure write on a protected frame should be allowed out of combat"
    );
}

#[test]
fn insecure_caller_can_set_attribute_on_unprotected_frame() {
    let env = env();
    env.exec(
        r#"
        Unprotected = CreateFrame("Frame", "UnprotectedInsecureWrite", UIParent)
        debug.setstacktaint("evil-addon")
        Unprotected:SetAttribute("foo", "allowed")
        debug.setstacktaint(nil)
    "#,
    )
    .unwrap();

    let got: String = env
        .eval(r#"return tostring(Unprotected:GetAttribute("foo"))"#)
        .unwrap();
    assert_eq!(
        got, "allowed",
        "insecure write on an unprotected frame must succeed"
    );
}

#[test]
fn insecure_caller_cannot_set_attribute_no_handler_on_protected_frame() {
    let env = env();
    env.exec(
        r#"
        Protected = CreateFrame("Frame", "ProtectedNoHandlerBlock", UIParent)
        A_Admin.SetInCombat(true)
    "#,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedNoHandlerBlock");

    env.exec(
        r#"
        debug.setstacktaint("evil-addon")
        Protected:SetAttributeNoHandler("foo", "attempted")
        debug.setstacktaint(nil)
        A_Admin.SetInCombat(false)
    "#,
    )
    .unwrap();

    let got: String = env
        .eval(r#"return tostring(Protected:GetAttribute("foo"))"#)
        .unwrap();
    assert_eq!(
        got, "nil",
        "insecure SetAttributeNoHandler on a protected frame must be dropped silently"
    );
}

/// Clean-room 430.
#[test]
fn the_attribute_handler_gets_the_name_of_the_call_in_lower_case() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            local seen = {}
            frame:SetScript('OnAttributeChanged', function(_, name, value)
                assert(type(name) == 'string')
                seen[#seen + 1] = name .. '=' .. tostring(value)
            end)
            frame:SetAttribute('Foo', 1)
            frame:SetAttribute('FOO', 1)
            frame:SetAttribute(5, 2)
            frame:SetAttribute(0.1, 3)
            frame:SetAttribute('Foo', nil)
            frame:SetAttributeNoHandler('Foo', 4)
            frame:SetAttribute('Foo')
            assert(frame:GetAttribute('foo') == nil, 'an absent value is nil')
            frame:SetAttributeNoHandler('Foo', 4)
            frame:SetAttributeNoHandler('Foo')
            assert(frame:GetAttribute('foo') == nil, 'an absent value is nil without the handler')
            frame:SetAttributeNoHandler(6, 5)
            frame:ClearAttribute('FOO')
            frame:ClearAttributes()
            local names = table.concat(seen, ',')
            assert(names == 'foo=1,foo=1,5=2,0.1=3,foo=nil,foo=nil', names)

            frame:SetAttribute(5, 'number')
            assert(frame:GetAttribute('5') == 'number')
            frame:SetAttributeNoHandler('5', 'text')
            assert(frame:GetAttribute(5) == 'text')
            assert(frame:ClearAttribute(5) == true)
            assert(frame:GetAttribute('5') == nil)
            frame:SetAttribute('5', function(value) return value end)
            local ok, result = frame:ExecuteAttribute(5, 'run')
            assert(ok and result == 'run', tostring(result))
            "#,
        )
        .unwrap();
}

/// Clean-room 430.
#[test]
fn a_write_with_a_bad_attribute_name_is_an_error() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            local calls = 0
            frame:SetScript('OnAttributeChanged', function() calls = calls + 1 end)
            local function check(taint)
                for _, method in ipairs({ 'SetAttribute', 'SetAttributeNoHandler' }) do
                    for index = 1, 3 do
                        local name = ({ false, {} })[index]
                        local ok, message = pcall(frame[method], frame, name, 1)
                        assert(not ok and message == 'Arguments: ("name", value)\n' .. taint,
                            method .. ': ' .. tostring(message))
                    end
                end
            end
            check('No Lua Taint')
            debug.setstacktaint('AttributeWriteProbe')
            check('Lua Taint: AttributeWriteProbe')
            debug.setstacktaint(nil)
            assert(calls == 0)
            "#,
        )
        .unwrap();
}

/// Clean-room 431.
#[test]
fn clear_and_execute_refuse_a_bad_attribute_name() {
    env()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            local usage = 'Usage: local cleared = self:ClearAttribute(attributeName)'
            local ok, message = pcall(function() frame:ClearAttribute(nil) end)
            local expected = "bad argument #1 to 'ClearAttribute' (" .. usage .. ')'
            assert(not ok and message:find(expected, 1, true), tostring(message))
            for _, name in ipairs({ true, false, {} }) do
                ok, message = pcall(function() frame:ClearAttribute(name) end)
                assert(not ok and message:find(expected, 1, true), tostring(message))
            end

            local prefix = 'Arguments: ("name" [, ...])\n'
            local function check(taint)
                for index = 1, 3 do
                    ok, message = pcall(frame.ExecuteAttribute, frame, ({ false, {} })[index])
                    assert(not ok and message == prefix .. taint, tostring(message))
                end
            end
            check('No Lua Taint')
            debug.setstacktaint('AttributeExecuteProbe')
            check('Lua Taint: AttributeExecuteProbe')
            debug.setstacktaint(nil)
            "#,
        )
        .unwrap();
}

/// Clean-room 432: a refused write reports the addon and the call, and returns no values.
#[test]
fn a_refused_attribute_change_sends_the_blocked_event() {
    let env = env();
    env.exec(
        r##"
        Named = CreateFrame("Frame", "BlockedAttributeFrame", UIParent)
        Unnamed = CreateFrame("Button", nil, UIParent)
        CreateFrame("Frame", "BlockedAttributeChild", Unnamed)
        Named:SetAttribute("kept", "old")
        Unnamed:SetAttribute("kept", "old")
        Reports = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("ADDON_ACTION_BLOCKED")
        listener:SetScript("OnEvent", function(_, _, ...)
            Reports[#Reports + 1] = select("#", ...) .. "|" .. strjoin("|", ...)
        end)
    "##,
    )
    .unwrap();
    mark_frame_protected(&env, "BlockedAttributeFrame");
    // The child protects its parent, which has no name.
    mark_frame_protected(&env, "BlockedAttributeChild");
    env.exec(
        r##"
        local function count(...) return select("#", ...) end
        A_Admin.SetInCombat(true)
        Named:SetAttribute("secure", 1)
        debug.setstacktaint("evil-addon")
        local returned = count(Named:SetAttribute("kept", "new"))
            + count(Named:SetAttributeNoHandler("kept", "new"))
            + count(Named:ClearAttribute("kept"))
            + count(Named:ClearAttributes())
            + count(Unnamed:SetAttribute("kept", "new"))
        debug.setstacktaint(nil)
        A_Admin.SetInCombat(false)
        assert(returned == 0, returned)
        assert(Named:GetAttribute("kept") == "old" and Unnamed:GetAttribute("kept") == "old")
        assert(Named:GetAttribute("secure") == 1)
        local reports = table.concat(Reports, "\n")
        assert(reports == table.concat({
            "2|evil-addon|BlockedAttributeFrame:SetAttribute()",
            "2|evil-addon|BlockedAttributeFrame:SetAttributeNoHandler()",
            "2|evil-addon|BlockedAttributeFrame:ClearAttribute()",
            "2|evil-addon|BlockedAttributeFrame:ClearAttributes()",
            "2|evil-addon|Button:SetAttribute()",
        }, "\n"), reports)
    "##,
    )
    .unwrap();
}

/// Clean-room 432: `ExecuteAttribute` itself has no permission test.
#[test]
fn execute_attribute_runs_for_a_tainted_caller_in_lockdown() {
    let env = env();
    env.exec(
        r##"
        Protected = CreateFrame("Frame", "ProtectedExecuteAttribute", UIParent)
        Protected:SetAttribute("run", function(...) return select("#", ...), ... end)
        Blocked = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("ADDON_ACTION_BLOCKED")
        listener:SetScript("OnEvent", function() Blocked = Blocked + 1 end)
        A_Admin.SetInCombat(true)
    "##,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedExecuteAttribute");
    env.exec(
        r##"
        debug.setstacktaint("evil-addon")
        local ok, count, first, second = Protected:ExecuteAttribute("run", "a", nil)
        debug.setstacktaint(nil)
        A_Admin.SetInCombat(false)
        assert(ok == true and count == 2 and first == "a" and second == nil)
        assert(Blocked == 0)
    "##,
    )
    .unwrap();
}

/// Clean-room 431: the client tests the permission before the arguments.
#[test]
fn a_refused_attribute_write_has_no_argument_error() {
    let env = env();
    env.exec(
        r#"
        Protected = CreateFrame("Frame", "ProtectedBadNameWrite", UIParent)
        AttributeCalls = 0
        Protected:SetScript("OnAttributeChanged", function() AttributeCalls = AttributeCalls + 1 end)
        A_Admin.SetInCombat(true)
    "#,
    )
    .unwrap();
    mark_frame_protected(&env, "ProtectedBadNameWrite");
    env.exec(
        r#"
        debug.setstacktaint("evil-addon")
        local first, firstError = pcall(Protected.SetAttribute, Protected, nil, 1)
        local second, secondError = pcall(Protected.SetAttributeNoHandler, Protected, {}, 1)
        Protected:SetAttribute("foo", 1)
        debug.setstacktaint(nil)
        A_Admin.SetInCombat(false)
        assert(first, tostring(firstError))
        assert(second, tostring(secondError))
        assert(AttributeCalls == 0 and Protected:GetAttribute("foo") == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn unchanged_scalar_attribute_refires_on_attribute_changed() {
    let env = env();
    let (scalar_count, false_count, false_values, false_visible_during_handler, stored_false):
        (i32, i32, bool, bool, bool) = env.eval(r#"
            local frame = CreateFrame("Frame", "UnchangedAttributeRefire", UIParent)
            local scalarCount, falseCount = 0, 0
            local falseValues, falseVisibleDuringHandler = true, true
            frame:SetScript("OnAttributeChanged", function(self, name, value)
                if name == "showgrid" then scalarCount = scalarCount + 1 end
                if name == "flag" then
                    falseCount = falseCount + 1
                    falseValues = falseValues and value == false
                    falseVisibleDuringHandler = falseVisibleDuringHandler and self:GetAttribute("flag") == false
                end
            end)
            frame:SetAttribute("showgrid", 1)
            frame:SetAttribute("showgrid", 1)
            frame:SetAttribute("flag", false)
            frame:SetAttribute("flag", false)
            return scalarCount, falseCount, falseValues, falseVisibleDuringHandler, frame:GetAttribute("flag") == false
        "#).unwrap();
    assert_eq!(scalar_count, 2);
    assert_eq!(false_count, 2);
    assert!(false_values);
    assert!(false_visible_during_handler);
    assert!(stored_false);
}

fn assert_attribute_handler_error_preserves_runtime(install_handler: &str) {
    let env = env();
    let source = r#"
        local frame = CreateFrame("Frame")
        local other = CreateFrame("Frame")
        local handled, subsequent = 0, 0
        local function onAttributeChanged(self, name, value)
            if value == "boom" then error("nested attribute failure") end
            handled = handled + 1
        end
        INSTALL_HANDLER
        other:SetScript("OnAttributeChanged", function()
            subsequent = subsequent + 1
        end)

        local step = 0
        local function nextStep()
            step = step + 1
            return step
        end
        local function caller()
            local marker = "caller intact"
            local retained = { label = "upvalue intact", nextStep = nextStep }
            frame:SetAttribute("first", "boom")
            local firstStep = retained.nextStep()
            local match = string.match("ok:37", "ok:(%d+)")
            local allocated = { marker, match, retained.nextStep() }
            frame:SetAttribute("second", "ok")
            other:SetAttribute("later", true)
            return allocated[1], retained.label, firstStep, allocated[2], allocated[3]
        end
        local marker, label, firstStep, match, secondStep = caller()
        return marker, label, firstStep, match, secondStep, handled, subsequent
    "#
    .replace("INSTALL_HANDLER", install_handler);
    let actual: (String, String, i32, String, i32, i32, i32) = env
        .eval(&source)
        .expect("a failed attribute callback must not corrupt the active Lua caller");
    assert_eq!(
        actual,
        (
            "caller intact".into(),
            "upvalue intact".into(),
            1,
            "37".into(),
            2,
            1,
            1,
        )
    );
    let errors = env.state().borrow().lua_errors.clone();
    assert_eq!(
        errors.len(),
        1,
        "the failed callback should be recorded once"
    );
    assert!(
        errors[0].contains("nested attribute failure"),
        "the recorded error should identify the failed callback: {errors:?}"
    );
}

#[test]
fn attribute_handler_error_preserves_caller_and_subsequent_handlers() {
    assert_attribute_handler_error_preserves_runtime(
        "frame:SetScript('OnAttributeChanged', onAttributeChanged)",
    );
}

#[test]
fn attribute_handler_error_preserves_caller_and_subsequent_handlers_direct_method() {
    assert_attribute_handler_error_preserves_runtime(
        "frame.OnAttributeChanged = onAttributeChanged",
    );
}

#[test]
fn set_attribute_dispatches_direct_on_attribute_changed_method() {
    let env = env();
    let got: String = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "DirectAttributeChangedMethod", UIParent)

            function frame:OnAttributeChanged(name, value)
                self.result = name .. "=" .. tostring(value)
            end

            frame:SetAttribute("open-to-category", 7)

            return frame.result or "missing"
        "#,
        )
        .unwrap();

    assert_eq!(
        got, "open-to-category=7",
        "SetAttribute should dispatch direct OnAttributeChanged methods"
    );
}
