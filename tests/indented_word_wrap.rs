//! `SetIndentedWordWrap`: every line after the first starts 15 screen pixels in
//! and wraps that much narrower (docs/specs/fontstring-spacing.md).

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

/// Line counts and heights of an indented and a plain FontString 10 units wider
/// than `MMMM MMMM`, under a parent of `scale`.
const MEASURE: &str = r#"
    local scale = ...
    if not IndentParent then
        IndentParent = CreateFrame("Frame", nil, UIParent)
        local function fontString(indented, text, width)
            local fs = IndentParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetIndentedWordWrap(indented)
            if width then fs:SetWidth(width) end
            fs:SetText(text)
            return fs
        end
        local width = fontString(false, "MMMM MMMM"):GetStringWidth() + 10
        IndentPlain = fontString(false, "MMMM\nMMMM MMMM", width)
        IndentFlag = fontString(true, "MMMM\nMMMM MMMM", width)
    end
    IndentParent:SetScale(scale)
    return IndentPlain:GetNumLines(), IndentFlag:GetNumLines(),
        IndentFlag:GetStringHeight() - IndentPlain:GetStringHeight(),
        IndentFlag:GetHeight() - IndentPlain:GetHeight(),
        IndentFlag:GetStringWidth() - IndentPlain:GetStringWidth()
"#;

fn measure(env: &WowLuaEnv, scale: f64) -> (f64, f64, f64, f64, f64) {
    env.eval(&format!("return (function(...) {MEASURE} end)({scale})"))
        .unwrap()
}

#[test]
fn indented_wrap_narrows_later_lines_in_screen_pixels() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));

    // 15 units at scale 1: the last line no longer fits.
    let (plain, indented, height, auto_height, width) = measure(&env, 1.0);
    assert_eq!((plain, indented), (2.0, 3.0));
    assert!(height > 0.0, "{height}");
    assert!(
        (auto_height - height).abs() < 0.01,
        "{auto_height} {height}"
    );
    assert!(width.abs() < 0.01, "{width}");

    // 7.5 units at scale 2: it fits again, and the auto height follows.
    let (plain, indented, height, auto_height, _) = measure(&env, 2.0);
    assert_eq!((plain, indented), (2.0, 2.0));
    assert!(height.abs() < 0.01, "{height}");
    assert!(auto_height.abs() < 0.01, "{auto_height}");
}

/// Glyph positions of stock chat, whose font object asks for the indent.
#[cfg(all(feature = "gui", feature = "client-retail"))]
fn chat_glyphs(env: &WowLuaEnv) -> Vec<[f32; 2]> {
    use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use wow_ui_sim::render::glyph::GlyphAtlas;
    use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

    let (mut fonts, mut atlas) = (WowFontSystem::new_without_casc(), GlyphAtlas::new());
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let buckets = state.get_strata_buckets().expect("render buckets").clone();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .root_name(Some("ChatFrame1"))
            .text_ctx(Some((&mut fonts, &mut atlas))),
    );
    batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.position)
        .collect()
}

#[cfg(all(feature = "gui", feature = "client-retail"))]
prefork_full_ui_case! {
fn stock_chat_indents_the_second_line_of_a_message(env: &WowLuaEnv) {
    env.set_screen_size(1024.0, 768.0);
    env.exec(
        r#"
        ChatFrame1:AddMessage("MMMM\nMMMM", 1, 1, 1)
        ChatFrame1:RefreshDisplay()
        IndentLine = ChatFrame1.visibleLines[1]
        assert(IndentLine:GetText() == "MMMM\nMMMM", IndentLine:GetText())
        assert(IndentLine:GetIndentedWordWrap(), "stock chat sets the flag")
        "#,
    )
    .unwrap();
    let indented = chat_glyphs(env);
    env.exec("IndentLine:SetIndentedWordWrap(false)").unwrap();
    let plain = chat_glyphs(env);

    assert_eq!(indented.len(), plain.len());
    let moved: Vec<f32> = indented
        .iter()
        .zip(&plain)
        .filter(|(with, without)| with != without)
        .map(|(with, without)| with[0] - without[0])
        .collect();
    assert!(!moved.is_empty(), "the second line moves");
    assert!(moved.iter().all(|shift| (shift - 15.0).abs() < 0.01), "{moved:?}");
}
}
