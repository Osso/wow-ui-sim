use super::*;

/// The simulator must not move the two chat buttons: `FloatingChatFrameTemplate`
/// anchors them on every client that loads it.
#[test]
fn chat_buttons_keep_their_vendor_anchors() {
    // ScrollToBottomButton offset: Classic/FloatingChatFrame.xml:534 has x=0;
    // Mainline/FloatingChatFrame.xml (Retail :514, PTR :528, Forever :526) has x=-2.
    let scroll_to_bottom_x = if CLASSIC_CHAT { 0 } else { -2 };
    let env = setup_env();

    let anchors: String = env
        .eval(
            r#"
            local out = {}
            for _, button in ipairs({ ChatFrame1.ResizeButton, ChatFrame1.ScrollToBottomButton }) do
                assert(button:GetNumPoints() == 1, "one anchor")
                local point, relative, relativePoint, x, y = button:GetPoint(1)
                table.insert(out, string.format("%s>%s:%s(%d,%d)", point, relative:GetName(), relativePoint, x, y))
            end
            return table.concat(out, " ")
            "#,
        )
        .expect("read the chat button anchors");

    assert_eq!(
        anchors,
        format!(
            "BOTTOMRIGHT>ChatFrame1Background:BOTTOMRIGHT(0,0) \
             BOTTOMRIGHT>ChatFrame1ResizeButton:TOPRIGHT({scroll_to_bottom_x},-2)"
        )
    );
}
