use super::*;

struct ChatScrollbarSurface {
    chat_x: f64,
    chat_w: f64,
    scroll_x: f64,
    scroll_w: f64,
    edit_w: f64,
    points: String,
}

prefork_full_ui_case! {
fn chat_scrollbar_stays_attached_to_chat_frame_right_edge(env: &WowLuaEnv) {

        if CLASSIC_CHAT {
            // Classic/FloatingChatFrame.xml:552-563 comments the ScrollBar slider out.
            let absent: bool = env.eval("return ChatFrame1.ScrollBar == nil").unwrap();
            assert!(absent, "Classic chat frames have no ScrollBar");
        }
        let layout = chat_layout_debug(&env);
        let surface = read_chat_scrollbar_surface(&env);

        assert_chat_scrollbar_surface(surface, &layout);

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn chat_scrollbar_stays_attached_to_chat_frame_right_edge() {
    let env = setup_env();
    // The Classic button column is a layout frame: its height comes from the first update.
    wow_ui_sim::startup::run_extra_update_ticks(&env, 1);
    chat_scrollbar_stays_attached_to_chat_frame_right_edge::run(&env);
}

fn read_chat_scrollbar_surface(env: &WowLuaEnv) -> ChatScrollbarSurface {
    let (chat_x, _chat_y, chat_w, _chat_h): (f64, f64, f64, f64) = env
        .eval("local x, y, w, h = ChatFrame1:GetRect(); return x, y, w, h")
        .expect("ChatFrame1:GetRect failed");
    let (scroll_x, _scroll_y, scroll_w, _scroll_h): (f64, f64, f64, f64) = env
        .eval(&scroll_controls_chunk(
            "local x, y, w, h = controls:GetRect(); return x, y, w, h",
        ))
        .expect("ChatFrame1.ScrollBar:GetRect failed");
    let (_edit_x, _edit_y, edit_w, _edit_h): (f64, f64, f64, f64) = env
        .eval("local x, y, w, h = ChatFrame1EditBox:GetRect(); return x, y, w, h")
        .expect("ChatFrame1EditBox:GetRect failed");

    ChatScrollbarSurface {
        chat_x,
        chat_w,
        scroll_x,
        scroll_w,
        edit_w,
        points: read_chat_scrollbar_points(env),
    }
}

fn scroll_controls_chunk(code: &str) -> String {
    let controls = if cfg!(feature = "client-wrath") || CLASSIC_CHAT {
        "ChatFrame1.buttonFrame"
    } else {
        "ChatFrame1.ScrollBar"
    };
    format!("local controls = {controls}\n{code}")
}

fn read_chat_scrollbar_points(env: &WowLuaEnv) -> String {
    env.eval(&scroll_controls_chunk(
        r#"
            local out = {}
            for i = 1, controls:GetNumPoints() do
                local point, rel, relPoint, x, y = controls:GetPoint(i)
                local relName = rel and rel:GetName() or "$parent"
                table.insert(out, string.format("%s->%s:%s(%.0f,%.0f)", point, relName, relPoint, x, y))
            end
            table.sort(out)
            return table.concat(out, " | ")
        "#,
    ))
    .expect("native scrolling controls:GetPoint failed")
}

fn assert_chat_scrollbar_surface(surface: ChatScrollbarSurface, layout: &str) {
    if cfg!(feature = "client-wrath") {
        assert!(
            (surface.scroll_x + surface.scroll_w - (surface.chat_x - 4.0)).abs() < 0.75,
            "native scroll buttons must attach to left edge: {layout}"
        );
        assert_eq!(surface.scroll_w, 29.0);
        assert_editbox_width_sane(&surface, layout);
        return;
    }
    if CLASSIC_CHAT {
        assert_classic_button_column(&surface, layout);
        return;
    }
    let chat_right = surface.chat_x + surface.chat_w;
    assert_scrollbar_near_chat_right_edge(&surface, chat_right, layout);
    assert_scrollbar_width_sane(&surface, layout);
    assert_editbox_width_sane(&surface, layout);
    assert_scrollbar_dropped_track_anchors(&surface, layout);
}

/// Classic scrolls with the button column left of the frame.
fn assert_classic_button_column(surface: &ChatScrollbarSurface, layout: &str) {
    // Classic/FloatingChatFrame.lua:1232: 3 left of the background, which starts 2 left
    // of the chat frame.
    assert!(
        (surface.scroll_x + surface.scroll_w - (surface.chat_x - 5.0)).abs() < 0.75,
        "button column must attach to the left edge: {}\n{layout}",
        surface.points
    );
    // Classic/FloatingChatFrame.xml:454.
    assert_eq!(surface.scroll_w, 29.0);
    // XML:567-569: the edit box is 5 wider than the chat frame on each side.
    assert!(
        (surface.edit_w - (surface.chat_w + 10.0)).abs() < 0.75,
        "ChatFrame1EditBox width {} for chat width {}\n{layout}",
        surface.edit_w,
        surface.chat_w
    );
}

fn assert_scrollbar_near_chat_right_edge(
    surface: &ChatScrollbarSurface,
    chat_right: f64,
    layout: &str,
) {
    assert!(
        (surface.scroll_x - chat_right).abs() <= 30.0,
        "ChatFrame1.ScrollBar should stay near ChatFrame1 right edge. chat=({:.0}, w={:.0}) scroll=({:.0}, w={:.0}) anchors={}\n{}",
        surface.chat_x,
        surface.chat_w,
        surface.scroll_x,
        surface.scroll_w,
        surface.points,
        layout
    );
}

fn assert_scrollbar_width_sane(surface: &ChatScrollbarSurface, layout: &str) {
    assert!(
        (4.0..=32.0).contains(&surface.scroll_w),
        "ChatFrame1.ScrollBar width should stay sane, got {}. anchors={}\n{}",
        surface.scroll_w,
        surface.points,
        layout
    );
}

fn assert_editbox_width_sane(surface: &ChatScrollbarSurface, layout: &str) {
    assert!(
        (350.0..=600.0).contains(&surface.edit_w),
        "ChatFrame1EditBox width should stay sane, got {}. scrollbar anchors={}\n{}",
        surface.edit_w,
        surface.points,
        layout
    );
}

fn assert_scrollbar_dropped_track_anchors(surface: &ChatScrollbarSurface, layout: &str) {
    assert!(
        !surface.points.contains("TOP->$parent:TOP")
            && !surface.points.contains("BOTTOM->$parent:BOTTOM"),
        "ChatFrame1.ScrollBar should not keep inner Track anchors after startup: {}\n{}",
        surface.points,
        layout
    );
}
