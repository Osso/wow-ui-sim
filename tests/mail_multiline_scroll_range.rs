#![cfg(any(feature = "client-wowforever", feature = "client-retail"))]

#[test]
fn original_send_mail_scrolls_to_the_end_of_two_drafts() {
    let env = crate::common::new_headless_cursor_env();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(MAIL_BODY).unwrap();
}

const MAIL_BODY: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.OpenMailbox()
    MailFrameTab2:Click('LeftButton')
    local editor = SendMailBodyEditBox
    local scroll = SendMailScrollFrame
    assert(editor:IsVisible() and scroll:IsVisible())
    assert(editor:IsMultiLine(), 'the original XML declares a multiline editor')
    editor:SetFocus()
    local priorRange = scroll:GetVerticalScrollRange()
    for _, count in ipairs({24, 32}) do
        local lines = {}
        for i = 1, count do lines[i] = ('Draft line %02d'):format(i) end
        local draft = table.concat(lines, '\n')
        editor:SetText(draft)
        editor:SetCursorPosition(#draft)
        A_Admin.AdvanceTime(0.1)
        A_Admin.AdvanceTime(0.1)
        local range = scroll:GetVerticalScrollRange()
        assert(range > priorRange, ('%d lines: scroll range did not grow'):format(count))
        assert(editor:GetCursorPosition() == #draft, 'cursor is not at the end of the draft')
        local caretBottom = -editor.cursorOffset + editor.cursorHeight
        local viewportBottom = scroll:GetVerticalScroll() + scroll:GetHeight()
        assert(caretBottom <= viewportBottom + 1, ('%d lines: caret %s below viewport %s'):format(count, caretBottom, viewportBottom))
        priorRange = range
    end
    editor:SetText('Small draft')
    A_Admin.AdvanceTime(0.1)
    A_Admin.AdvanceTime(0.1)
    assert(scroll:GetVerticalScrollRange() < priorRange, 'shorter draft kept stale extent')
"#;
