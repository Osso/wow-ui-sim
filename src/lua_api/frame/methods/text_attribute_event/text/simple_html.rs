use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_api::simple_html::document::parse_document;
use crate::lua_api::simple_html::{SimpleHtmlData, TextStyle};
use crate::widget::WidgetType;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::collections::HashMap;

#[derive(Clone)]
struct SimpleHtmlTextDataSnapshot {
    hyperlink_format: String,
    hyperlinks_enabled: bool,
    text_styles: HashMap<&'static str, TextStyle>,
}

pub(in crate::lua_api::frame::methods) fn is_simple_html_frame(state: &LuaState, id: u64) -> bool {
    borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets
                .get(id)
                .map(|frame| frame.widget_type == WidgetType::SimpleHTML)
        })
        .unwrap_or(false)
}

pub(super) fn with_simple_html_data_mut<R>(
    state: &mut LuaState,
    id: u64,
    f: impl FnOnce(&mut SimpleHtmlData) -> R,
) -> Option<R> {
    if !is_simple_html_frame(state, id) {
        return None;
    }
    let mut sim = borrow_state_mut(state).ok()?;
    let frame = sim.widgets.get_mut_visual(id)?;
    let data = frame.simple_html.get_or_insert_with(Default::default);
    Some(f(data))
}

pub(super) fn measure_document_height(state: &LuaState, id: u64) -> f32 {
    let fonts = state
        .app_data::<crate::lua_api::env::WowLuaAppData>()
        .and_then(|app| app.font_system.clone());
    let sim = borrow_state(state).expect("SimpleHTML measurement requires simulator state");
    let Some(frame) = sim.widgets.get(id) else {
        return 0.0;
    };
    let scale = frame.effective_scale.max(f32::EPSILON);
    let width = super::resolved_frame_width(state, id) / scale;
    let px_per_unit = sim.px_per_unit() * scale;
    if let Some(fonts) = fonts {
        return crate::lua_api::simple_html::layout::layout_document(
            frame,
            width,
            &mut fonts.borrow_mut(),
            px_per_unit,
        )
        .height;
    }
    // Headless API environments have no installed GUI font context; shape with
    // the same font engine using its system font database, without CASC I/O.
    let mut fonts = crate::render::font::WowFontSystem::new_without_casc();
    crate::lua_api::simple_html::layout::layout_document(frame, width, &mut fonts, px_per_unit)
        .height
}

pub(super) fn build_simple_html_text_data(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
) -> Val {
    let Some(snapshot) = capture_simple_html_text_data(state, id) else {
        return Val::Nil;
    };

    build_simple_html_text_data_table(state, &snapshot, text)
}

fn build_simple_html_text_data_table(
    state: &mut LuaState,
    snapshot: &SimpleHtmlTextDataSnapshot,
    text: Option<String>,
) -> Val {
    let table = create_table(state);
    write_simple_html_text_data_fields(state, table, snapshot, text.as_deref());
    write_simple_html_content_nodes(state, table, snapshot, text.as_deref().unwrap_or_default());
    let styles = build_simple_html_text_styles_table(state, &snapshot.text_styles);
    table_set(state, table, "textStyles", styles);
    table
}

fn capture_simple_html_text_data(
    state: &mut LuaState,
    id: u64,
) -> Option<SimpleHtmlTextDataSnapshot> {
    let hyperlinks_enabled = borrow_state(state)
        .ok()?
        .widgets
        .get(id)?
        .hyperlinks_enabled;
    with_simple_html_data_mut(state, id, |data| SimpleHtmlTextDataSnapshot {
        hyperlink_format: data.hyperlink_format.clone(),
        hyperlinks_enabled,
        text_styles: data.text_styles.clone(),
    })
}

fn write_simple_html_text_data_fields(
    state: &mut LuaState,
    table: Val,
    snapshot: &SimpleHtmlTextDataSnapshot,
    text: Option<&str>,
) {
    let hyperlink_format = create_string(state, &snapshot.hyperlink_format);
    table_set(state, table, "hyperlinkFormat", hyperlink_format);
    table_set(
        state,
        table,
        "hyperlinksEnabled",
        Val::Bool(snapshot.hyperlinks_enabled),
    );
    if let Some(text) = text {
        let text_value = create_string(state, text);
        table_set(state, table, "text", text_value);
    }
}

fn write_simple_html_content_nodes(
    state: &mut LuaState,
    table: Val,
    snapshot: &SimpleHtmlTextDataSnapshot,
    text: &str,
) {
    let Val::Table(table_ref) = table else {
        return;
    };
    for (index, block) in parse_document(text, &snapshot.hyperlink_format)
        .into_iter()
        .enumerate()
    {
        let node = create_table(state);
        let text_value = create_string(state, &block.text);
        let type_value = create_string(state, &block.role.to_ascii_uppercase());
        let alignment = block.align.unwrap_or_else(|| {
            let style = snapshot.text_styles.get(block.role.as_str());
            style.map_or_else(|| TextStyle::default().justify_h, |style| style.justify_h)
        });
        let align_value = create_string(state, alignment.as_h_str());
        table_set(state, node, "text", text_value);
        table_set(state, node, "type", type_value);
        table_set(state, node, "align", align_value);
        table_set_num(state, table_ref, (index + 1) as f64, node);
    }
}

fn build_simple_html_text_styles_table(
    state: &mut LuaState,
    text_styles: &HashMap<&'static str, TextStyle>,
) -> Val {
    let styles = create_table(state);
    for (text_type, style) in text_styles {
        let style_table = build_simple_html_style_table(state, style);
        table_set(state, styles, text_type, style_table);
    }
    styles
}

fn build_simple_html_style_table(state: &mut LuaState, style: &TextStyle) -> Val {
    let style_table = create_table(state);
    let font_value = style
        .font
        .as_ref()
        .map(|font| create_string(state, font))
        .unwrap_or(Val::Nil);
    table_set(state, style_table, "font", font_value);
    table_set(
        state,
        style_table,
        "fontSize",
        Val::Num(style.font_size as f64),
    );
    style_table
}
