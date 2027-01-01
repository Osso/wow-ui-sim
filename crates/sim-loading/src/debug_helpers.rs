use crate::widget::WidgetType;

const BUTTON_TEXT_CHILD_KEYS: [&str; 3] = ["Text", "text", "ButtonText"];

pub fn log_game_menu_frame(gmf: &crate::widget::Frame) {
    eprintln!(
        "  vis={} strata={:?} lvl={} {}x{} children={}",
        gmf.visible,
        gmf.frame_strata,
        gmf.frame_level,
        gmf.width,
        gmf.height,
        gmf.children.len()
    );
}

pub fn log_game_menu_child(state: &crate::widget::WidgetRegistry, i: usize, cid: u64) {
    let Some(c) = state.get(cid) else {
        return;
    };
    let nm = c.name.as_deref().unwrap_or("(anon)");
    eprintln!(
        "  [{i}] {cid} {nm} [{:?}] {}x{} strata={:?} lvl={} vis={} text={:?}",
        c.widget_type, c.width, c.height, c.frame_strata, c.frame_level, c.visible, c.text
    );
    if c.widget_type == WidgetType::Button {
        log_game_menu_button(state, c);
    }
}

fn log_game_menu_button(state: &crate::widget::WidgetRegistry, button: &crate::widget::Frame) {
    eprintln!(
        "      font={:?} fsz={} color={:?}",
        button.font, button.font_size, button.text_color
    );
    if let Some(tid) = BUTTON_TEXT_CHILD_KEYS
        .iter()
        .find_map(|key| button.children_keys.get(*key).copied())
        && let Some(tf) = state.get(tid)
    {
        eprintln!(
            "      TextFS {tid}: text={:?} {}x{} vis={} strata={:?} lvl={} draw={:?} anch={}",
            tf.text,
            tf.width,
            tf.height,
            tf.visible,
            tf.frame_strata,
            tf.frame_level,
            tf.draw_layer,
            tf.anchors.len()
        );
    }
}
