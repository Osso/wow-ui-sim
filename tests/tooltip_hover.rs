//! Full-environment tooltip tests requiring Blizzard addon loading.
//!
//! Tests that need the micro menu, OnEnter scripts, or the render pipeline
//! live here. Basic tooltip API tests stay in tooltip.rs.

mod tooltip_full_env_helpers;
mod tooltip_hover_helpers;

use tooltip_full_env_helpers::setup_full_env;
use tooltip_hover_helpers::{open_character_panel, refresh_buff_frame};
#[cfg(not(feature = "client-wrath"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn equipment_hover_env() -> WowLuaEnv {
    let env = setup_full_env();
    env.exec("A_Admin.EquipItem(1, 12640); A_Admin.EquipItem(2, 18404)")
        .unwrap();
    open_character_panel(&env);
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_equipment_tooltip_records_hovered_item_location() {
    let env = equipment_hover_env();
    for (button, slot) in [("CharacterHeadSlot", 1), ("CharacterNeckSlot", 2)] {
        env.exec(&format!("PaperDollItemSlotButton_OnEnter({button})"))
            .unwrap();
        let sim = env.state().borrow();
        let location = sim.cursor_storage.hovered_item.as_ref();
        assert_eq!(
            location.and_then(|item| item.equipment_slot_index),
            Some(slot)
        );
        assert!(sim.cursor_item.is_none(), "hover must not pick up the item");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_equipment_tooltip_leave_clears_hovered_location() {
    use wow_ui_sim::lua_api::state::ItemLocationData;
    let env = equipment_hover_env();
    for (button, slot) in [("CharacterHeadSlot", 1), ("CharacterNeckSlot", 2)] {
        env.state().borrow_mut().cursor_storage.hovered_item = Some(ItemLocationData {
            equipment_slot_index: Some(slot),
            ..Default::default()
        });
        env.exec(&format!("PaperDollItemSlotButton_OnLeave({button})"))
            .unwrap();
        assert!(
            env.state().borrow().cursor_storage.hovered_item.is_none(),
            "leaving {button} must clear its reported location"
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_trade_tooltip_toggles_trade_item_hover() {
    let env = setup_full_env();
    env.exec("InitiateTrade('Jaina'); A_Admin.FireEvent('TRADE_SHOW')")
        .unwrap();
    for (button, script, expected) in [
        ("TradeRecipientItem1ItemButton", "OnEnter", true),
        ("TradeRecipientItem2ItemButton", "OnLeave", false),
    ] {
        env.state().borrow_mut().cursor_storage.hovering_trade_item = !expected;
        env.exec(&format!("{button}:GetScript('{script}')({button})"))
            .unwrap();
        assert_eq!(
            env.state().borrow().cursor_storage.hovering_trade_item,
            expected,
            "original recipient {script} must update the hovered trade state"
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_tooltip_process_info_rejects_empty_or_ownerless_show() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { leftText = "Previous content" },
        } } }))
        assert(GameTooltip:IsShown())
        local width, height = GameTooltip:GetSize()
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {} } }))
        assert(not GameTooltip:IsShown(), "empty ProcessInfo must hide the tooltip")
        assert(GameTooltip:GetOwner() == nil, "rejected Show must release its owner")
        assert(GameTooltip:GetWidth() == width and GameTooltip:GetHeight() == height,
            "rejected Show must retain the previous dimensions")

        GameTooltip:SetAllowShowWithNoLines(true)
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { leftText = "Ownerless content" },
        } } }))
        assert(not GameTooltip:IsShown(), "allow-empty does not permit ownerless Show")
        assert(GameTooltip:NumLines() == 0, "ownerless Show must clear pending lines")

        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetAllowShowWithNoLines(true)
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {} } }))
        -- InternalProcessInfo (TooltipDataHandler.lua) calls ClearLines, and ClearLines sets the
        -- permission back to false: clean room answer 343, VERIFIED on Forever.
        assert(not GameTooltip:IsShown(), "ClearLines of ProcessInfo ends the permission")

        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetAllowShowWithNoLines(true)
        GameTooltip:Show()
        assert(GameTooltip:IsShown(), "owned allow-empty Show must show")
        assert(GameTooltip:GetOwner() == UIParent)
        assert(math.abs(GameTooltip:GetWidth() - 20.48) < 0.01)
        assert(math.abs(GameTooltip:GetHeight() - 20.48) < 0.01)
        "#,
    )
    .expect("WM63 L4 rejected Show must use Hide, not resize empty content");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_backpack_tooltip_append_text_updates_pooled_title() {
    let env = setup_full_env();
    // Match the non-rendering CLI's font configuration.
    let fonts = wow_ui_sim::font::WowFontSystem::new_without_casc();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    // Retail uses the Mainline TOC; pinned PTR uses the unified TOC and Shared Lua.
    let toc = wow_ui_sim::loader::find_toc_file(&addons.join("Blizzard_MainMenuBarBagButtons"))
        .expect("profile-selected original bag-button TOC");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(BACKPACK_TITLE_PROBE)
        .expect("original backpack OnEnter must publish the appended title to its FontString");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const BACKPACK_TITLE_PROBE: &str = r#"
        assert(not KeybindFrames_InQuickKeybindMode())
        for _, binding in ipairs({ "CTRL-F8", "ALT-F9" }) do
            GameTooltip:Hide()
            assert(SetBinding(binding, "TOGGLEBACKPACK"))
            MainMenuBarBackpackButton:OnEnterInternal()
            local key = GetBindingText(GetBindingKey("TOGGLEBACKPACK"))
            local title = BACKPACK_TOOLTIP .. NORMAL_FONT_COLOR:WrapTextInColorCode(" (" .. key .. ")")
            assert(GameTooltip:IsShown())
            assert(GameTooltip:NumLines() == 2)
            local titleLine = GameTooltip:GetLeftLine(1)
            assert(titleLine:GetText() == title,
                "backpack title FontString lost the appended binding")
            local actual, expected = GameTooltip:GetWidth(), titleLine:GetStringWidth() + 20.48
            assert(actual + 0.01 >= expected,
                ("backpack title geometry: %.2f < %.2f"):format(actual, expected))
            assert(GameTooltip:GetLeftLine(2):GetText() == NUM_FREE_SLOTS:format(MainMenuBarBackpackButton.freeSlots or 0):gsub('|4(.-):(.-);', MainMenuBarBackpackButton.freeSlots == 1 and '%1' or '%2'))
            assert(SetBinding(binding))
        end
        "#;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_tooltip_append_text_uses_first_pooled_left_line_synchronously() {
    let env = setup_full_env();
    env.exec(
        r##"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { leftText = "Title" }, { leftText = "Footer" },
        } } }))
        local title = GameTooltip:GetLeftLine(1)
        title:SetText("Edited title")
        local oldWidth = GameTooltip:GetWidth()
        local suffix = string.rep("W", 30)
        GameTooltip:AppendText(suffix)
        assert(title:GetText() == "Edited title" .. suffix,
            "AppendText must update the first pooled left FontString")
        assert(GameTooltip:GetWidth() > oldWidth + 100,
            "AppendText must size the updated title before returning")
        assert(GameTooltip:GetLeftLine(1):GetText() == "Edited title" .. suffix,
            "AppendText must retain the edited title in stored line state")
        assert(GameTooltip:GetLeftLine(2):GetText() == "Footer",
            "AppendText must not select the last row")
        assert(GameTooltip:NumLines() == 2)

        title:SetText(string.rep("A", 250))
        GameTooltip:AppendText("123456789")
        assert(title:GetText() == string.rep("A", 250) .. "12345", "255-byte payload cap")
        title:SetText(string.rep("A", 254))
        GameTooltip:AppendText("é")
        assert(title:GetText() == string.rep("A", 254), "UTF-8 boundary emulation must not split a character")
        title:SetText("Before" .. string.char(0) .. "After")
        GameTooltip:AppendText("Suffix" .. string.char(0) .. "Ignored")
        assert(title:GetText() == "BeforeSuffix", "native text concatenation stops at NUL")
        title:SetText("Number")
        assert(select("#", GameTooltip:AppendText(17)) == 0)
        assert(title:GetText() == "Number17")

        GameTooltip:ClearLines()
        assert(select("#", GameTooltip:AppendText("No row")) == 0)
        assert(GameTooltip:NumLines() == 0)
        "##,
    )
    .expect("WM95 first-row pooled text, byte cap and synchronous layout");
    for invalid in ["nil", "false", "{}"] {
        assert!(
            env.exec(&format!("GameTooltip:AppendText({invalid})"))
                .is_err(),
            "empty tooltip must still reject AppendText({invalid})"
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_default_tooltip_anchor_rejects_non_table_owner_without_clearing() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip_SetDefaultAnchor(GameTooltip, UIParent)
        GameTooltip_AddNormalLine(GameTooltip, "Retained title")
        GameTooltip:Show()
        "#,
    )
    .unwrap();
    for invalid in ["nil", "false"] {
        let result = env.exec(&format!(
            "GameTooltip_SetDefaultAnchor(GameTooltip, {invalid})"
        ));
        assert!(result.is_err(), "WM95 rejects non-table owner {invalid}");
        assert!(result.unwrap_err().to_string().contains("SetOwner(region)"));
        env.exec(
            r#"
            assert(GameTooltip:GetOwner() == UIParent)
            assert(GameTooltip:IsShown())
            assert(GameTooltip:NumLines() == 1)
            assert(GameTooltip:GetLeftLine(1):GetText() == "Retained title")
            "#,
        )
        .expect("invalid owner must not clear or replace the existing tooltip");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn customization_tooltip_places_first_text_at_native_padding_anchor() {
    use iced::{Point, Rectangle, Size};
    use sim_gui::iced_app::tooltip::{TooltipRender, build_tooltip_quads, collect_tooltip_data};
    use sim_gui::render::glyph::emit_text_quads;
    use sim_gui::render::{GlyphAtlas, QuadBatch, WowFontSystem};
    use wow_ui_sim::widget::{TextJustify, TextOutline};

    let env = setup_full_env();
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &addons.join("Blizzard_CustomizationUI/Blizzard_CustomizationUI.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        local region = CreateFrame("Frame", nil, UIParent, "CustomizationFrameWithTooltipTemplate")
        region.tooltipAnchor = "ANCHOR_NONE"
        region.tooltipPadding = 5
        region:AddTooltipLine("Anchor")
        region:AddTooltipLine("Anchor")
        region:OnEnter()
        CustomizationNoHeaderTooltip:SetPadding(3, 5, 7, 11)
        local line = CustomizationNoHeaderTooltip:GetLeftLine(1)
        assert(line:GetNumPoints() == 2, "first left line must have two anchor points")
        local point, relative, relativePoint, x, y = line:GetPoint(1)
        assert(point == "TOP" and relative == CustomizationNoHeaderTooltip and relativePoint == "TOP" and x == 0 and y == -21, "first left vertical anchor")
        point, relative, relativePoint, x, y = line:GetPoint(2)
        assert(point == "LEFT" and relative == CustomizationNoHeaderTooltip and relativePoint == "LEFT" and x == 17 and y == 0, "first left horizontal anchor")
        line:SetPoint("TOP", CustomizationNoHeaderTooltip, "TOP", 0, -55)
        CustomizationNoHeaderTooltip:Show()
        local _, _, _, _, retainedY = line:GetPoint(1)
        assert(retainedY == -55, "repeated Show must retain the anchored left prefix")
        CustomizationNoHeaderTooltip:SetPadding(3, 5, 7, 11)
        local _, _, _, _, resetY = line:GetPoint(1)
        assert(resetY == -21, "SetPadding must invalidate and restore native anchors")
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name("CustomizationNoHeaderTooltip")
        .unwrap();
    let data = collect_tooltip_data(&state);
    let frame = state.widgets.get(id).unwrap();
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut actual = QuadBatch::new();
    let bounds = Rectangle::new(
        Point::new(100.0, 200.0),
        Size::new(frame.width, frame.height),
    );
    build_tooltip_quads(
        TooltipRender {
            batch: &mut actual,
            bounds,
            tooltip_data: Some(&data),
            id,
            eff_alpha: 1.0,
            eff_scale: 1.0,
            draw_background: false,
            has_backdrop: false,
        },
        &mut Some((&mut fonts, &mut glyphs)),
    );
    // WM63 L23:42-44: each line's height comes from its FontString measurement.
    let first_size = data[&id].lines[0].font_size;
    let second_size = data[&id].lines[1].font_size;
    let rule = glyphs.pixel_rule();
    let first_height = fonts.measure_text_height(
        "Anchor",
        &wow_ui_sim::tooltip_measure::tooltip_face(first_size, rule, glyphs.window_shape()),
        None,
        0.0,
    );
    let second_height = fonts.measure_text_height(
        "Anchor",
        &wow_ui_sim::tooltip_measure::tooltip_face(second_size, rule, glyphs.window_shape()),
        None,
        0.0,
    );
    let mut expected = QuadBatch::new();
    emit_text_quads(
        &mut expected,
        &mut fonts,
        &mut glyphs,
        sim_gui::render::glyph::StyledTextRequest {
            shape: sim_gui::render::glyph::TextLayoutCacheRequest {
                text: "Anchor",
                bounds: Rectangle::new(Point::new(117.0, 221.0), Size::new(200.0, first_height)),
                font_path: None,
                font_size: first_size,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                rule,
                indent: 0.0,
            },
            style: sim_gui::render::glyph::TextStyle {
                color: [1.0; 4],
                justify_h: TextJustify::Left,
                justify_v: TextJustify::Center,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
                alpha_gradient: None,
            },
            pre_stripped: None,
        },
        sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX,
    );
    assert!(!actual.vertices.is_empty() && !expected.vertices.is_empty());
    let actual_first = actual
        .vertices
        .iter()
        .find(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .expect("tooltip glyph")
        .position;
    let expected_first = expected.vertices[0].position;
    let actual_second = actual
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .nth(24)
        .expect("second line glyph")
        .position;
    let mut expected_second = QuadBatch::new();
    emit_text_quads(
        &mut expected_second,
        &mut fonts,
        &mut glyphs,
        sim_gui::render::glyph::StyledTextRequest {
            shape: sim_gui::render::glyph::TextLayoutCacheRequest {
                text: "Anchor",
                bounds: Rectangle::new(
                    Point::new(117.0, 221.0 + first_height + 2.0),
                    Size::new(200.0, second_height),
                ),
                font_path: None,
                font_size: second_size,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                rule,
                indent: 0.0,
            },
            style: sim_gui::render::glyph::TextStyle {
                color: [1.0; 4],
                justify_h: TextJustify::Left,
                justify_v: TextJustify::Center,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
                alpha_gradient: None,
            },
            pre_stripped: None,
        },
        sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX,
    );
    let expected_second = expected_second.vertices[0].position;
    assert!(
        (actual_second[0] - expected_second[0]).abs() < 0.01
            && (actual_second[1] - expected_second[1]).abs() < 0.01,
        "second glyph position {actual_second:?}, expected {expected_second:?}"
    );
    assert!(
        (actual_first[0] - expected_first[0]).abs() < 0.01
            && (actual_first[1] - expected_first[1]).abs() < 0.01,
        "first glyph position {actual_first:?}, expected {expected_first:?}"
    );
    drop(state);
    env.exec(
        r#"
        local line = CustomizationNoHeaderTooltip:GetLeftLine(1)
        line:SetPoint("TOP", CustomizationNoHeaderTooltip, "TOP", 0, -55)
        CustomizationNoHeaderTooltip:Show()
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let data = collect_tooltip_data(&state);
    let mut moved = QuadBatch::new();
    build_tooltip_quads(
        TooltipRender {
            batch: &mut moved,
            bounds,
            tooltip_data: Some(&data),
            id,
            eff_alpha: 1.0,
            eff_scale: 1.0,
            draw_background: false,
            has_backdrop: false,
        },
        &mut Some((&mut fonts, &mut glyphs)),
    );
    let moved_first = moved
        .vertices
        .iter()
        .find(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .expect("moved tooltip glyph")
        .position;
    assert!(
        (moved_first[1] - actual_first[1] - 34.0).abs() < 0.01,
        "render must follow retained first-line anchor: {moved_first:?} vs {actual_first:?}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_hidden_right_line_keeps_its_anchor_until_shown() {
    let env = setup_full_env();
    env.exec(r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "First", rightText = "Value" },
        } } }))
        local left, right = GameTooltip:GetLeftLine(1), GameTooltip:GetRightLine(1)
        assert(right:IsShown(), "right line starts shown")
        local bothWidth = GameTooltip:GetWidth()
        right:Hide()
        right:SetPoint("RIGHT", left, "LEFT", 123, 0)
        GameTooltip:Show()
        local _, _, _, x = right:GetPoint(1)
        assert(x == 123, "hidden right anchor must be retained")
        assert(GameTooltip:GetWidth() < bothWidth, "hidden right line must not contribute width")
        right:Show()
        GameTooltip:Show()
        local _, _, _, rebuilt = right:GetPoint(1)
        assert(math.abs(rebuilt - (GameTooltip:GetWidth() - 20.48)) < 0.01, "shown right anchor must be rebuilt")
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_affix_tooltip_title_fits_its_measured_row() {
    let env = crate::visible_ui_defects::retail_visible_ui_env(true);
    env.exec(
        r#"
        PVEFrame_ShowFrame('ChallengesFrame')
        local notice = ChallengesFrame.SeasonChangeNoticeFrame
        if notice:IsShown() then notice.Leave:Click() end
        TestAffix = ChallengesFrame.WeeklyInfo.Child.AffixesContainer.Affixes[1]
        assert(TestAffix:IsVisible())
    "#,
    )
    .unwrap();
    for (id, name) in [(9, "Tyrannical"), (10, "Fortified")] {
        env.exec(&format!(
            "TestAffix:SetUp({id}); TestAffix:OnEnter(); assert(GameTooltip:IsVisible())"
        ))
        .unwrap();
        assert_affix_title_geometry(&env, name);
    }
}

#[cfg(feature = "client-retail")]
fn assert_affix_title_geometry(env: &WowLuaEnv, title: &str) {
    use iced::{Point, Rectangle, Size};
    use sim_gui::iced_app::tooltip::collect_tooltip_data;
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let data = collect_tooltip_data(&state);
    assert_eq!(data[&id].lines[0].left_text, title);
    let scale = frame.effective_scale;
    let bounds = Rectangle::new(
        Point::ORIGIN,
        Size::new(frame.width * scale, frame.height * scale),
    );
    let batch = render_affix_tooltip(&data, id, bounds, scale);
    assert_title_glyph_extent(&batch, title, bounds.height);
}

#[cfg(feature = "client-retail")]
fn render_affix_tooltip(
    data: &std::collections::HashMap<u64, sim_gui::iced_app::tooltip::TooltipRenderData>,
    id: u64,
    bounds: iced::Rectangle,
    scale: f32,
) -> sim_gui::render::QuadBatch {
    use sim_gui::iced_app::tooltip::{TooltipRender, build_tooltip_quads};
    use sim_gui::render::{GlyphAtlas, QuadBatch, WowFontSystem};
    let mut batch = QuadBatch::new();
    build_tooltip_quads(
        TooltipRender {
            batch: &mut batch,
            bounds,
            tooltip_data: Some(data),
            id,
            eff_alpha: 1.0,
            eff_scale: scale,
            draw_background: true,
            has_backdrop: false,
        },
        &mut Some((&mut WowFontSystem::new(), &mut GlyphAtlas::new())),
    );
    batch
}

#[cfg(feature = "client-retail")]
fn assert_title_glyph_extent(batch: &sim_gui::render::QuadBatch, title: &str, height: f32) {
    let glyphs: Vec<_> = batch
        .vertices
        .iter()
        .filter(|v| v.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .collect();
    assert!(glyphs.len() >= title.chars().count() * 4);
    let title_vertices = &glyphs[..title.chars().count() * 4];
    // The letters of one line share pixel rows; a letter on a second line has none in common with
    // the first line. The font size is no limit: letters without hinting cover one row more.
    let (lowest_top, highest_bottom) = title_vertices
        .chunks(4)
        .map(|quad| (quad[0].position[1], quad[2].position[1]))
        .fold(
            (f32::NEG_INFINITY, f32::INFINITY),
            |(top, bottom), (y, end)| (top.max(y), bottom.min(end)),
        );
    assert!(
        lowest_top < highest_bottom,
        "title wrapped: {title}, {lowest_top}..{highest_bottom}"
    );
    assert!(
        glyphs.iter().all(|v| v.position[1] <= height),
        "glyph below tooltip: {title}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_hidden_right_line_emits_no_glyphs() {
    use iced::{Point, Rectangle, Size};
    use sim_gui::iced_app::tooltip::{TooltipRender, build_tooltip_quads, collect_tooltip_data};
    use sim_gui::render::{GlyphAtlas, QuadBatch, WowFontSystem};

    let env = setup_full_env();
    env.exec(r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Left", rightText = "Right", leftColor = CreateColor(1, 1, 1), rightColor = CreateColor(1, 0, 0) },
        } } }))
        GameTooltip:GetRightLine(1):Hide()
        GameTooltip:Show()
    "#).unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let data = collect_tooltip_data(&state);
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut batch = QuadBatch::new();
    build_tooltip_quads(
        TooltipRender {
            batch: &mut batch,
            bounds: Rectangle::new(
                Point::new(100.0, 200.0),
                Size::new(frame.width, frame.height),
            ),
            tooltip_data: Some(&data),
            id,
            eff_alpha: 1.0,
            eff_scale: 1.0,
            draw_background: false,
            has_backdrop: false,
        },
        &mut Some((&mut fonts, &mut glyphs)),
    );
    let glyphs: Vec<_> = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .collect();
    assert!(
        glyphs
            .iter()
            .any(|vertex| vertex.color == [1.0, 1.0, 1.0, 1.0]),
        "visible left glyphs must render"
    );
    assert!(
        !glyphs
            .iter()
            .any(|vertex| vertex.color == [1.0, 0.0, 0.0, 1.0]),
        "hidden right glyphs must not render"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn customization_hidden_first_row_is_not_rendered() {
    use iced::{Point, Rectangle, Size};
    use sim_gui::iced_app::tooltip::{TooltipRender, build_tooltip_quads, collect_tooltip_data};
    use sim_gui::render::{GlyphAtlas, QuadBatch, WowFontSystem};
    let env = setup_full_env();
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &addons.join("Blizzard_CustomizationUI/Blizzard_CustomizationUI.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        local region = CreateFrame("Frame", nil, UIParent, "CustomizationFrameWithTooltipTemplate")
        region.tooltipAnchor = "ANCHOR_NONE"
        region:AddTooltipLine("First")
        region:AddTooltipLine("Second")
        region:OnEnter()
    "#,
    )
    .unwrap();
    let count_glyph_vertices = || {
        let state = env.state().borrow();
        let id = state
            .widgets
            .get_id_by_name("CustomizationNoHeaderTooltip")
            .unwrap();
        let frame = state.widgets.get(id).unwrap();
        let data = collect_tooltip_data(&state);
        let mut fonts = WowFontSystem::new();
        let mut glyphs = GlyphAtlas::new();
        let mut batch = QuadBatch::new();
        build_tooltip_quads(
            TooltipRender {
                batch: &mut batch,
                bounds: Rectangle::new(
                    Point::new(100.0, 200.0),
                    Size::new(frame.width, frame.height),
                ),
                tooltip_data: Some(&data),
                id,
                eff_alpha: 1.0,
                eff_scale: 1.0,
                draw_background: false,
                has_backdrop: false,
            },
            &mut Some((&mut fonts, &mut glyphs)),
        );
        batch
            .vertices
            .iter()
            .filter(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
            .count()
    };
    let before = count_glyph_vertices();
    env.exec(
        "CustomizationNoHeaderTooltip:GetLeftLine(1):Hide(); CustomizationNoHeaderTooltip:Show()",
    )
    .unwrap();
    let after = count_glyph_vertices();
    assert!(
        after > 0 && after < before,
        "hidden first row must not emit glyphs: before {before}, after {after}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn customization_hidden_first_row_keeps_indexed_anchor_but_not_height() {
    let env = setup_full_env();
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &addons.join("Blizzard_CustomizationUI/Blizzard_CustomizationUI.toc"),
    )
    .unwrap();
    env.exec(r#"
        local region = CreateFrame("Frame", nil, UIParent, "CustomizationFrameWithTooltipTemplate")
        region.tooltipAnchor = "ANCHOR_NONE"
        region:AddTooltipLine("First")
        region:AddTooltipLine("Second")
        region:OnEnter()
        local tip = CustomizationNoHeaderTooltip
        local first, second = tip:GetLeftLine(1), tip:GetLeftLine(2)
        assert(first:IsShown() and second:IsShown(), "original consumer shows both rows")
        local oldHeight = tip:GetHeight()
        first:Hide()
        tip:SetCustomLineSpacing(6)
        tip:Show()
        assert(tip:GetHeight() < oldHeight, "hidden first row must not contribute height")
        local point, relative, relativePoint, x, y = second:GetPoint(1)
        assert(point == "TOP" and relative == first and relativePoint == "BOTTOM" and x == 0 and y == -6, "second row still anchors to hidden predecessor")
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_line_handler_only_adds_nonempty_rows() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:AddLineDataText({ leftText = "" })
        assert(GameTooltip:NumLines() == 0, "empty single line must not append")
        GameTooltip:AddLineDataText({ leftText = "", rightText = "" })
        assert(GameTooltip:NumLines() == 0, "empty double line must not append")
        GameTooltip:AddLineDataText({ leftText = " " })
        assert(GameTooltip:NumLines() == 1, "space is a nonempty line")
        GameTooltip:AddLineDataText({ leftText = "", rightText = "Right" })
        assert(GameTooltip:NumLines() == 2, "right-only line must append")
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn pixel_tooltip_face(size: f32) -> wow_ui_sim::render::font::TextFace<'static> {
    let rule = wow_ui_sim::render::font::LineRule::Pixel { px_per_unit: 1.0 };
    let window = wow_ui_sim::render::inline_markup::WindowShape::STANDARD;
    wow_ui_sim::tooltip_measure::tooltip_face(size, rule, window)
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_double_line_nonempty_right_disables_requested_wrap() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "First", rightText = "Value", wrapText = true },
        } } }))
    "#,
    )
    .unwrap();
    let width: f32 = env.eval("return GameTooltip:GetWidth()").unwrap();
    let mut font = wow_ui_sim::render::WowFontSystem::new();
    let face = pixel_tooltip_face(14.0);
    let expected = font.measure_text_width("First", &face)
        + font.measure_text_width("Value", &face)
        + 38.4
        + 20.48;
    assert!(
        (width - expected).abs() < 0.01,
        "nonempty right must disable wrapping: {width} vs {expected}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_double_line_reserves_native_column_gap() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "First", rightText = "Value" },
        } } }))
    "#,
    )
    .unwrap();
    let width: f32 = env.eval("return GameTooltip:GetWidth()").unwrap();
    let mut font = wow_ui_sim::render::WowFontSystem::new();
    let face = pixel_tooltip_face(14.0);
    let left = font.measure_text_width("First", &face);
    let right = font.measure_text_width("Value", &face);
    let expected = left + right + 38.4 + 20.48;
    assert!(
        (width - expected).abs() < 0.01,
        "width {width} must include native two-column reservation {expected}"
    );
    use iced::{Point, Rectangle, Size};
    use sim_gui::iced_app::tooltip::{TooltipRender, build_tooltip_quads, collect_tooltip_data};
    use sim_gui::render::glyph::emit_text_quads;
    use sim_gui::render::{GlyphAtlas, QuadBatch};
    use wow_ui_sim::widget::{TextJustify, TextOutline};
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let data = collect_tooltip_data(&state);
    let height = state.widgets.get(id).unwrap().height;
    let mut glyphs = GlyphAtlas::new();
    let mut actual = QuadBatch::new();
    build_tooltip_quads(
        TooltipRender {
            batch: &mut actual,
            bounds: Rectangle::new(Point::new(100.0, 200.0), Size::new(width, height)),
            tooltip_data: Some(&data),
            id,
            eff_alpha: 1.0,
            eff_scale: 1.0,
            draw_background: false,
            has_backdrop: false,
        },
        &mut Some((&mut font, &mut glyphs)),
    );
    let actual_right = actual
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .nth(20)
        .expect("right glyph")
        .position;
    let mut reference = QuadBatch::new();
    let right_edge = 110.0 + width - 20.48;
    let rule = glyphs.pixel_rule();
    emit_text_quads(
        &mut reference,
        &mut font,
        &mut glyphs,
        sim_gui::render::glyph::StyledTextRequest {
            shape: sim_gui::render::glyph::TextLayoutCacheRequest {
                text: "Value",
                bounds: Rectangle::new(
                    Point::new(right_edge - 200.0, 210.0),
                    Size::new(200.0, 14.0),
                ),
                font_path: None,
                font_size: 14.0,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                rule,
                indent: 0.0,
            },
            style: sim_gui::render::glyph::TextStyle {
                color: [1.0; 4],
                justify_h: TextJustify::Right,
                justify_v: TextJustify::Center,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
                alpha_gradient: None,
            },
            pre_stripped: None,
        },
        sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX,
    );
    let expected_right = reference.vertices[0].position;
    assert!(
        (actual_right[0] - expected_right[0]).abs() < 0.01
            && (actual_right[1] - expected_right[1]).abs() < 0.01,
        "right glyph position {actual_right:?}, expected {expected_right:?}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_line_handler_anchors_indexed_rows_and_right_column() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "First" },
            { type = 0, leftText = "Second", rightText = "Value" },
        } } }))
        local first = GameTooltip:GetLeftLine(1)
        local second = GameTooltip:GetLeftLine(2)
        local right = GameTooltip:GetRightLine(2)
        assert(second:GetNumPoints() == 2, "second left anchor count")
        local point, relative, relativePoint, x, y = second:GetPoint(1)
        assert(point == "TOP" and relative == first and relativePoint == "BOTTOM" and x == 0 and y == -2, "second left follows preceding index")
        point, relative, relativePoint, x, y = second:GetPoint(2)
        assert(point == "LEFT" and relative == GameTooltip and relativePoint == "LEFT" and x == 10 and y == 0, "second left horizontal anchor")
        assert(right:GetNumPoints() == 1, "right anchor count")
        point, relative, relativePoint, x, y = right:GetPoint(1)
        assert(point == "RIGHT" and relative == second and relativePoint == "LEFT" and math.abs(x - (GameTooltip:GetWidth() - 20.48)) < 0.01 and y == 0, "right anchor uses selected content width")
        GameTooltip:SetCustomLineSpacing(6)
        GameTooltip:Show()
        point, relative, relativePoint, x, y = second:GetPoint(1)
        assert(relative == first and y == -6, "spacing invalidates later left anchors")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn ringed_frame_tooltip_applies_native_outer_and_explicit_padding() {
    let env = setup_full_env();
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &addons.join("Blizzard_CustomizationUI/Blizzard_CustomizationUI.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        local region = CreateFrame("Frame", nil, UIParent, "CustomizationFrameWithTooltipTemplate")
        local PaddingTooltip = CustomizationNoHeaderTooltip
        region.tooltipAnchor = "ANCHOR_NONE"
        region.tooltipMinWidth = 300
        region.tooltipPadding = 3
        region:AddTooltipLine("x")
        region:OnEnter()
        local width, height = PaddingTooltip:GetWidth(), PaddingTooltip:GetHeight()
        assert(math.abs(width - 326.48) < 0.01, "native outer width padding: " .. width .. " sides: " .. tostring(PaddingTooltip:GetPadding()))
        PaddingTooltip:SetPadding(3, 5, 7, 11)
        assert(math.abs(PaddingTooltip:GetWidth() - 330.48) < 0.01, "explicit horizontal sides")
        assert(math.abs(PaddingTooltip:GetHeight() - height - 10) < 0.01, "explicit vertical sides")
        local right, bottom, left, top = PaddingTooltip:GetPadding()
        assert(right == 3 and bottom == 5 and left == 7 and top == 11, "padding side order")
        PaddingTooltip:SetPadding(2, 4)
        right, bottom, left, top = PaddingTooltip:GetPadding()
        assert(right == 2 and bottom == 4 and left == 7 and top == 11, "omitted sides persist")
        assert(math.abs(PaddingTooltip:GetWidth() - 329.48) < 0.01, "preserved left padding")
        assert(math.abs(PaddingTooltip:GetHeight() - height - 9) < 0.01, "preserved top padding")
        "#,
    )
    .unwrap();
}

retail_game_tooltip_data_fixture! {
#[test]
fn action_button_hover_preserves_spell_identity_for_tooltip_postcall() {
    let env = setup_full_env();
    let button_id = {
        let mut state = env.state().borrow_mut();
        state.action_bars.insert(5, 853);
        let id = state.widgets.get_id_by_name("ActionButton5").unwrap();
        state.hovered_frame = Some(id);
        id
    };
    env.exec(
        r#"
        ActionButton5.action = 5
        ActionButton5:Show()
        ClickedStylePostcall = { calls = 0 }
        TooltipDataProcessor.AddTooltipPostCall(Enum.TooltipDataType.Spell, function(tooltip)
            if tooltip:IsForbidden() or tooltip.GetSpell == nil then return end
            local name, spellId = tooltip:GetSpell()
            if spellId == nil or issecretvalue(spellId) then return end
            ClickedStylePostcall.calls = ClickedStylePostcall.calls + 1
            ClickedStylePostcall.id = spellId
            ClickedStylePostcall.name = name
            tooltip:AddLine("Bound to test key")
        end)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().lua_errors.clear();

    env.fire_script_handler(button_id, "OnEnter", vec![])
        .expect("actual ActionButton OnEnter should finish");

    env.exec(
        r#"
        assert(ClickedStylePostcall.calls > 0, "spell postcall never completed")
        assert(ClickedStylePostcall.id == 853, "postcall lost action spell identity")
        assert(ClickedStylePostcall.name == C_Spell.GetSpellName(853))
        assert(GameTooltip:GetPrimaryTooltipData().id == 853)
        assert(GameTooltip:IsShown())
        local found = false
        for i = 1, GameTooltip:NumLines() do
            if GameTooltip:GetLeftLine(i):GetText() == "Bound to test key" then found = true end
        end
        assert(found, "postcall could not append its binding line")
        "#,
    )
    .expect("native TooltipDataHandler and GetSpell preserve action identity for addon postcalls");
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "hover must not record a swallowed postcall error"
    );
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_line_processing_defers_resize_until_show() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Short" },
        } } }))
        local width, height = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLineDataText({ type = 0, leftText =
            "A substantially longer line that must not resize the tooltip before Show" })
        assert(GameTooltip:GetWidth() == width, "AddLineDataText resized width before Show")
        assert(GameTooltip:GetHeight() == height, "AddLineDataText resized height before Show")
        GameTooltip:Show()
        assert(GameTooltip:GetWidth() > width, "Show did not resize the tooltip")
        assert(GameTooltip:GetHeight() > height, "Show did not update tooltip height")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_double_line_processing_defers_resize_until_show() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Short" },
        } } }))
        local width, height = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLineDataText({ type = 0, leftText = "A longer left column", rightText = "Right column" })
        assert(GameTooltip:GetWidth() == width, "double line resized width before Show")
        assert(GameTooltip:GetHeight() == height, "double line resized height before Show")
        GameTooltip:Show()
        assert(GameTooltip:GetWidth() > width, "Show did not resize the tooltip")
        assert(GameTooltip:GetHeight() > height, "Show did not update tooltip height")
        "#,
    )
    .unwrap();
}

// API-level timing probes: TooltipDataHandler's original line consumer supplies
// the pending line; each setter is invoked directly to isolate its timing.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn assert_setter_defers_tooltip_layout(setter: &str) {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Short" },
        } } }))
        timingWidth, timingHeight = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLineDataText({ type = 0, leftText = "A much longer pending tooltip row for layout timing" })
        "#,
    )
    .unwrap();
    env.exec(setter).unwrap();
    env.exec(
        r#"
        assert(GameTooltip:GetWidth() == timingWidth, "setter resized width before Show")
        assert(GameTooltip:GetHeight() == timingHeight, "setter resized height before Show")
        GameTooltip:Show()
        assert(GameTooltip:GetWidth() > timingWidth, "Show did not resize width")
        assert(GameTooltip:GetHeight() > timingHeight, "Show did not resize height")
        "#,
    )
    .unwrap();
}

// Original consumer cannot observe pending content: SetOwner clears lines before
// SetCustomWordWrapMinWidth (ProfessionsRecipeSchematicForm.lua:650-654;
// tooltip/owner.rs::record_tooltip_owner). The consumer is tested separately.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_wrap_width_defers_tooltip_layout() {
    assert_setter_defers_tooltip_layout("GameTooltip:SetCustomWordWrapMinWidth(350)");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_line_spacing_defers_tooltip_layout() {
    assert_setter_defers_tooltip_layout("GameTooltip:SetCustomLineSpacing(9)");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_shrink_to_fit_defers_tooltip_layout() {
    assert_setter_defers_tooltip_layout("GameTooltip:SetShrinkToFitWrapped(false)");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_minimum_width_defers_tooltip_layout() {
    assert_setter_defers_tooltip_layout("GameTooltip:SetMinimumWidth(300, true)");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_padding_synchronously_lays_out_pending_tooltip_lines() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Short" },
        } } }))
        local width, height = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLineDataText({ type = 0, leftText = "A much longer pending tooltip row for layout timing" })
        GameTooltip:SetPadding(0, 6)
        assert(GameTooltip:GetWidth() > width, "SetPadding did not synchronously resize width")
        assert(GameTooltip:GetHeight() > height, "SetPadding did not synchronously resize height")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn api_ownerless_padding_does_not_size_content() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:Hide()
        local width, height = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLine("Ownerless text that must not trigger content sizing")
        GameTooltip:SetPadding(1, 2)
        assert(GameTooltip:GetWidth() == width, "ownerless SetPadding resized width")
        assert(GameTooltip:GetHeight() == height, "ownerless SetPadding resized height")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_money_helper_defers_minimum_width_layout() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:AddLine("Short")
        GameTooltip:Show()
        local width, height = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        SetTooltipMoney(GameTooltip, 123456789, nil, "Price:")
        assert(GameTooltip:GetMinimumWidth() > 0, "money helper did not set minimum width")
        assert(GameTooltip:GetWidth() == width, "money helper resized width before Show")
        assert(GameTooltip:GetHeight() == height, "money helper resized height before Show")
        GameTooltip:Show()
        assert(GameTooltip:GetHeight() > height, "Show did not lay out money line")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_show_synchronously_uses_glyph_measurement() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "WWWWWWWWWW" },
        } } }))
        assert(GameTooltip:IsShown(), "processed tooltip must be shown")
        assert(GameTooltip:GetOwner() == UIParent, "processed tooltip must retain its owner")
        shownWidth, shownHeight = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        "#,
    )
    .unwrap();
    let mut font = wow_ui_sim::render::font::WowFontSystem::new();
    sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut env.state().borrow_mut(), &mut font);
    env.exec(
        r#"
        assert(GameTooltip:GetWidth() == shownWidth, "Show did not synchronously measure glyph width")
        assert(GameTooltip:GetHeight() == shownHeight, "Show did not synchronously measure glyph height")
        GameTooltip:ClearLines()
        GameTooltip:AddLineDataText({ type = 0, leftText = "iiiiiiiiii" })
        GameTooltip:Show()
        assert(GameTooltip:GetWidth() < shownWidth, "equal-length glyphs must have distinct widths")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn blizzard_line_processing_does_not_resize_on_render_before_show() {
    let env = setup_full_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Short" },
        } } }))
        "#,
    )
    .unwrap();
    let mut font = wow_ui_sim::render::font::WowFontSystem::new();
    sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut env.state().borrow_mut(), &mut font);
    env.exec(
        r#"
        renderWidth, renderHeight = GameTooltip:GetWidth(), GameTooltip:GetHeight()
        GameTooltip:AddLineDataText({ type = 0, leftText = "A much longer pending tooltip row that should wait for Show" })
        "#,
    )
    .unwrap();
    sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut env.state().borrow_mut(), &mut font);
    env.exec(
        r#"
        assert(GameTooltip:GetWidth() == renderWidth, "render resized tooltip width before Show")
        assert(GameTooltip:GetHeight() == renderHeight, "render resized tooltip height before Show")
        GameTooltip:Show()
        assert(GameTooltip:GetWidth() > renderWidth, "Show did not resize tooltip")
        "#,
    )
    .unwrap();
}

retail_game_tooltip_data_fixture! {
/// The stock bar watches the unit of the tooltip data; the stock `OnHide` ends the watch.
#[test]
fn a_unit_tooltip_shows_the_health_of_the_unit_until_it_hides() {
    let env = setup_full_env();
    env.exec(
        r#"
        local function expectHealth(expected)
            GameTooltipStatusBar:OnUpdate()
            local value = GameTooltipStatusBar:GetValue()
            assert(GameTooltipStatusBar:IsVisible(), "bar hidden at " .. expected)
            assert(math.abs(value - expected) < 0.001, expected .. ": " .. value)
        end
        A_Admin.SetTarget("Practice target", 20, 1, true)
        A_Admin.SetTargetHealth(300, 400)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        GameTooltip:SetUnit("target")
        GameTooltip:Show()
        expectHealth(0.75)
        A_Admin.SetTargetHealth(100, 400)
        expectHealth(0.25)
        GameTooltip:SetUnit("player")
        expectHealth(UnitHealth("player") / UnitHealthMax("player"))
        GameTooltip:Hide()
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        GameTooltip:SetItemByID(6948)
        GameTooltip:Show()
        assert(GameTooltip:IsVisible() and not GameTooltipStatusBar:IsShown(), "item with a bar")
        "#,
    )
    .unwrap();
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_mixins_load_in_full_env() {
    let env = setup_full_env();

    let tooltip_data_handler_mixin_type: String =
        env.eval("return type(TooltipDataHandlerMixin)").unwrap();
    let game_tooltip_data_mixin_type: String =
        env.eval("return type(GameTooltipDataMixin)").unwrap();
    let status_bar_onload_type: String = env
        .eval("return type(GameTooltipStatusBar.OnLoad)")
        .unwrap();
    let tooltip_onload_type: String = env.eval("return type(GameTooltip.OnLoad)").unwrap();

    assert_eq!(tooltip_data_handler_mixin_type, "table");
    assert_eq!(game_tooltip_data_mixin_type, "table");
    assert_eq!(status_bar_onload_type, "function");
    assert_eq!(tooltip_onload_type, "function");
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_game_tooltip_process_info_with_constructed_tooltip_info_populates_lines() {
    let env = setup_full_env();

    let processed: bool = env
        .eval(
            r#"
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            local tooltipInfo = {
                getterName = "GetItemByID",
                getterArgs = { [1] = 6948, n = 1 },
            }
            return GameTooltip:ProcessInfo(tooltipInfo)
        "#,
        )
        .unwrap();

    assert!(
        processed,
        "GameTooltip:ProcessInfo should succeed for a valid item tooltipInfo"
    );

    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert!(
        num_lines > 0,
        "GameTooltip:ProcessInfo should populate tooltip lines for a valid tooltipInfo"
    );

    let first_line: String = env
        .eval("return GameTooltip:GetLeftLine(1):GetText()")
        .unwrap();
    assert_eq!(
        first_line, "Hearthstone",
        "GameTooltip:ProcessInfo should set the first tooltip line from the constructed tooltipInfo"
    );
}
}

/// Test that hovering a micro menu button shows the tooltip with text.
///
/// Uses the full Blizzard UI environment so OnEnter scripts run properly.
#[test]
fn test_micro_menu_hover_shows_tooltip() {
    let env = setup_full_env();

    // The inherited OnEnter is gated on `self:IsEnabled() == 1`
    // (FrameXML/MainMenuBarMicroButtons.xml:13), so 12340 Button:IsEnabled must
    // return the number 1 when enabled and 0 when disabled. Enabled rows also
    // compare `== 1` and disabled rows `== 0` in UIPanelTemplates.xml:68-96,
    // LootFrame.xml:71, LFDFrame.xml:59, KnowledgeBaseFrame.xml:258,
    // ChannelFrame.lua:258, PaperDollFrame.xml:1440 and TutorialFrame.lua:835.
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        let (enabled_type, enabled_is_one, disabled_is_zero): (String, bool, bool) = env
            .eval(
                r#"
                local disabled = CreateFrame('Button', 'WrathDisabledProbe', UIParent)
                disabled:Disable()
                return type(CharacterMicroButton:IsEnabled()),
                       CharacterMicroButton:IsEnabled() == 1,
                       disabled:IsEnabled() == 0
            "#,
            )
            .expect("IsEnabled values should be readable");
        assert_eq!(enabled_type, "number", "12340 IsEnabled returns a number");
        assert!(enabled_is_one, "an enabled button returns 1");
        assert!(disabled_is_zero, "a disabled button returns 0");
    }

    // Find the CharacterMicroButton frame ID
    let btn_id = {
        let state = env.state().borrow();
        state
            .widgets
            .get_id_by_name("CharacterMicroButton")
            .expect("CharacterMicroButton should exist")
    };

    // Set hovered_frame so IsMouseMotionFocus() returns true
    env.state().borrow_mut().hovered_frame = Some(btn_id);

    // Fire OnEnter (this is what handle_mouse_move does)
    env.fire_script_handler(btn_id, "OnEnter", vec![]).unwrap();

    // Check tooltip state
    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();

    assert!(
        visible,
        "GameTooltip should be visible after micro menu hover"
    );
    assert!(
        num_lines > 0,
        "GameTooltip should have at least one line, got {}",
        num_lines
    );

    // Verify the tooltip text content
    {
        let state = env.state().borrow();
        let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
        let td = state
            .tooltips
            .get(&gt_id)
            .expect("tooltip data should exist");
        assert!(!td.lines.is_empty(), "tooltip should have line data");
        eprintln!("Tooltip text: {:?}", td.lines[0].left_text);
    }

    // Propagate effective_alpha via get_strata_buckets, then verify
    {
        let mut state = env.state().borrow_mut();
        let _ = state.get_strata_buckets();
    }
    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    assert!(
        state
            .widgets
            .get(gt_id)
            .is_some_and(|f| f.effective_alpha > 0.0),
        "GameTooltip should be ancestor-visible (effective_alpha > 0)"
    );

    // Check frame dimensions (tooltip should not be 0x0)
    let frame = state.widgets.get(gt_id).unwrap();
    eprintln!(
        "Tooltip frame: visible={}, width={}, height={}",
        frame.visible, frame.width, frame.height
    );
}

#[test]
fn test_character_slot_hover_shows_inventory_tooltip() {
    let env = setup_full_env();
    env.exec("A_Admin.EquipItem(1, 12640)").unwrap();
    open_character_panel(&env);

    let slot_id = {
        let state = env.state().borrow();
        state
            .widgets
            .get_id_by_name("CharacterHeadSlot")
            .expect("CharacterHeadSlot should exist after opening character panel")
    };

    env.state().borrow_mut().hovered_frame = Some(slot_id);
    env.fire_script_handler(slot_id, "OnEnter", vec![]).unwrap();

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();

    assert!(
        visible,
        "GameTooltip should be visible after hovering CharacterHeadSlot"
    );
    assert!(
        num_lines >= 3,
        "Character slot hover should populate item tooltip lines, got {}",
        num_lines
    );

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state
        .tooltips
        .get(&gt_id)
        .expect("tooltip data should exist after character slot hover");
    let worn = state.player.equipped_items[&1].item_id;
    let item = wow_ui_sim::items::get_item(worn).unwrap();
    assert_eq!(td.lines[0].left_text, item.name);
    let level = item.item_level;
    let rows: Vec<_> = td.lines[1..].iter().map(|line| &line.left_text).collect();
    let expected = crate::common::level_and_slot_rows(level, "Head");
    // The binding stands between the level and the slot.
    assert!(expected.iter().all(|row| rows.contains(&row)), "{rows:?}");
}

#[cfg(modern_retail_api)]
#[test]
fn test_buff_icon_hover_shows_aura_tooltip() {
    let env = setup_full_env();
    refresh_buff_frame(&env);

    let expected_name: String = env
        .eval(
            if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
                // Wrath FrameXML/BuffFrame.xml:26-30 binds the original aura button script.
                r#"
                local button = assert(BuffButton1)
                assert(button:IsShown(), "first Wrath buff button must be shown")
                local name = assert(UnitBuff("player", button:GetID()))
                assert(button:GetScript("OnEnter"))(button)
                return name
                "#
            } else {
            r#"
            for _, button in ipairs(BuffFrame.auraFrames) do
                if button:IsShown() and button.buttonInfo and button.buttonInfo.index then
                    button:OnEnter()
                    return C_TooltipInfo.GetUnitAura("player", button.buttonInfo.index, button:GetFilter()).lines[1].leftText
                end
            end
            error("No visible buff icon with tooltip data")
            "#
            },
        )
        .unwrap();

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    let num_lines: i32 = env.eval("return GameTooltip:NumLines()").unwrap();

    assert!(
        visible,
        "GameTooltip should be visible after hovering a buff icon"
    );
    assert!(
        num_lines >= 1,
        "Buff icon hover should populate aura tooltip lines, got {}",
        num_lines
    );

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state
        .tooltips
        .get(&gt_id)
        .expect("tooltip data should exist after buff hover");
    assert_eq!(td.lines[0].left_text, expected_name);
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_world_loot_object_tooltip_shows_world_loot_data() {
    let env = setup_full_env();

    let mut loot = wow_ui_sim::c_api::world_loot_object::WorldLootObject::new("player", 13);
    loot.spell_id = Some(19750);
    env.supply_world_loot_object("GameObject-tooltip-hover", loot)
        .unwrap();

    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip.SetWorldLootObject, "GameTooltip:SetWorldLootObject should exist")
        local shown = GameTooltip:SetWorldLootObject("player")
        assert(shown == true, "SetWorldLootObject should report success for the supplied record's unit")
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.worldLootObjectGUID == "GameObject-tooltip-hover", "world-loot data must publish the supplied GUID")
        assert(data.id == 19750, "world-loot data must publish the supplied spell id")
        assert(GameTooltip:IsVisible(), "world-loot tooltip is hidden")
        assert(GameTooltip:NumLines() >= 1, "world-loot tooltip has no lines")
        assert(GameTooltip:GetPrimaryTooltipInfo().getterName == "GetWorldLootObject")
        "#,
    )
    .expect("Failed to show the world loot object tooltip");

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    assert!(!state.tooltips[&gt_id].lines[0].left_text.is_empty());
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_comparison_manager_get_comparison_item_data_uses_guid_lookup() {
    let env = setup_full_env();

    let has_real_tooltip: bool = env
        .eval(
            r#"
            assert(type(TooltipComparisonManager) == "table", "TooltipComparisonManager should be loaded")

            local guid = C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 })
            local tooltipData = TooltipComparisonManager:GetComparisonItemData({ guid = guid })
            if not guid or guid == "" or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
                return false
            end

            local nameLine = tooltipData.lines[1]
            return tooltipData.guid == guid
                and nameLine
                and nameLine.type == Enum.TooltipDataLineType.ItemName
                and nameLine.leftText == "Hearthstone"
            "#,
        )
        .unwrap();

    assert!(
        has_real_tooltip,
        "TooltipComparisonManager should resolve GUID-backed comparison items through C_TooltipInfo.GetItemByGUID",
    );
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_data_handler_set_owned_item_by_id_uses_owned_item_getter() {
    let env = setup_full_env();

    let has_real_tooltip: bool = env
        .eval(
            r#"
            assert(GameTooltip.SetOwnedItemByID, "GameTooltip:SetOwnedItemByID should exist")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetOwnedItemByID(6948)

            local info = GameTooltip:GetPrimaryTooltipInfo()
            local tooltipData = GameTooltip:GetPrimaryTooltipData()
            if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
                return false
            end

            local nameLine = tooltipData.lines[1]
            return info.getterName == "GetOwnedItemByID"
                and nameLine
                and nameLine.type == Enum.TooltipDataLineType.ItemName
                and nameLine.leftText == "Hearthstone"
            "#,
        )
        .unwrap();

    assert!(
        has_real_tooltip,
        "TooltipDataHandler should populate GameTooltip:SetOwnedItemByID through C_TooltipInfo.GetOwnedItemByID",
    );
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_data_handler_set_inventory_item_uses_inventory_getter() {
    let env = setup_full_env();

    let has_real_tooltip = inventory_item_tooltip_uses_inventory_getter(&env);

    assert!(
        has_real_tooltip,
        "TooltipDataHandler should populate GameTooltip:SetInventoryItem through C_TooltipInfo.GetInventoryItem",
    );
}
}

#[cfg(modern_retail_api)]
#[cfg(not(feature = "client-wrath"))]
fn inventory_item_tooltip_uses_inventory_getter(env: &WowLuaEnv) -> bool {
    env.eval(
        r#"
        assert(GameTooltip.SetInventoryItem, "GameTooltip:SetInventoryItem should exist")
        A_Admin.EquipItem(1, 12640)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        local ok = GameTooltip:SetInventoryItem("player", 1)
        if not ok then
            return false
        end

        local info = GameTooltip:GetPrimaryTooltipInfo()
        local tooltipData = GameTooltip:GetPrimaryTooltipData()
        if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
            return false
        end

        local nameLine = tooltipData.lines[1]
        return info.getterName == "GetInventoryItem"
            and nameLine
            and nameLine.type == Enum.TooltipDataLineType.ItemName
            and nameLine.leftText == "Lionheart Helm"
        "#,
    )
    .unwrap()
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_data_handler_set_recipe_result_item_uses_recipe_getters() {
    let env = setup_full_env();

    let recipe_result_ok: bool = env
        .eval(
            r#"
            assert(GameTooltip.SetRecipeResultItem, "GameTooltip:SetRecipeResultItem should exist")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetRecipeResultItem(2662, {}, nil, nil, nil)

            local info = GameTooltip:GetPrimaryTooltipInfo()
            local tooltipData = GameTooltip:GetPrimaryTooltipData()
            if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
                return false
            end

            local nameLine = tooltipData.lines[1]
            return info.getterName == "GetRecipeResultItem"
                and nameLine
                and nameLine.type == Enum.TooltipDataLineType.ItemName
                and nameLine.leftText == "Copper Chain Pants"
            "#,
        )
        .unwrap();

    let order_result_ok: bool = env
        .eval(
            r#"
            assert(GameTooltip.SetRecipeResultItemForOrder, "GameTooltip:SetRecipeResultItemForOrder should exist")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetRecipeResultItemForOrder(2662, {}, 1, nil, nil)

            local info = GameTooltip:GetPrimaryTooltipInfo()
            local tooltipData = GameTooltip:GetPrimaryTooltipData()
            if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
                return false
            end

            local nameLine = tooltipData.lines[1]
            return info.getterName == "GetRecipeResultItemForOrder"
                and nameLine
                and nameLine.leftText == "Copper Chain Pants"
            "#,
        )
        .unwrap();

    assert!(
        recipe_result_ok && order_result_ok,
        "TooltipDataHandler should populate both recipe result item accessors through C_TooltipInfo",
    );
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_data_handler_set_minimap_mouseover_uses_minimap_getter() {
    let env = setup_full_env();

    let has_real_tooltip: bool = env
        .eval(
            r#"
            assert(GameTooltip.SetMinimapMouseover, "GameTooltip:SetMinimapMouseover should exist")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            A_Admin.SetZone('Stormwind City', 1519)
            A_Admin.SetSubZone('Trade District')
            GameTooltip:SetMinimapMouseover()

            local info = GameTooltip:GetPrimaryTooltipInfo()
            local tooltipData = GameTooltip:GetPrimaryTooltipData()
            if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.MinimapMouseover or not tooltipData.lines then
                return false
            end

            local zoneLine = tooltipData.lines[1]
            local subZoneLine = tooltipData.lines[2]
            return info.getterName == "GetMinimapMouseover"
                and zoneLine
                and zoneLine.leftText == "Stormwind City"
                and subZoneLine
                and subZoneLine.leftText == "Trade District"
            "#,
        )
        .unwrap();

    assert!(
        has_real_tooltip,
        "TooltipDataHandler should populate GameTooltip:SetMinimapMouseover through C_TooltipInfo.GetMinimapMouseover",
    );
}
}

retail_game_tooltip_data_fixture! {
#[test]
fn test_tooltip_data_handler_set_upgrade_item_uses_upgrade_getter() {
    let env = setup_full_env();

    let has_real_tooltip: bool = env
        .eval(
            r#"
            C_ItemUpgrade.SetItemUpgradeFromLocation({ bagID = 0, slotIndex = 1 })
            assert(GameTooltip.SetUpgradeItem, "GameTooltip:SetUpgradeItem should exist")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetUpgradeItem()

            local info = GameTooltip:GetPrimaryTooltipInfo()
            local tooltipData = GameTooltip:GetPrimaryTooltipData()
            if not info or not tooltipData or tooltipData.type ~= Enum.TooltipDataType.Item or not tooltipData.lines then
                return false
            end

            local nameLine = tooltipData.lines[1]
            local bindingLine = tooltipData.lines[2]
            return info.getterName == "GetUpgradeItem"
                and nameLine
                and nameLine.leftText == "Hearthstone"
                and bindingLine
                and bindingLine.leftText == ITEM_BIND_ON_PICKUP
            "#,
        )
        .unwrap();

    assert!(
        has_real_tooltip,
        "TooltipDataHandler should populate GameTooltip:SetUpgradeItem through C_TooltipInfo.GetUpgradeItem",
    );
}
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn equipment_tooltip_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_inspect_empty_equipment_does_not_show_local_items() {
    equipment_tooltip_game()
        .exec(INSPECT_EMPTY_TOOLTIP)
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const INSPECT_EMPTY_TOOLTIP: &str = r#"
    A_Admin.SetPartySize(2); A_Admin.SetPartyMember(1,'Audit Mage',8,42)
    local function hover(button)
        assert(button:IsVisible())
        GameTooltip:Hide(); GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(button)
        button:GetScript('OnEnter')(button,true); A_Admin.AdvanceTime(.4)
        return GameTooltip:IsVisible(), GameTooltipTextLeft1:GetText()
    end
    for _, sample in ipairs({{16,19168,'MainHandSlot'}, {1,12640,'HeadSlot'}}) do
        local slot,id,suffix = unpack(sample)
        A_Admin.UnequipItem(slot)
        InspectUnit('party1'); A_Admin.FireEvent('INSPECT_READY',UnitGUID('party1'))
        A_Admin.AdvanceTime(.4)
        assert(InspectFrame:IsVisible() and InspectFrame.unit=='party1')
        local button = _G['Inspect'..suffix]
        assert(not button.hasItem and GetInventoryItemID('party1',slot)==nil)
        local emptyShown,emptyText = hover(button)
        A_Admin.EquipItem(slot,id)
        assert(GetInventoryItemID('player',slot)==id)
        local shown,text = hover(button)
        assert(shown==emptyShown and text==emptyText, 'remote empty tooltip changed with local gear: '..tostring(text))
        assert(C_TooltipInfo.GetInventoryItem('party1',slot)==nil)
        HideUIPanel(InspectFrame)
        ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.4)
        local localShown,localText = hover(_G['Character'..suffix])
        assert(localShown and localText==C_Item.GetItemInfo(id), 'local tooltip must still show equipped item')
        HideUIPanel(CharacterFrame)
    end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_backpack_hover_shows_selected_equipped_comparison() {
    equipment_tooltip_game()
        .exec(BACKPACK_COMPARISON_TOOLTIP)
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_comparison_of_a_linked_item_names_the_worn_and_the_bag_item() {
    equipment_tooltip_game()
        .exec(LINKED_ITEM_COMPARISON)
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LINKED_ITEM_COMPARISON: &str = r#"
    local CHEST, OTHER_CHEST, TWO_HAND_SWORD, SHIELD, SWORD = 60, 193, 2489, 2362, 25
    A_Admin.SetPlayerClass(2); A_Admin.SetPlayerLevel(60); A_Admin.ClearBags()
    for slot = 1, 19 do A_Admin.UnequipItem(slot) end
    local function compare(id)
        TooltipComparisonManager:Clear(); GameTooltip:Hide()
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE'); GameTooltip:SetPoint('CENTER')
        GameTooltip:SetHyperlink('item:' .. id)
        GameTooltip_ShowCompareItem(GameTooltip)
    end
    local function expect(tooltip, header, id)
        assert(tooltip:IsVisible() and tooltip.CompareHeader:IsVisible(), 'no comparison for ' .. id)
        assert(tooltip.CompareHeader.Label:GetText() == header, tooltip.CompareHeader.Label:GetText())
        assert(tooltip:GetLeftLine(1):GetText() == C_Item.GetItemInfo(id), tooltip:GetLeftLine(1):GetText())
    end
    A_Admin.EquipItem(5, CHEST)
    compare(OTHER_CHEST)
    expect(ShoppingTooltip1, EQUIPPED, CHEST)
    assert(not ShoppingTooltip2:IsVisible())

    A_Admin.EquipItem(16, TWO_HAND_SWORD)
    A_Admin.AddBagItem(0, 1, SHIELD)
    compare(SWORD)
    expect(ShoppingTooltip1, EQUIPPED, TWO_HAND_SWORD)
    expect(ShoppingTooltip2, IF_EQUIPPED_TOGETHER, SHIELD)
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const BACKPACK_COMPARISON_TOOLTIP: &str = r#"
    local manager = assert(TooltipComparisonManager)
    local function hover(button)
        manager:Clear(); GameTooltip:Hide(); GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(button)
        button:GetScript('OnEnter')(button,true); A_Admin.AdvanceTime(.4)
        button:OnUpdate(); A_Admin.AdvanceTime(.4)
    end
    for _, pair in ipairs({{12633,12640},{12640,12633}}) do
        local equipped,source = unpack(pair)
        A_Admin.ClearBags(); A_Admin.EquipItem(1,equipped); A_Admin.AddBagItem(0,2,source,1)
        if not ContainerFrame1:IsVisible() then OpenBackpack() end
        A_Admin.AdvanceTime(.4)
        local button
        for _, v in ipairs({ContainerFrame1:GetChildren()}) do
            if v:IsVisible() and v.GetBagID and v:GetBagID()==0 and v:GetID()==2 then button=v; break end
        end
        assert(button and button:IsEnabled())
        SetCVar('alwaysCompareItems',0); hover(button)
        assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText()==C_Item.GetItemInfo(source))
        assert(not TooltipUtil.ShouldDoItemComparison(GameTooltip) and not ShoppingTooltip1:IsVisible())
        local descriptor = assert(manager:CreateComparisonItem(GameTooltip:GetPrimaryTooltipData()))
        manager:CompareItem(descriptor,GameTooltip)
        assert(ShoppingTooltip1:IsVisible() and ShoppingTooltip1TextLeft1:GetText()==C_Item.GetItemInfo(equipped), 'direct manager control')
        SetCVar('alwaysCompareItems',1); hover(button)
        assert(TooltipUtil.ShouldDoItemComparison(GameTooltip))
        assert(ShoppingTooltip1:IsVisible() and ShoppingTooltip1:NumLines()>1, 'automatic comparison did not open')
        assert(ShoppingTooltip1TextLeft1:GetText()==C_Item.GetItemInfo(equipped), 'wrong equipped comparison')
    end
"#;
