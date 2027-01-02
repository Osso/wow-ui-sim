//! Integration tests for the key dispatch subsystem.
//!
//! Covers: ESC dispatch, keybinding lookup + execution, EditBox text input,
//! and unbound key as a silent no-op.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn key_down_state_tracks_real_dispatch_and_release() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "KeyDownStateFrame", UIParent)
        frame:EnableKeyboard(true)
        frame:SetScript("OnKeyDown", function(_, key)
            _G.key_down_seen = { key, IsKeyDown(key), IsKeyDown("F2") }
        end)
        "#,
    )
    .unwrap();
    let id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("KeyDownStateFrame")
        .unwrap();
    env.state().borrow_mut().focused_frame_id = Some(id);

    assert!(!env.eval::<bool>("return IsKeyDown('Q')").unwrap());
    env.send_key_down("Q", None).unwrap();
    let seen: (String, bool, bool) = env.eval("return unpack(_G.key_down_seen)").unwrap();
    assert_eq!(seen, ("Q".into(), true, false));
    assert!(env.eval::<bool>("return IsKeyDown('Q')").unwrap());
    env.send_key_up("Q");
    assert!(!env.eval::<bool>("return IsKeyDown('Q')").unwrap());
}

#[test]
fn synthetic_key_press_releases_and_headless_keys_start_up() {
    let env = env();
    assert!(!env.eval::<bool>("return IsKeyDown('F2')").unwrap());
    env.send_key_press("F2", None).unwrap();
    assert!(!env.eval::<bool>("return IsKeyDown('F2')").unwrap());
}

// ── ESC dispatch ──────────────────────────────────────────────────────────────

#[test]
fn esc_with_focused_editbox_fires_on_escape_pressed_and_returns_early() {
    let env = env();
    // Create an editbox, set an OnEscapePressed that sets a flag and returns true.
    env.exec(
        r#"
        _G.escaped = false
        local eb = CreateFrame("EditBox", "TestEscEB", UIParent)
        eb:SetScript("OnEscapePressed", function(self)
            _G.escaped = true
            return true
        end)
        "#,
    )
    .unwrap();

    // Focus the editbox by clicking it.
    let eb_id = {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.get_id_by_name("TestEscEB")
    };
    if let Some(id) = eb_id {
        env.state().borrow_mut().focused_frame_id = Some(id);
    }

    env.send_key_press("ESCAPE", None).unwrap();

    let escaped: bool = env.eval("return _G.escaped").unwrap();
    assert!(escaped, "OnEscapePressed should have fired");
}

#[test]
fn esc_does_not_error_with_no_focus() {
    let env = env();
    // Sending ESC with no focus and no target should be a no-op (or toggle
    // GameMenuFrame) without panicking or returning an error.
    let result = env.send_key_press("ESCAPE", None);
    assert!(result.is_ok(), "ESC with no focus should not error");
}

#[test]
fn esc_dispatches_blizzard_toggle_game_menu_binding() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TOGGLEGAMEMENU">ToggleGameMenu()</Binding>"#,
    );
    env.exec(
        r#"
        _G.escape_count = 0
        function ToggleGameMenu()
            _G.escape_count = _G.escape_count + 1
        end
        "#,
    )
    .unwrap();

    env.send_key_press("ESCAPE", None).unwrap();

    let count: i32 = env.eval("return _G.escape_count").unwrap();
    assert_eq!(count, 1, "ESC should run the TOGGLEGAMEMENU binding");
}

#[test]
fn spell_stop_casting_clears_active_cast() {
    let env = env();
    let (first_stop, casting_after_first, second_stop): (bool, bool, bool) = env
        .eval(
            r#"
            CastSpellByID(19750)
            local firstStop = SpellStopCasting()
            local castingAfterFirst = UnitCastingInfo("player") ~= nil
            local secondStop = SpellStopCasting()
            return firstStop, castingAfterFirst, secondStop
            "#,
        )
        .unwrap();

    assert!(
        first_stop,
        "SpellStopCasting should report an interrupted cast"
    );
    assert!(
        !casting_after_first,
        "SpellStopCasting should clear casting state"
    );
    assert!(
        !second_stop,
        "SpellStopCasting should return false when nothing is casting"
    );
}

// ── Keybinding dispatch ───────────────────────────────────────────────────────

#[test]
fn bound_key_dispatches_lua_code() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TOGGLEBACKPACK">ToggleBackpack()</Binding>"#,
    );
    // Set a custom binding whose Lua code sets a global flag.
    env.exec(
        r#"
        _G.binding_fired = false
        SetBinding("CTRL-X", "TOGGLEBACKPACK")
        -- Override ToggleBackpack to set our flag instead
        function ToggleBackpack() _G.binding_fired = true end
        "#,
    )
    .unwrap();

    env.send_key_press("CTRL-X", None).unwrap();

    let fired: bool = env.eval("return _G.binding_fired").unwrap();
    assert!(fired, "bound key should have dispatched its Lua code");
}

#[test]
fn unbound_key_is_silent_no_op() {
    let env = env();
    // A key that has no binding should do nothing and not error.
    let result = env.send_key_press("F12", None);
    assert!(result.is_ok(), "unbound key should be a silent no-op");
}

#[test]
fn default_keybindings_dispatch_on_init() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="OPENALLBAGS">ToggleAllBags()</Binding>"#,
    );
    env.exec(
        r#"
        _G.open_all_bags_fired = false
        function ToggleAllBags()
            _G.open_all_bags_fired = true
        end
        "#,
    )
    .unwrap();

    env.send_key_press("B", None).unwrap();

    let fired: bool = env.eval("return _G.open_all_bags_fired").unwrap();
    assert!(fired, "B should dispatch the default OPENALLBAGS binding");
}

#[test]
fn default_ctrl_q_binding_requests_simulator_exit() {
    let env = env();

    env.send_key_press("CTRL-Q", None).unwrap();

    let requested: bool = env
        .eval("return A_Admin.IsSimulatorExitRequested()")
        .unwrap();
    assert!(requested, "CTRL-Q should dispatch the default Quit binding");
}

#[test]
fn ctrl_q_control_character_without_modifier_requests_simulator_exit() {
    let env = env();

    env.send_key_press("\u{11}", None).unwrap();

    let requested: bool = env
        .eval("return A_Admin.IsSimulatorExitRequested()")
        .unwrap();
    assert!(
        requested,
        "Ctrl+Q may arrive from iced as ASCII DC1 without a modifier flag"
    );
}

#[test]
fn quit_game_global_requests_simulator_exit() {
    let env = env();
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Login);

    env.exec("QuitGame()").unwrap();

    let requested: bool = env
        .eval("return A_Admin.IsSimulatorExitRequested()")
        .unwrap();
    assert!(requested, "QuitGame should use the simulator exit path");
}

#[test]
fn action_button_key_dispatch_casts_once_through_button_down() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="ACTIONBUTTON1" runOnUp="true">
            if keystate == "down" then ActionButtonDown(1) else ActionButtonUp(1) end
        </Binding>"#,
    );
    env.exec(
        r#"
        A_Admin.SetActionSlot(1, 19750)
        local button = CreateFrame("Button", "ActionButton1", UIParent)
        button.action = 1
        button:SetButtonState("NORMAL")

        _G.spellcast_start_count = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("UNIT_SPELLCAST_START")
        listener:SetScript("OnEvent", function()
            _G.spellcast_start_count = _G.spellcast_start_count + 1
        end)
        "#,
    )
    .unwrap();

    env.send_key_press("1", None).unwrap();

    let count: i64 = env.eval("return _G.spellcast_start_count").unwrap();
    assert_eq!(
        count, 1,
        "ACTIONBUTTON1 key dispatch should not call both ActionButtonDown and UseAction"
    );
}

// ── EditBox text input ────────────────────────────────────────────────────────

#[test]
fn editbox_receives_typed_text() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestTypeEB", UIParent)
        eb:SetText("")
        "#,
    )
    .unwrap();

    // Focus the editbox.
    let eb_id = {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.get_id_by_name("TestTypeEB")
    };
    if let Some(id) = eb_id {
        env.state().borrow_mut().focused_frame_id = Some(id);
    }

    // Send individual characters.
    env.send_key_press("a", Some("a")).unwrap();
    env.send_key_press("b", Some("b")).unwrap();
    env.send_key_press("c", Some("c")).unwrap();

    // Read back via GetText.
    let text: String = env
        .eval(r#"return TestTypeEB:GetText()"#)
        .unwrap_or_default();
    assert_eq!(text, "abc", "EditBox should contain the typed characters");
}

#[test]
fn focused_editbox_inserts_printable_key_when_text_payload_is_missing() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestFallbackTextEB", UIParent)
        eb:SetText("")
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("A", None).unwrap();
    env.send_key_press("B", None).unwrap();

    let text: String = env.eval(r#"return TestFallbackTextEB:GetText()"#).unwrap();
    assert_eq!(
        text, "ab",
        "focused EditBox should insert printable key names when the GUI event has no text payload"
    );
}

#[test]
fn editbox_on_text_changed_fires_on_input() {
    let env = env();
    env.exec(
        r#"
        _G.change_count = 0
        local eb = CreateFrame("EditBox", "TestChangedEB", UIParent)
        eb:SetScript("OnTextChanged", function(self, userInput)
            if userInput then _G.change_count = _G.change_count + 1 end
        end)
        "#,
    )
    .unwrap();

    let eb_id = {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.get_id_by_name("TestChangedEB")
    };
    if let Some(id) = eb_id {
        env.state().borrow_mut().focused_frame_id = Some(id);
    }

    // The client delivers a change at the next key or update, not at key return.
    env.send_key_press("x", Some("x")).unwrap();
    assert_eq!(env.eval::<i64>("return _G.change_count").unwrap(), 0);
    env.send_key_press("y", Some("y")).unwrap();
    assert_eq!(env.eval::<i64>("return _G.change_count").unwrap(), 1);

    env.fire_on_update(0.016).unwrap();
    assert_eq!(env.eval::<i64>("return _G.change_count").unwrap(), 2);
    env.fire_on_update(0.016).unwrap();
    assert_eq!(env.eval::<i64>("return _G.change_count").unwrap(), 2);
}

#[test]
fn editbox_backspace_removes_last_character() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestBkspEB", UIParent)
        eb:SetText("hello")
        eb:SetCursorPosition(5)
        "#,
    )
    .unwrap();

    let eb_id = {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.get_id_by_name("TestBkspEB")
    };
    if let Some(id) = eb_id {
        env.state().borrow_mut().focused_frame_id = Some(id);
    }

    env.send_key_press("BACKSPACE", None).unwrap();

    let text: String = env
        .eval(r#"return TestBkspEB:GetText()"#)
        .unwrap_or_default();
    assert_eq!(text, "hell", "Backspace should remove the last character");
}

#[test]
fn focused_editbox_typing_replaces_selection_and_consumes_it_before_public_insert() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "SelectedTypeEB", UIParent)
        eb:SetText("AB")
        eb:HighlightText(0, 1)
        eb:SetCursorPosition(1)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("X", Some("X")).unwrap();
    let after_key: (String, i64, i64) = env
        .eval("return SelectedTypeEB:GetText(), SelectedTypeEB:GetCursorPosition(), SelectedTypeEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(after_key, ("XB".into(), 1, 1));

    env.exec("SelectedTypeEB:Insert('Y')").unwrap();
    let after_insert: (String, i64, i64) = env
        .eval("return SelectedTypeEB:GetText(), SelectedTypeEB:GetCursorPosition(), SelectedTypeEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(after_insert, ("XYB".into(), 2, 2));
}

#[test]
fn focused_editbox_typing_replaces_utf8_byte_selection() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "SelectedUnicodeEB", UIParent)
        eb:SetText("aé猫z")
        eb:HighlightText(1, 6)
        eb:SetCursorPosition(6)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("X", Some("界")).unwrap();
    let result: (String, i64, i64) = env
        .eval("return SelectedUnicodeEB:GetText(), SelectedUnicodeEB:GetCursorPosition(), SelectedUnicodeEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(result, ("a界z".into(), 4, 2));
}

#[test]
fn focused_editbox_deletion_keys_remove_selected_range_and_consume_selection() {
    let mut results = Vec::new();
    for key in ["BACKSPACE", "DELETE"] {
        let env = env();
        env.exec(
            r#"
            local eb = CreateFrame("EditBox", "SelectedDeletionEB", UIParent)
            eb:SetText("aé猫z")
            eb:HighlightText(1, 6)
            eb:SetCursorPosition(6)
            eb:SetFocus()
            "#,
        )
        .unwrap();

        env.send_key_press(key, None).unwrap();
        let after_key: (String, i64, i64) = env
            .eval("return SelectedDeletionEB:GetText(), SelectedDeletionEB:GetCursorPosition(), SelectedDeletionEB:GetUTF8CursorPosition()")
            .unwrap();
        env.exec("SelectedDeletionEB:Insert('Q')").unwrap();
        let after_insert: (String, i64) = env
            .eval("return SelectedDeletionEB:GetText(), SelectedDeletionEB:GetCursorPosition()")
            .unwrap();
        results.push((key, after_key, after_insert));
    }
    assert_eq!(
        results,
        vec![
            ("BACKSPACE", ("az".into(), 1, 1), ("aQz".into(), 2)),
            ("DELETE", ("az".into(), 1, 1), ("aQz".into(), 2)),
        ]
    );
}

#[test]
fn selected_keyboard_edits_dispatch_callbacks_after_committing_text_and_caret() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "SelectedCallbackEB", UIParent)
        eb:SetText("AB")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local eb = SelectedCallbackEB
        eb:HighlightText(0, 1)
        eb:SetCursorPosition(1)
        _G.selected_edit_events = {}
        eb:SetScript("OnChar", function(self, char)
            table.insert(_G.selected_edit_events, table.concat({"char", char, self:GetText(), self:GetCursorPosition(), self:GetUTF8CursorPosition()}, ":"))
        end)
        eb:SetScript("OnTextChanged", function(self, userInput)
            table.insert(_G.selected_edit_events, table.concat({"changed", tostring(userInput), self:GetText(), self:GetCursorPosition(), self:GetUTF8CursorPosition()}, ":"))
        end)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    // The client delivers a change at the next key or update, not at key return.
    env.send_key_press("X", Some("X")).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(_G.selected_edit_events, ';')")
            .unwrap(),
        "char:X:XB:1:1"
    );
    env.exec("SelectedCallbackEB:HighlightText(0, 1); SelectedCallbackEB:SetCursorPosition(1)")
        .unwrap();
    env.send_key_press("BACKSPACE", None).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(_G.selected_edit_events, ';')")
            .unwrap(),
        "char:X:XB:1:1;changed:true:XB:1:1"
    );
    env.fire_on_update(0.016).unwrap();
    let events: String = env
        .eval("return table.concat(_G.selected_edit_events, ';')")
        .unwrap();
    assert_eq!(
        events,
        "char:X:XB:1:1;changed:true:XB:1:1;changed:true:B:0:0"
    );
}

#[test]
fn rejected_numeric_key_preserves_selection_for_next_valid_key() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "SelectedNumericEB", UIParent)
        eb:SetText("12")
        eb:HighlightText(0, 1)
        eb:SetCursorPosition(1)
        eb:SetNumeric(true)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("X", Some("X")).unwrap();
    let rejected: (String, i64) = env
        .eval("return SelectedNumericEB:GetText(), SelectedNumericEB:GetCursorPosition()")
        .unwrap();
    assert_eq!(rejected, ("12".into(), 1));

    env.send_key_press("9", Some("9")).unwrap();
    let accepted: (String, i64) = env
        .eval("return SelectedNumericEB:GetText(), SelectedNumericEB:GetCursorPosition()")
        .unwrap();
    assert_eq!(accepted, ("92".into(), 1));
    env.exec("SelectedNumericEB:Insert('8')").unwrap();
    assert_eq!(
        env.eval::<String>("return SelectedNumericEB:GetText()")
            .unwrap(),
        "982"
    );
}

#[test]
fn editbox_limit_rejects_overflow_at_end_and_middle_without_moving_caret() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "LimitedPositionEB", UIParent)
        eb:SetText("abc")
        eb:SetMaxLetters(4)
        eb:SetCursorPosition(3)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("D", Some("de")).unwrap();
    let after_append: (String, i64, i64) = env
        .eval("return LimitedPositionEB:GetText(), LimitedPositionEB:GetCursorPosition(), LimitedPositionEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(after_append, ("abc".into(), 3, 3));

    env.exec("LimitedPositionEB:SetCursorPosition(1)").unwrap();
    env.send_key_press("X", Some("XY")).unwrap();
    let after_middle: (String, i64, i64) = env
        .eval("return LimitedPositionEB:GetText(), LimitedPositionEB:GetCursorPosition(), LimitedPositionEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(after_middle, ("abc".into(), 1, 1));
}

#[test]
fn editbox_limit_rejection_preserves_selection_and_emits_no_edit_callbacks() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "LimitedSelectionEB", UIParent)
        eb:SetText("abcde")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local eb = LimitedSelectionEB
        eb:SetMaxLetters(4)
        eb:HighlightText(1, 4)
        eb:SetCursorPosition(4)
        _G.limit_events = {}
        eb:SetScript("OnChar", function(self, char)
            table.insert(_G.limit_events, "char:" .. char .. ":" .. self:GetText())
        end)
        eb:SetScript("OnTextChanged", function(self, userInput)
            table.insert(_G.limit_events, "changed:" .. tostring(userInput) .. ":" .. self:GetText())
        end)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("X", Some("XYZ")).unwrap();
    let rejected: (String, i64, String) = env
        .eval("return LimitedSelectionEB:GetText(), LimitedSelectionEB:GetCursorPosition(), table.concat(_G.limit_events, ';')")
        .unwrap();
    assert_eq!(rejected, ("abcde".into(), 4, "".into()));
    env.fire_on_update(0.016).unwrap();
    assert_eq!(env.eval::<i64>("return #_G.limit_events").unwrap(), 0);

    env.send_key_press("B", Some("BC")).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(_G.limit_events, ';')")
            .unwrap(),
        "char:B:aBCe;char:C:aBCe"
    );
    env.fire_on_update(0.016).unwrap();
    let accepted: (String, i64, i64, String) = env
        .eval("return LimitedSelectionEB:GetText(), LimitedSelectionEB:GetCursorPosition(), LimitedSelectionEB:GetUTF8CursorPosition(), table.concat(_G.limit_events, ';')")
        .unwrap();
    assert_eq!(
        accepted,
        (
            "aBCe".into(),
            3,
            3,
            "char:B:aBCe;char:C:aBCe;changed:true:aBCe".into()
        )
    );
}

#[test]
fn editbox_limit_counts_unicode_scalars_and_utf8_bytes_independently() {
    let env = env();
    env.exec(
        r#"
        local letters = CreateFrame("EditBox", "LimitedScalarsEB", UIParent)
        letters:SetText("é")
        letters:SetMaxLetters(2)
        letters:SetMaxBytes(6)
        letters:SetCursorPosition(2)
        letters:SetFocus()
        "#,
    )
    .unwrap();
    env.send_key_press("M", Some("猫")).unwrap();
    env.send_key_press("X", Some("x")).unwrap(); // 6 bytes fits, 3 scalars do not.
    let letters: (String, i64, i64) = env
        .eval("return LimitedScalarsEB:GetText(), LimitedScalarsEB:GetCursorPosition(), LimitedScalarsEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(letters, ("é猫".into(), 5, 2));

    env.exec(
        r#"
        local bytes = CreateFrame("EditBox", "LimitedBytesEB", UIParent)
        bytes:SetText("é")
        bytes:SetMaxLetters(3)
        bytes:SetMaxBytes(4)
        bytes:SetCursorPosition(2)
        bytes:SetFocus()
        "#,
    )
    .unwrap();
    env.send_key_press("M", Some("猫")).unwrap(); // 2 scalars fit, 5 bytes do not.
    let rejected: (String, i64, i64) = env
        .eval("return LimitedBytesEB:GetText(), LimitedBytesEB:GetCursorPosition(), LimitedBytesEB:GetUTF8CursorPosition()")
        .unwrap();
    assert_eq!(rejected, ("é".into(), 2, 1));
    env.send_key_press("A", Some("a")).unwrap();
    assert_eq!(
        env.eval::<String>("return LimitedBytesEB:GetText()")
            .unwrap(),
        "éa"
    );
}

#[test]
fn editbox_limit_zero_defaults_allow_multichar_unicode_input() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "UnlimitedInputEB", UIParent)
        eb:SetText("a")
        eb:SetCursorPosition(1)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("M", Some("猫é")).unwrap();
    let result: (String, i64, i64, i64, i64) = env
        .eval("return UnlimitedInputEB:GetText(), UnlimitedInputEB:GetCursorPosition(), UnlimitedInputEB:GetUTF8CursorPosition(), UnlimitedInputEB:GetMaxLetters(), UnlimitedInputEB:GetMaxBytes()")
        .unwrap();
    assert_eq!(result, ("a猫é".into(), 6, 3, 0, 0));
}

#[test]
fn editbox_cursor_keys_move_within_text_bounds() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestCursorKeysEB", UIParent)
        eb:SetText("hello")
        eb:SetCursorPosition(2)
        eb:SetFocus()
        "#,
    )
    .unwrap();

    env.send_key_press("LEFT", None).unwrap();
    let left_pos: i64 = env
        .eval(r#"return TestCursorKeysEB:GetCursorPosition()"#)
        .unwrap();
    env.send_key_press("RIGHT", None).unwrap();
    let right_pos: i64 = env
        .eval(r#"return TestCursorKeysEB:GetCursorPosition()"#)
        .unwrap();
    env.send_key_press("END", None).unwrap();
    let end_pos: i64 = env
        .eval(r#"return TestCursorKeysEB:GetCursorPosition()"#)
        .unwrap();
    env.send_key_press("HOME", None).unwrap();
    let home_pos: i64 = env
        .eval(r#"return TestCursorKeysEB:GetCursorPosition()"#)
        .unwrap();

    assert_eq!(left_pos, 1);
    assert_eq!(right_pos, 2);
    assert_eq!(end_pos, 5);
    assert_eq!(home_pos, 0);
}

/// Clean room answer 639. Two lines: `ab cd` and `ef gh`; each case selects `b cd` with the caret
/// at `caret`. The last field tells whether the selection is still there.
#[test]
fn caret_keys_move_from_the_old_caret_and_clear_the_selection() {
    let env = env();
    env.exec(
        r#"
        local eb = CreateFrame("EditBox", "TestCaretEB", UIParent)
        eb:SetMultiLine(true)
        eb:SetText("ab cd\nef gh")
        eb:SetFocus()
        "#,
    )
    .unwrap();
    let press = |key: &str, caret: i32| {
        {
            let mut sim = env.state().borrow_mut();
            let id = sim.widgets.get_id_by_name("TestCaretEB").unwrap();
            let frame = sim.widgets.get_mut_visual(id).unwrap();
            frame.editbox_highlight_range = Some((1, 5));
            frame.editbox_cursor_pos = caret;
        }
        env.send_key_press(key, None).unwrap();
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name("TestCaretEB").unwrap();
        let frame = sim.widgets.get(id).unwrap();
        (
            frame.editbox_cursor_pos,
            frame.editbox_highlight_range.is_some(),
        )
    };
    for (key, caret, place) in [
        ("LEFT", 5, 4),
        ("RIGHT", 1, 2),
        ("LEFT", 0, 0),
        ("RIGHT", 11, 11),
        ("HOME", 5, 0),
        ("HOME", 8, 6),
        ("END", 1, 5),
        ("END", 6, 11),
        ("END", 5, 5),
        ("ALT-HOME", 8, 6),
        ("CTRL-HOME", 8, 0),
        ("CTRL-END", 1, 11),
        ("CTRL-LEFT", 5, 3),
        ("CTRL-LEFT", 3, 0),
        ("CTRL-RIGHT", 1, 3),
        ("CTRL-RIGHT", 11, 11),
    ] {
        assert_eq!(press(key, caret), (place, false), "{key} at {caret}");
    }

    env.exec("TestCaretEB:SetAltArrowKeyMode(true)").unwrap();
    assert_eq!(
        press("LEFT", 5),
        (5, true),
        "the mode refuses a plain arrow"
    );
    assert_eq!(press("ALT-LEFT", 5), (4, false));
    assert_eq!(press("HOME", 5), (0, false), "the mode does not block Home");
    env.exec("TestCaretEB:SetAltArrowKeyMode(false)").unwrap();

    // INFERRED: Shift extends from the point where the selection began, also across it.
    press("LEFT", 5);
    let selection = |key: &str| {
        env.send_key_press(key, None).unwrap();
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name("TestCaretEB").unwrap();
        sim.widgets.get(id).unwrap().editbox_highlight_range
    };
    assert_eq!(selection("SHIFT-HOME"), Some((0, 4)));
    assert_eq!(selection("SHIFT-END"), Some((4, 5)));
    assert_eq!(selection("SHIFT-LEFT"), None);
    assert_eq!(selection("SHIFT-LEFT"), Some((3, 4)));
    assert_eq!(selection("SHIFT-LEFT"), Some((2, 4)));
    assert_eq!(selection("SHIFT-RIGHT"), Some((3, 4)));
    env.send_key_press("X", Some("x")).unwrap();
    let text: String = env.eval("return TestCaretEB:GetText()").unwrap();
    assert_eq!(text, "ab xd\nef gh");
}

// ── OnKeyDown propagation ─────────────────────────────────────────────────────

#[test]
fn on_key_down_fires_on_focused_frame() {
    let env = env();
    env.exec(
        r#"
        _G.key_down = nil
        local f = CreateFrame("Frame", "TestKeyDownFrame", UIParent)
        f:EnableKeyboard(true)
        f:SetScript("OnKeyDown", function(self, key)
            _G.key_down = key
        end)
        "#,
    )
    .unwrap();

    let frame_id = {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.get_id_by_name("TestKeyDownFrame")
    };
    if let Some(id) = frame_id {
        env.state().borrow_mut().focused_frame_id = Some(id);
    }

    env.send_key_press("Q", None).unwrap();

    let key: Option<String> = env.eval("return _G.key_down").unwrap_or(None);
    assert_eq!(
        key.as_deref(),
        Some("Q"),
        "OnKeyDown should receive the key"
    );
}

#[test]
fn enter_types_a_newline_only_in_a_multiline_box_without_a_handler() {
    let env = env();
    env.exec(
        r#"
        local box = CreateFrame("EditBox", "NewlineBox", UIParent)
        box:SetMultiLine(true)
        box:SetFocus()
        "#,
    )
    .unwrap();
    env.send_key_press("A", Some("a")).unwrap();
    let text = || env.eval::<String>("return NewlineBox:GetText()").unwrap();

    env.send_key_press("ENTER", Some("\r")).unwrap();
    assert_eq!(text(), "a\n");
    env.send_key_press("SHIFT-ENTER", Some("\r")).unwrap();
    assert_eq!(text(), "a\n\n", "a modifier changes nothing");
    env.exec("NewlineBox:SetText('a\\n')").unwrap();

    env.exec("NewlineBox:SetScript('OnEnterPressed', function() end)")
        .unwrap();
    env.send_key_press("ENTER", Some("\r")).unwrap();
    assert_eq!(text(), "a\n", "the handler owns the key");

    env.exec("NewlineBox:SetScript('OnEnterPressed', nil); NewlineBox:SetMultiLine(false)")
        .unwrap();
    env.send_key_press("ENTER", Some("\r")).unwrap();
    assert_eq!(text(), "a\n", "a single-line box types nothing");
}

/// Clean-room answer 131: a focused EditBox takes ENTER, ESCAPE and TAB,
/// whatever its handler returns or does with the focus, and without a handler.
#[test]
fn focused_editbox_takes_enter_escape_and_tab() {
    let env = env();
    env.exec(
        r#"
        ran = 0
        local button = CreateFrame("Button", "BoundButton", UIParent)
        button:RegisterForClicks("AnyDown", "AnyUp")
        button:SetScript("OnClick", function() ran = ran + 1 end)
        box = CreateFrame("EditBox", nil, UIParent)
        "#,
    )
    .unwrap();
    for (key, script) in [
        ("ENTER", "OnEnterPressed"),
        ("ESCAPE", "OnEscapePressed"),
        ("TAB", "OnTabPressed"),
    ] {
        env.exec(&format!("SetBindingClick('{key}', 'BoundButton')"))
            .unwrap();
        for handler in [
            "nil",
            "function() end",
            "function() return false end",
            "function() return true end",
            "function(self) self:ClearFocus() end",
            "function(self) self:Hide() end",
        ] {
            env.exec(&format!(
                "ran = 0; box:Show(); box:SetFocus(); box:SetScript('{script}', {handler})"
            ))
            .unwrap();
            env.send_key_press(key, None).unwrap();
            let ran: i32 = env.eval("return ran").unwrap();
            assert_eq!(ran, 0, "{key} with {handler}");
        }

        env.exec("box:ClearFocus(); ran = 0").unwrap();
        env.send_key_press(key, None).unwrap();
        let ran: i32 = env.eval("return ran").unwrap();
        assert_eq!(ran, 2, "{key} without focus runs the binding");
    }
}

/// An EditBox has its keyboard input on from creation, but takes a key only
/// with the focus.
#[test]
fn visible_editbox_without_focus_leaves_keys_to_the_binding() {
    let env = env();
    env.exec(
        r#"
        ran = 0
        local button = CreateFrame("Button", "BoundButton", UIParent)
        button:RegisterForClicks("AnyDown", "AnyUp")
        button:SetScript("OnClick", function() ran = ran + 1 end)
        SetBindingClick("W", "BoundButton")
        SetBindingClick("ESCAPE", "BoundButton")
        box = CreateFrame("EditBox", nil, UIParent)
        box:SetSize(100, 20)
        box:SetPoint("CENTER")
        box:ClearFocus()
        "#,
    )
    .unwrap();
    let ready: bool = env
        .eval("return box:IsVisible() and box:IsKeyboardEnabled() and not box:HasFocus()")
        .unwrap();
    assert!(ready);

    for (key, text) in [("W", Some("w")), ("ESCAPE", None)] {
        env.exec("ran = 0").unwrap();
        env.send_key_press(key, text).unwrap();
        let ran: i32 = env.eval("return ran").unwrap();
        assert_eq!(ran, 2, "{key} runs the binding");
    }
    let text: String = env.eval("return box:GetText()").unwrap();
    assert_eq!(text, "");
}

/// `OnKeyUp` of an EditBox runs only while it has the focus (clean-room
/// answer 170). This test expected it after `ClearFocus()` too.
#[test]
fn release_stays_with_the_editbox_that_took_the_key() {
    let env = env();
    env.exec(
        r#"
        seen, leaked = {}, {}
        box = CreateFrame("EditBox", nil, UIParent)
        box:SetScript("OnKeyUp", function(_, key) table.insert(seen, key) end)
        local other = CreateFrame("Frame", nil, UIParent)
        other:SetFrameStrata("LOW")
        other:EnableKeyboard(true)
        other:SetScript("OnKeyDown", function(_, key) table.insert(leaked, key) end)
        "#,
    )
    .unwrap();
    for key in ["ENTER", "ESCAPE", "TAB"] {
        for (handler, expected) in [
            ("function() end", key),
            ("function(self) self:ClearFocus() end", ""),
            ("function(self) self:Hide() end", ""),
        ] {
            env.exec(&format!(
                "seen = {{}}; box:Show(); box:SetFocus()
                for _, script in ipairs({{ 'OnEnterPressed', 'OnEscapePressed', 'OnTabPressed' }}) do
                    box:SetScript(script, {handler})
                end"
            ))
            .unwrap();
            env.send_key_press(key, None).unwrap();
            let seen: String = env.eval("return table.concat(seen, ',')").unwrap();
            assert_eq!(seen, expected, "{key} with {handler}");
        }
    }
    let leaked: i32 = env.eval("return #leaked").unwrap();
    assert_eq!(leaked, 0, "another frame must not get a key that was taken");
}

/// Clean-room answer 133: SHIFT, CTRL and ALT change nothing for ENTER, TAB and
/// ESCAPE in a focused EditBox.
#[test]
fn modifiers_change_nothing_for_a_focused_editbox() {
    let env = env();
    env.exec(
        r#"
        ran, seen, released = 0, {}, {}
        local button = CreateFrame("Button", "BoundButton", UIParent)
        button:RegisterForClicks("AnyDown", "AnyUp")
        button:SetScript("OnClick", function() ran = ran + 1 end)
        box = CreateFrame("EditBox", nil, UIParent)
        for _, script in ipairs({ "OnEnterPressed", "OnEscapePressed", "OnTabPressed" }) do
            box:SetScript(script, function()
                table.insert(seen, strjoin(":", script, tostring(IsShiftKeyDown()),
                    tostring(IsControlKeyDown()), tostring(IsAltKeyDown())))
            end)
        end
        box:SetScript("OnKeyUp", function(_, key) table.insert(released, key) end)
        "#,
    )
    .unwrap();
    for (prefix, held) in [
        ("SHIFT-", "true:false:false"),
        ("CTRL-", "false:true:false"),
        ("ALT-", "false:false:true"),
        ("CTRL-ALT-SHIFT-", "true:true:true"),
    ] {
        for (key, script) in [
            ("ENTER", "OnEnterPressed"),
            ("ESCAPE", "OnEscapePressed"),
            ("TAB", "OnTabPressed"),
        ] {
            let combination = format!("{prefix}{key}");
            env.exec(&format!(
                "SetBindingClick('{combination}', 'BoundButton'); \
                 ran, seen, released = 0, {{}}, {{}}; box:SetFocus()"
            ))
            .unwrap();
            env.send_key_press(&combination, None).unwrap();
            let outcome: (i32, String, String, bool) = env
                .eval(
                    "return ran, table.concat(seen, ','), table.concat(released, ','), \
                     IsModifierKeyDown()",
                )
                .unwrap();
            let expected = (0, format!("{script}:{held}"), key.to_string(), false);
            assert_eq!(outcome, expected, "{combination}");

            env.exec("box:ClearFocus(); ran = 0").unwrap();
            env.send_key_press(&combination, None).unwrap();
            let ran: i32 = env.eval("return ran").unwrap();
            assert_eq!(ran, 2, "{combination} without focus runs its binding");
        }
    }
}

#[test]
fn an_error_of_a_table_binding_function_is_reported() {
    let env = env();
    env.exec(
        r#"
        Quit = function() error("binding function failed") end
        SetBinding("F9", "QUIT")
        "#,
    )
    .unwrap();

    env.send_key_press("F9", None).unwrap();

    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors
            .iter()
            .any(|error| error.contains("binding function failed")),
        "{errors:?}"
    );
}
