//! Tests for EditBox, CheckButton, SimpleHTML, and frame property methods.
//! Widget misc tests are in `widget_misc_methods.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

// ============================================================================
// EditBox: SetFocus / ClearFocus / HasFocus
// ============================================================================

#[test]
fn test_editbox_focus() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local eb = CreateFrame("EditBox", "TestEB", UIParent)"#)
        .unwrap();

    let has_focus: bool = env.eval("return TestEB:HasFocus()").unwrap();
    assert!(!has_focus, "EditBox should not have focus initially");

    env.exec("TestEB:SetFocus()").unwrap();
    let has_focus: bool = env.eval("return TestEB:HasFocus()").unwrap();
    assert!(has_focus, "EditBox should have focus after SetFocus");

    env.exec("TestEB:ClearFocus()").unwrap();
    let has_focus: bool = env.eval("return TestEB:HasFocus()").unwrap();
    assert!(!has_focus, "EditBox should not have focus after ClearFocus");
}

#[test]
fn test_editbox_focus_switches_between_frames() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local eb1 = CreateFrame("EditBox", "TestEB1", UIParent)
        local eb2 = CreateFrame("EditBox", "TestEB2", UIParent)
        eb1:SetFocus()
    "#,
    )
    .unwrap();

    let eb1_focus: bool = env.eval("return TestEB1:HasFocus()").unwrap();
    assert!(eb1_focus);

    env.exec("TestEB2:SetFocus()").unwrap();
    // Only eb2 should have focus (eb1 doesn't auto-lose)
    let eb2_focus: bool = env.eval("return TestEB2:HasFocus()").unwrap();
    assert!(eb2_focus);
}

#[test]
fn editbox_lua_focus_transitions_dispatch_once_with_current_state() {
    let env = WowLuaEnv::new().unwrap();
    let calls: String = env
        .eval(
            r#"
        local first = CreateFrame('EditBox')
        local second = CreateFrame('EditBox')
        local calls = {}
        local function record(label, frame, event)
            table.insert(calls, label .. ':' .. event .. ':' .. tostring(frame:HasFocus()))
        end
        first:SetScript('OnEditFocusGained', function(self) record('first', self, 'gained') end)
        first:HookScript('OnEditFocusLost', function(self) record('first', self, 'lost') end)
        second:SetScript('OnEditFocusGained', function(self) record('second', self, 'gained') end)
        second:SetScript('OnEditFocusLost', function(self) record('second', self, 'lost') end)
        first:SetFocus()
        first:SetFocus()
        second:SetFocus()
        first:ClearFocus()
        second:SetFocus()
        second:ClearFocus()
        second:ClearFocus()
        return table.concat(calls, ',')
    "#,
        )
        .unwrap();
    assert_eq!(
        calls,
        "first:gained:true,first:lost:false,second:gained:true,second:lost:false"
    );
}

#[test]
fn editbox_focus_lost_redirect_does_not_gain_stale_target() {
    let env = WowLuaEnv::new().unwrap();
    let calls: String = env
        .eval(
            r#"
        local first = CreateFrame('EditBox')
        local requested = CreateFrame('EditBox')
        local redirected = CreateFrame('EditBox')
        local calls = {}
        first:SetFocus()
        first:SetScript('OnEditFocusLost', function(self)
            table.insert(calls, 'lost:' .. tostring(self:HasFocus()))
            redirected:SetFocus()
        end)
        requested:SetScript('OnEditFocusGained', function() table.insert(calls, 'stale') end)
        redirected:SetScript('OnEditFocusGained', function(self)
            table.insert(calls, 'redirected:' .. tostring(self:HasFocus()))
        end)
        requested:SetFocus()
        assert(redirected:HasFocus() and not requested:HasFocus())
        return table.concat(calls, ',')
    "#,
        )
        .unwrap();
    assert_eq!(calls, "lost:false,redirected:true");
}

#[test]
fn editbox_focus_dispatches_intrinsic_bindings_in_order() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("FocusBindingProbe = function() end").unwrap();
    let root = tempfile::tempdir().unwrap();
    let toc = root.path().join("FocusBindings.toc");
    std::fs::write(&toc, "## Title: Focus bindings\nBindings.xml\n").unwrap();
    std::fs::write(root.path().join("Bindings.xml"), r#"
        <Ui>
            <Frame name="FocusPrecall" intrinsic="true"><Scripts>
                <OnEditFocusLost intrinsicOrder="precall">FocusBindingProbe('pre', self)</OnEditFocusLost>
            </Scripts></Frame>
            <Frame name="FocusPostcall" virtual="true"><Scripts>
                <OnEditFocusLost intrinsicOrder="postcall">FocusBindingProbe('post', self)</OnEditFocusLost>
            </Scripts></Frame>
        </Ui>
    "#).unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let bindings: String = env
        .eval(
            r#"
        local calls = {}
        FocusBindingProbe = function(binding, self)
            table.insert(calls, binding .. ':' .. tostring(self:HasFocus()))
        end
        local edit = CreateFrame('EditBox', nil, UIParent, 'FocusPrecall,FocusPostcall')
        assert(type(edit:GetScript('OnEditFocusLost', 0)) == 'function')
        assert(type(edit:GetScript('OnEditFocusLost', 2)) == 'function')
        edit:SetScript('OnEditFocusLost', function(self)
            table.insert(calls, 'normal:' .. tostring(self:HasFocus()))
        end)
        edit:SetFocus()
        edit:ClearFocus()
        return table.concat(calls, ',')
    "#,
        )
        .unwrap();
    assert_eq!(bindings, "pre:false,normal:false,post:false");
}

#[test]
fn editbox_focus_error_reports_and_other_focus_callbacks_continue() {
    let env = WowLuaEnv::new().unwrap();
    let hidden: bool = env
        .eval(
            r#"
        local popup = CreateFrame('Frame')
        local first = CreateFrame('EditBox')
        local second = CreateFrame('EditBox')
        first:SetScript('OnEditFocusLost', function() error('focus cleanup failure') end)
        second:SetScript('OnEditFocusGained', function() popup:Hide() end)
        first:SetFocus()
        second:SetFocus()
        return not popup:IsShown() and second:HasFocus()
    "#,
        )
        .unwrap();
    assert!(
        hidden,
        "gained callback must run despite former owner's failing lost callback"
    );
    assert!(
        env.state()
            .borrow()
            .lua_errors
            .iter()
            .any(|error| error.contains("focus cleanup failure"))
    );
}

#[test]
fn test_button_get_text_height_measures_button_text() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local button = CreateFrame("Button", "TextHeightButton", UIParent)
        button:SetText("Quest")
    "#,
    )
    .unwrap();

    let height: f64 = env.eval("return TextHeightButton:GetTextHeight()").unwrap();
    assert!(
        height > 0.0,
        "Button:GetTextHeight should measure button text"
    );
    let two_lines: f64 = env
        .eval("TextHeightButton:SetText('Quest\\nQuest'); return TextHeightButton:GetTextHeight()")
        .unwrap();
    assert!(two_lines > 1.5 * height, "{two_lines} for two lines");
}

// ============================================================================
// EditBox: SetNumber / GetNumber
// ============================================================================

#[test]
fn test_editbox_set_get_number() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestEBNum", UIParent)
        eb:SetNumber(42.5)
    "#,
    )
    .unwrap();

    let num: f64 = env.eval("return TestEBNum:GetNumber()").unwrap();
    assert!((num - 42.5).abs() < 0.01);
}

/// The return of a Lua call sends no text change; the next frame update does.
fn deliver_text_changes(env: &WowLuaEnv, sent_before: usize) {
    let sent: f64 = env.eval("return #EditBoxChangeProbe.changes").unwrap();
    assert_eq!(sent, sent_before as f64);
    env.fire_on_update(0.016).unwrap();
}

#[test]
fn set_formatted_text_and_string_format_share_the_integer_precision() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local text = CreateFrame('Frame'):CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        for _, case in ipairs({
            {'|cff%.2x%.2x%.2x%s|r', '|cff0070deShaman|r', 0, 112, 222, 'Shaman'},
            {'%.3d/%.2X/%.2u/%.2o/%.2i', '007/0A/05/07/03', 7, 10, 5, 7, 3},
            {'%05.3d', '  007', 7},
        }) do
            assert(string.format(case[1], unpack(case, 3)) == case[2], case[1])
            text:SetFormattedText(case[1], unpack(case, 3))
            assert(text:GetText() == case[2], case[1])
        end
    "#,
        )
        .unwrap();
}

#[test]
fn editbox_set_text_and_number_dispatch_in_the_next_update() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
            EditBoxChangeProbe = CreateFrame("EditBox", nil, UIParent)
            EditBoxChangeProbe:SetSize(200, 20)
            EditBoxChangeProbe:Show()
            EditBoxChangeProbe.changes = {}
            EditBoxChangeProbe.callReturned = false
            EditBoxChangeProbe:HookScript("OnTextChanged", function(_, userInput)
                table.insert(EditBoxChangeProbe.changes,
                    tostring(userInput) .. ":" .. tostring(EditBoxChangeProbe.callReturned))
            end)
            EditBoxChangeProbe:SetText("alpha")
            EditBoxChangeProbe:SetText("alpha")
            assert(#EditBoxChangeProbe.changes == 0)
            EditBoxChangeProbe.callReturned = true
        "#,
    )
    .unwrap();
    deliver_text_changes(&env, 0);
    let after_set_text: (f64, String) = env
        .eval("return #EditBoxChangeProbe.changes, EditBoxChangeProbe.changes[1]")
        .unwrap();
    assert_eq!(after_set_text, (1.0, "false:true".into()));

    env.exec(
        r#"
            EditBoxChangeProbe.callReturned = false
            EditBoxChangeProbe:SetNumber(4)
            assert(#EditBoxChangeProbe.changes == 1)
            EditBoxChangeProbe.callReturned = true
        "#,
    )
    .unwrap();
    deliver_text_changes(&env, 1);
    let after_set_number: (f64, String) = env
        .eval("return #EditBoxChangeProbe.changes, EditBoxChangeProbe.changes[2]")
        .unwrap();
    assert_eq!(after_set_number, (2.0, "false:true".into()));

    env.exec(
        r#"
            EditBoxChangeProbe.callReturned = false
            EditBoxChangeProbe:SetNumber(4)
            EditBoxChangeProbe.callReturned = true
        "#,
    )
    .unwrap();
    deliver_text_changes(&env, 2);
    let after_unchanged_number: f64 = env.eval("return #EditBoxChangeProbe.changes").unwrap();
    assert_eq!(after_unchanged_number, 2.0);

    env.exec(
        r#"
            EditBoxChangeProbe.callReturned = false
            EditBoxChangeProbe:SetText("omega")
            assert(#EditBoxChangeProbe.changes == 2)
            EditBoxChangeProbe.callReturned = true
        "#,
    )
    .unwrap();
    deliver_text_changes(&env, 2);
    let after_text: (f64, String) = env
        .eval("return #EditBoxChangeProbe.changes, EditBoxChangeProbe.changes[3]")
        .unwrap();
    assert_eq!(after_text, (3.0, "false:true".into()));
}

#[test]
fn test_editbox_get_number_default() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local eb = CreateFrame("EditBox", "TestEBNumDef", UIParent)"#)
        .unwrap();

    let num: f64 = env.eval("return TestEBNumDef:GetNumber()").unwrap();
    assert_eq!(num, 0.0, "GetNumber should return 0 when no text set");
}

// ============================================================================
// CheckButton: SetChecked / GetChecked
// ============================================================================

#[test]
fn test_checkbutton_checked_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local cb = CreateFrame("CheckButton", "TestCB", UIParent)"#)
        .unwrap();

    let checked: bool = env.eval("return TestCB:GetChecked()").unwrap();
    assert!(!checked, "CheckButton should be unchecked initially");

    env.exec("TestCB:SetChecked(true)").unwrap();
    let checked: bool = env.eval("return TestCB:GetChecked()").unwrap();
    assert!(
        checked,
        "CheckButton should be checked after SetChecked(true)"
    );

    env.exec("TestCB:SetChecked(false)").unwrap();
    let checked: bool = env.eval("return TestCB:GetChecked()").unwrap();
    assert!(
        !checked,
        "CheckButton should be unchecked after SetChecked(false)"
    );
}

// ============================================================================
// SimpleHTML: SetHyperlinkFormat / GetHyperlinkFormat
// ============================================================================

#[test]
fn test_simplehtml_hyperlink_format() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sh = CreateFrame("SimpleHTML", "TestSH", UIParent)
        sh:SetHyperlinkFormat("|H%s|h[%s]|h")
    "#,
    )
    .unwrap();

    let fmt: String = env.eval("return TestSH:GetHyperlinkFormat()").unwrap();
    assert_eq!(fmt, "|H%s|h[%s]|h");
}

// ============================================================================
// SimpleHTML: SetHyperlinksEnabled / GetHyperlinksEnabled
// ============================================================================

#[test]
fn test_simplehtml_hyperlinks_enabled() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sh = CreateFrame("SimpleHTML", "TestSHEnabled", UIParent)
        sh:SetHyperlinksEnabled(false)
    "#,
    )
    .unwrap();

    let enabled: bool = env
        .eval("return TestSHEnabled:GetHyperlinksEnabled()")
        .unwrap();
    assert!(!enabled);
}

// ============================================================================
// SimpleHTML: SetText strips HTML tags
// ============================================================================

#[test]
fn test_simplehtml_settext_strips_tags() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sh = CreateFrame("SimpleHTML", "TestSHText", UIParent)
        sh:SetText("<p>Hello <b>World</b></p>")
    "#,
    )
    .unwrap();

    let text: String = env.eval("return TestSHText:GetTextData()[1].text").unwrap();
    assert_eq!(text, "Hello World", "HTML tags should be stripped");
}

#[test]
fn test_simplehtml_indented_word_wrap_round_trips_by_text_type() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sh = CreateFrame("SimpleHTML", "TestSHIndentWrap", UIParent)
        sh:SetIndentedWordWrap("p", true)
    "#,
    )
    .unwrap();

    let enabled: bool = env
        .eval(r#"return TestSHIndentWrap:GetIndentedWordWrap("p")"#)
        .unwrap();
    assert!(
        enabled,
        "SimpleHTML should report the stored indented word wrap state for the text type"
    );

    let default_other: bool = env
        .eval(r#"return TestSHIndentWrap:GetIndentedWordWrap("h1")"#)
        .unwrap();
    assert!(
        !default_other,
        "SimpleHTML should default to false for text types without stored wrap state"
    );
}

// ============================================================================
// Drag/Moving: SetMovable / IsMovable / StartMoving / StopMovingOrSizing
// ============================================================================

#[test]
fn test_movable_set_get() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestMovable", UIParent)
        f:SetMovable(true)
    "#,
    )
    .unwrap();

    let movable: bool = env.eval("return TestMovable:IsMovable()").unwrap();
    assert!(movable);
}

#[test]
fn test_resizable_set_get() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestResizable", UIParent)
        f:SetResizable(true)
    "#,
    )
    .unwrap();

    let resizable: bool = env.eval("return TestResizable:IsResizable()").unwrap();
    assert!(resizable);
}

#[test]
fn test_clamped_to_screen_set_get() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestClamped", UIParent)
        f:SetClampedToScreen(true)
    "#,
    )
    .unwrap();

    let clamped: bool = env.eval("return TestClamped:IsClampedToScreen()").unwrap();
    assert!(clamped);
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
#[test]
fn retail_clamp_setters_return_zero_values() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r##"
        local frame = CreateFrame("Frame", "ClampSetterReturns", UIParent)
        assert(select("#", frame:SetClampedToScreen(true)) == 0)
        assert(frame:IsClampedToScreen())
        assert(select("#", frame:SetClampedToScreen(false)) == 0)
        assert(not frame:IsClampedToScreen())
        assert(select("#", frame:SetClampRectInsets(1, 2, 3, 4)) == 0)
        local left, right, top, bottom = frame:GetClampRectInsets()
        assert(left == 1 and right == 2 and top == 3 and bottom == 4)
        assert(select("#", frame:SetClampRectInsets(5, 6, 7, 8)) == 0)
        left, right, top, bottom = frame:GetClampRectInsets()
        assert(left == 5 and right == 6 and top == 7 and bottom == 8)
        "##,
    )
    .unwrap();
}

// ============================================================================
// StartSizing / StopMovingOrSizing / Resize bounds
// ============================================================================

#[test]
fn test_start_sizing_requires_resizable() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestSizingNotResizable", UIParent)
        f:SetSize(200, 100)
        f:StartSizing("BOTTOMRIGHT")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name("TestSizingNotResizable")
        .unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(
        !frame.is_sizing,
        "StartSizing should be ignored when frame is not resizable"
    );
}

#[test]
fn test_start_sizing_sets_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestSizingState", UIParent)
        f:SetSize(200, 100)
        f:SetResizable(true)
        f:StartSizing("BOTTOMRIGHT")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestSizingState").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(frame.is_sizing, "StartSizing should set is_sizing flag");
    assert_eq!(
        frame.sizing_point,
        wow_ui_sim::widget::AnchorPoint::BottomRight
    );
}

#[test]
fn test_start_sizing_bottomleft() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestSizingBL", UIParent)
        f:SetSize(200, 100)
        f:SetResizable(true)
        f:StartSizing("BOTTOMLEFT")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestSizingBL").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(frame.is_sizing);
    assert_eq!(
        frame.sizing_point,
        wow_ui_sim::widget::AnchorPoint::BottomLeft
    );
}

#[test]
fn test_start_sizing_defaults_to_bottomright() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestSizingDefault", UIParent)
        f:SetSize(200, 100)
        f:SetResizable(true)
        f:StartSizing()
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestSizingDefault").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(frame.is_sizing);
    assert_eq!(
        frame.sizing_point,
        wow_ui_sim::widget::AnchorPoint::BottomRight,
        "StartSizing with no argument should default to BOTTOMRIGHT"
    );
}

#[test]
fn test_stop_moving_or_sizing_clears_sizing() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestStopSizing", UIParent)
        f:SetSize(200, 100)
        f:SetResizable(true)
        f:StartSizing("BOTTOMRIGHT")
    "#,
    )
    .unwrap();

    {
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("TestStopSizing").unwrap();
        assert!(state.widgets.get(id).unwrap().is_sizing);
    }

    env.exec("TestStopSizing:StopMovingOrSizing()").unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestStopSizing").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(
        !frame.is_sizing,
        "StopMovingOrSizing should clear is_sizing"
    );
    assert!(
        frame.user_placed,
        "StopMovingOrSizing should set user_placed after sizing"
    );
}

#[test]
fn test_resize_bounds_clamp() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestResizeBounds", UIParent)
        f:SetSize(200, 100)
        f:SetResizable(true)
        f:SetResizeBounds(100, 50, 300, 200)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestResizeBounds").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert_eq!(frame.resize_bounds_min, (100.0, 50.0));
    assert_eq!(frame.resize_bounds_max, (300.0, 200.0));
}

// ============================================================================
// Alpha: SetAlpha / GetAlpha on frames
// ============================================================================

#[test]
fn test_set_alpha_zero_persists() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local f = CreateFrame("Button", "TestAlphaZeroBtn", UIParent)
        f:SetAlpha(0)
    "#,
    )
    .unwrap();

    let alpha: f64 = env.eval("return TestAlphaZeroBtn:GetAlpha()").unwrap();
    assert!(
        alpha.abs() < 0.001,
        "Button with SetAlpha(0) should have alpha=0, got {alpha}"
    );

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TestAlphaZeroBtn").unwrap();
    let frame = state.widgets.get(id).unwrap();
    assert!(
        frame.alpha.abs() < 0.001,
        "Rust frame.alpha should be 0, got {}",
        frame.alpha
    );
}

// ============================================================================
// Button / CheckButton / EditBox: mouse enabled by default
// ============================================================================

#[test]
fn test_button_mouse_enabled_by_default() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"CreateFrame("Button", "TestMouseBtn", UIParent)"#)
        .unwrap();
    let enabled: bool = env
        .eval("return TestMouseBtn:IsMouseClickEnabled()")
        .unwrap();
    assert!(enabled, "Button should have mouse enabled by default");
}

#[test]
fn test_checkbutton_mouse_enabled_by_default() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"CreateFrame("CheckButton", "TestMouseCB", UIParent)"#)
        .unwrap();
    let enabled: bool = env
        .eval("return TestMouseCB:IsMouseClickEnabled()")
        .unwrap();
    assert!(enabled, "CheckButton should have mouse enabled by default");
}

#[test]
fn test_frame_mouse_disabled_by_default() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"CreateFrame("Frame", "TestMouseFrame", UIParent)"#)
        .unwrap();
    let enabled: bool = env
        .eval("return TestMouseFrame:IsMouseClickEnabled()")
        .unwrap();
    assert!(!enabled, "Frame should not have mouse enabled by default");
}

#[test]
fn browser_methods_are_visible_on_their_own_types_only() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(object, kind, navigates, focuses)
            assert(object:GetObjectType() == kind, kind)
            assert((object.NavigateHome ~= nil) == navigates, kind .. ':NavigateHome')
            assert((object.SetFocus ~= nil) == focuses, kind .. ':SetFocus')
        end
        -- The plain Frame comes first and last: the types must not share a cached index.
        check(CreateFrame('Frame'), 'Frame', false, false)
        check(CreateFrame('Browser'), 'Browser', true, true)
        local checkout = CreateFrame('Checkout')
        check(checkout, checkout:GetObjectType(), false, true)
        check(CreateFrame('EditBox'), 'EditBox', false, true)
        check(CreateFrame('Button'), 'Button', false, false)
        check(CreateFrame('Frame'), 'Frame', false, false)
        assert(WorldFrame.NavigateHome == nil and WorldFrame.SetFocus == nil)

        local box = CreateFrame('EditBox', nil, UIParent)
        box:SetAutoFocus(false)
        box:SetFocus()
        assert(box:HasFocus())
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn off_screen_fog_and_animation_values_read_back() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local off = CreateFrame("OffScreenFrame", nil, UIParent)
        assert(off:GetMaxSnapshots() == 1, "a new frame keeps one snapshot")
        off:SetMaxSnapshots(4)
        assert(off:GetMaxSnapshots() == 4)
        assert(off:TakeSnapshot() == 0 and off:UsesNPOT() == true and off:IsSnapshotValid(1) == false)
        assert(off:ApplySnapshot(off:CreateTexture(), 1) == false)
        off:Flush()
        local function from_addon() return off:TakeSnapshot(), off:UsesNPOT() end
        debug.setobjecttaint(from_addon, "SnapshotAddon")
        local id, npot = securecall(from_addon)
        assert(id == nil and npot == nil, "add-ons are refused")

        local fog = CreateFrame("FogOfWarFrame", nil, UIParent)
        assert(fog:GetFogOfWarBackgroundTexture() == nil and fog:GetFogOfWarMaskTexture() == nil)
        fog:SetFogOfWarBackgroundTexture("Interface\\Fog", true, true)
        fog:SetFogOfWarMaskTexture(1234)
        assert(fog:GetFogOfWarBackgroundTexture() == "Interface\\Fog")
        assert(fog:GetFogOfWarMaskTexture() == 1234)
        fog:SetFogOfWarBackgroundAtlas("fog-atlas")
        assert(fog:GetFogOfWarBackgroundTexture() == nil, "the atlas replaces the texture")

        local animation = UIParent:CreateAnimationGroup():CreateAnimation("Alpha")
        animation:SetSmoothProgress(0.25)
        assert(animation:GetSmoothProgress() == 0.25)
        animation:SetSmoothProgress("2")
        assert(animation:GetSmoothProgress() == 2 and not pcall(animation.SetSmoothProgress, animation, 1/0))

        local browser = CreateFrame("Browser", nil, UIParent)
        for _, name in ipairs({"NavigateBack", "NavigateForward", "NavigateReload", "NavigateStop",
            "DeleteCookies", "CopyExternalLink"}) do
            assert(#{browser[name](browser)} == 0, name)
        end
        "#,
    )
    .unwrap();
}

/// The calls of the text selection in the stock `ScrollingMessageFrame.lua`.
#[test]
#[cfg(not(feature = "client-wrath"))]
fn a_font_string_finds_its_letters_by_place() {
    use wow_ui_sim::render::font::WowFontSystem;
    let env = WowLuaEnv::new().unwrap();
    let fonts = WowFontSystem::new_without_casc();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    env.exec(
        r#"
        local line = UIParent:CreateFontString(nil, "ARTWORK")
        line:SetPoint("BOTTOMLEFT", 100, 200)
        line:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        assert(line:FindCharacterIndexAtCoordinate(100, 200) == nil, "no text, no letter")
        line:SetText("ab|cffff0000cd|r")
        local bottom, middle = line:GetBottom(), select(2, line:GetCenter())

        local first, inside = line:FindCharacterIndexAtCoordinate(101, middle)
        assert(first == 1 and inside == true, "the first letter")
        first, inside = line:FindCharacterIndexAtCoordinate(50, middle)
        assert(first == 1 and inside == false, "left of the text")
        local last, past = line:FindCharacterIndexAtCoordinate(900, middle)
        assert(last == #"ab|cffff0000cd" + 1 and past == false, "right of the text")

        -- The third letter starts after the two letters before it, and its index after "ab".
        local before = line:CalculateScreenAreaFromCharacterSpan(1, 3)
        assert(#before == 1 and before[1].left == 0 and before[1].width > 0)
        local third = line:FindCharacterIndexAtCoordinate(100 + before[1].width + 1, middle)
        assert(third == 3, tostring(third))
        local all = line:CalculateScreenAreaFromCharacterSpan(1, #line:GetText() + 1)[1]
        assert(all.width > before[1].width and all.height > 0)
        assert(all.bottom >= -1 and all.bottom + all.height <= line:GetTop() - bottom + 1)
        local size = #line:GetText()
        local place = line:CalculateScreenAreaFromCharacterSpan(3, 3)[1]
        assert(place.width == 0 and math.abs(place.left - before[1].width) < 2, "an empty span")
        local last = line:CalculateScreenAreaFromCharacterSpan(size + 1, size + 1)[1]
        assert(last.width == 0 and last.left > place.left, "the end of the text")
        assert(line:CalculateScreenAreaFromCharacterSpan(3, 2) == nil, "a reversed span")
        assert(line:CalculateScreenAreaFromCharacterSpan(1, size + 2) == nil, "past the text")
        assert(not pcall(line.FindCharacterIndexAtCoordinate, line, 1))

        line:SetText("ab\ncd")
        assert(#line:CalculateScreenAreaFromCharacterSpan(1, 6) == 2, "one area for each row")
        local second = line:FindCharacterIndexAtCoordinate(101, line:GetBottom() + 2)
        assert(second == 4, tostring(second))
        "#,
    )
    .unwrap();
}

#[test]
fn each_object_type_has_its_own_method_functions() {
    let result: String = WowLuaEnv::new()
        .unwrap()
        .eval(
            r#"
            local frame, other = CreateFrame("Frame"), CreateFrame("Frame")
            local button, texture = CreateFrame("Button"), frame:CreateTexture()
            local seen = {}
            for _, object in ipairs({ frame, button, texture }) do
                local method = object.GetObjectType
                if seen[method] then return "shared by " .. seen[method] end
                seen[method] = object:GetObjectType()
            end
            if frame.GetObjectType ~= other.GetObjectType then return "not shared by the type" end
            return seen[frame.GetObjectType] .. seen[button.GetObjectType] .. seen[texture.GetObjectType]
            "#,
        )
        .unwrap();
    assert_eq!(result, "FrameButtonTexture");
}
