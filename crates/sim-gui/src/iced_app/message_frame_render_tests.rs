use super::*;
use wow_ui_sim::render::font::line_height;

const BOTTOM: f32 = 200.0;
/// What chat puts in place of `{rt1}`.
const RAID_ICON: &str = r"|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_1:0|t";

/// The quads of a `width` wide ScrollingMessageFrame after `script`, drawn
/// `age` seconds after its newest message, and the frame's line height.
fn draw(script: &str, width: f32, age: f64) -> (QuadBatch, f32) {
    draw_in(script, width, BOTTOM, age)
}

fn draw_in(script: &str, width: f32, height: f32, age: f64) -> (QuadBatch, f32) {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "Chat = CreateFrame('ScrollingMessageFrame', 'T4Chat') {script}"
    ))
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T4Chat").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let messages = &state.message_frames[&id].messages;
    let now = messages.last().unwrap().timestamp + age;
    let bounds = Rectangle {
        x: 0.0,
        y: 0.0,
        width,
        height,
    };
    let batch = paint(frame, id, bounds, &state.message_frames, now);
    let rule = LineRule::Pixel { px_per_unit: 1.0 };
    let line_height = line_height(frame.font_size, rule).unwrap();
    (batch, line_height)
}

fn paint(
    frame: &wow_ui_sim::widget::Frame,
    id: u64,
    bounds: Rectangle,
    frames: &std::collections::HashMap<u64, MessageFrameData>,
    now: f64,
) -> QuadBatch {
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let mut renderer = MessageFrameTextRenderer {
        batch: &mut batch,
        font_sys: &mut fonts,
        glyph_atlas: &mut atlas,
    };
    emit_message_frame_text(
        &mut renderer,
        frame,
        bounds,
        &frames[&id],
        (1.0, now),
        |_| true,
    );
    batch
}

/// Lowest and highest value of glyph vertex coordinate `axis`.
fn glyph_extent(batch: &QuadBatch, axis: usize) -> (f32, f32) {
    batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.position[axis])
        .fold((f32::MAX, f32::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        })
}

/// The right edge of the quad that draws a texture named `name`.
fn icon_right(batch: &QuadBatch, name: &str) -> f32 {
    let request = batch
        .texture_requests
        .iter()
        .find(|request| request.path.contains(name))
        .unwrap();
    let start = request.vertex_start as usize;
    batch.vertices[start..start + 4]
        .iter()
        .fold(f32::MIN, |right, vertex| right.max(vertex.position[0]))
}

fn has_icon(batch: &QuadBatch, name: &str) -> bool {
    let mut requests = batch.texture_requests.iter();
    requests.any(|request| request.path.contains(name))
}

/// Top, bottom and alpha of the one quad that draws a texture named `name`.
fn icon(batch: &QuadBatch, name: &str) -> (f32, f32, f32) {
    let found: Vec<_> = batch
        .texture_requests
        .iter()
        .filter(|request| request.path.contains(name))
        .collect();
    assert_eq!(found.len(), 1, "one quad draws {name}");
    let start = found[0].vertex_start as usize;
    let quad = &batch.vertices[start..start + 4];
    let ys = quad.iter().map(|vertex| vertex.position[1]);
    (
        ys.clone().fold(f32::MAX, f32::min),
        ys.fold(f32::MIN, f32::max),
        quad[0].color[3],
    )
}

fn highest_glyph(batch: &QuadBatch) -> f32 {
    batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.position[1])
        .fold(f32::MAX, f32::min)
}

#[test]
fn a_tall_icon_raises_its_message_and_moves_older_ones_up() {
    let plain = "Chat:AddMessage('old') Chat:AddMessage('ab')";
    let tall = r"Chat:AddMessage('old') Chat:AddMessage('a|TInterface\\Icons\\Tall:40|tb')";
    let (plain, line_height) = draw(plain, 300.0, 0.0);
    let (tall, _) = draw(tall, 300.0, 0.0);
    let (top, bottom, _) = icon(&tall, "Tall");
    assert_near(&[Some((top, bottom))], &[Some((BOTTOM - 50.0, BOTTOM))]);
    let raised = highest_glyph(&plain) - highest_glyph(&tall);
    assert!((raised - (50.0 - line_height)).abs() < 1.0, "{raised}");
}

type Edges = Option<(f32, f32)>;

fn assert_near(actual: &[Edges], expected: &[Edges]) {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let same = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|pair| match pair {
            (Some(a), Some(b)) => near(a.0, b.0) && near(a.1, b.1),
            (a, b) => a.is_none() && b.is_none(),
        });
    assert!(same, "{actual:?}, expected {expected:?}");
}

/// Top and bottom of the icons of three messages, in the order of the calls. The
/// sizes 40, 24 and 20 are 50, 30 and 25 pixels: times 14 / 11.2 for a font 14
/// high in a 4:3 window.
fn three_messages(setup: &str, after: &str, height: f32) -> Vec<Edges> {
    let messages: String = [("First", 40), ("Second", 24), ("Third", 20)]
        .iter()
        .map(|(name, size)| format!(r"Chat:AddMessage('|TInterface\\Icons\\{name}:{size}|t') "))
        .collect();
    let batch = draw_in(&format!("{setup} {messages} {after}"), 300.0, height, 0.0).0;
    ["First", "Second", "Third"]
        .map(|name| has_icon(&batch, name).then(|| icon(&batch, name)))
        .map(|found| found.map(|(top, bottom, _)| (top, bottom)))
        .to_vec()
}

#[test]
fn insert_mode_sets_the_start_edge_and_the_order() {
    let bottom = three_messages("Chat:SetInsertMode('BOTTOM')", "", BOTTOM);
    let expected = [(95.0, 145.0), (145.0, 175.0), (175.0, 200.0)];
    assert_near(&bottom, &expected.map(Some));
    let top = three_messages("Chat:SetInsertMode('TOP')", "", BOTTOM);
    let expected = [(55.0, 105.0), (25.0, 55.0), (0.0, 25.0)];
    assert_near(&top, &expected.map(Some));
}

#[test]
fn a_full_frame_drops_the_oldest_message_in_both_insert_modes() {
    let bottom = three_messages("Chat:SetInsertMode('BOTTOM')", "", 70.0);
    assert_near(&bottom, &[None, Some((15.0, 45.0)), Some((45.0, 70.0))]);
    let top = three_messages("Chat:SetInsertMode('TOP')", "", 70.0);
    assert_near(&top, &[None, Some((25.0, 55.0)), Some((0.0, 25.0))]);
}

/// On the other clients the scroll methods come from the stock mixin.
#[cfg(feature = "client-wrath")]
#[test]
fn a_scrolled_frame_hides_the_newest_message_in_both_insert_modes() {
    let scrolled = |mode: &str| {
        let setup = format!("Chat:SetInsertMode('{mode}')");
        three_messages(&setup, "Chat:SetScrollOffset(1)", BOTTOM)
    };
    let expected = [Some((120.0, 170.0)), Some((170.0, 200.0)), None];
    assert_near(&scrolled("BOTTOM"), &expected);
    let expected = [Some((30.0, 80.0)), Some((0.0, 30.0)), None];
    assert_near(&scrolled("TOP"), &expected);
}

#[test]
fn an_icon_stays_on_its_line_of_a_wrapped_message() {
    let script = format!("Chat:AddMessage('{RAID_ICON} one two three four five six')");
    let (batch, line_height) = draw(&script, 60.0, 0.0);
    let (top, bottom, _) = icon(&batch, "UI-RaidTargetingIcon_1");
    assert_eq!(bottom - top, line_height);
    assert!(
        bottom <= BOTTOM - line_height,
        "text wrapped below the icon"
    );
}

#[test]
fn an_icon_fades_with_its_message() {
    let script = format!(
        "Chat:SetFading(true) Chat:SetTimeVisible(0) Chat:SetFadeDuration(10) \
         Chat:AddMessage('{RAID_ICON} go')"
    );
    let (fresh, _) = draw(&script, 300.0, 0.0);
    let (half, _) = draw(&script, 300.0, 5.0);
    assert_eq!(icon(&fresh, "UI-RaidTargetingIcon_1").2, 1.0);
    let alpha = icon(&half, "UI-RaidTargetingIcon_1").2;
    assert!(alpha > 0.0 && alpha < 1.0, "{alpha}");
}

#[test]
fn a_message_follows_set_justify_h() {
    let left_edge = |justify: &str| {
        let script = format!("Chat:SetJustifyH('{justify}') Chat:AddMessage('ab')");
        glyph_extent(&draw(&script, 300.0, 0.0).0, 0).0
    };
    let (left, center, right) = (left_edge("LEFT"), left_edge("CENTER"), left_edge("RIGHT"));
    assert!(left < 5.0, "{left}");
    assert!(right > 250.0, "{right}");
    assert!((center - (left + right) / 2.0).abs() < 1.5, "{center}");
    let script = format!("Chat:SetJustifyH('RIGHT') Chat:AddMessage('{RAID_ICON}')");
    let (batch, _) = draw(&script, 300.0, 0.0);
    let edge = icon_right(&batch, "UI-RaidTargetingIcon_1");
    assert!((edge - 300.0).abs() < 0.01, "{edge}");
}

#[test]
fn a_message_line_draws_the_shadow_of_its_frame() {
    let red = |batch: &QuadBatch| {
        batch
            .vertices
            .iter()
            .filter(|vertex| vertex.color == [1.0, 0.0, 0.0, 1.0])
            .count()
    };
    let plain = draw("Chat:AddMessage('ab')", 300.0, 0.0).0;
    let script =
        "Chat:SetShadowColor(1, 0, 0, 1) Chat:SetShadowOffset(2, -2) Chat:AddMessage('ab')";
    let shadowed = draw(script, 300.0, 0.0).0;
    assert_eq!(shadowed.vertices.len(), 2 * plain.vertices.len());
    assert_eq!(red(&shadowed), plain.vertices.len());
}

// The offset is in screen pixels, not in units of the frame (answer 289).
#[test]
fn a_shadow_is_as_far_from_its_text_at_every_frame_scale() {
    for scale in [0.4, 1.0, 2.0] {
        let script = format!(
            "Chat:SetScale({scale}) Chat:SetShadowColor(1, 0, 0, 1)
            Chat:SetShadowOffset(1.5, -1.5) Chat:AddMessage('ab')"
        );
        let batch = draw(&script, 300.0, 0.0).0;
        let (shadow, text): (Vec<&_>, Vec<&_>) = batch
            .vertices
            .iter()
            .partition(|vertex| vertex.color == [1.0, 0.0, 0.0, 1.0]);
        assert!(!shadow.is_empty());
        assert_eq!(shadow.len(), text.len());
        for (shadow, text) in shadow.iter().zip(text) {
            let moved = [0, 1].map(|axis| shadow.position[axis] - text.position[axis]);
            assert_eq!(moved, [1.0, 2.0], "scale {scale}");
        }
    }
}

#[test]
fn a_shadow_without_offset_is_not_drawn() {
    let plain = draw("Chat:AddMessage('ab')", 300.0, 0.0).0;
    let script = "Chat:SetShadowColor(1, 0, 0, 1) Chat:SetShadowOffset(0, 0) Chat:AddMessage('ab')";
    let shadowed = draw(script, 300.0, 0.0).0;
    assert_eq!(shadowed.vertices.len(), plain.vertices.len());
}

#[test]
fn a_scaled_frame_draws_messages_and_icons_scaled() {
    let height = |script: &str| {
        let (top, bottom) = glyph_extent(&draw(script, 300.0, 0.0).0, 1);
        bottom - top
    };
    let plain = height("Chat:AddMessage('ab')");
    let scaled = height("Chat:SetScale(2) Chat:AddMessage('ab')");
    assert!((scaled / plain - 2.0).abs() < 0.25, "{plain} {scaled}");
    let script = r"Chat:SetScale(2) Chat:AddMessage('a|TInterface\\Icons\\Tall:20|tb')";
    let (top, bottom, _) = icon(&draw(script, 300.0, 0.0).0, "Tall");
    assert_near(&[Some((top, bottom))], &[Some((BOTTOM - 50.0, BOTTOM))]);
}

#[test]
fn indented_wrap_starts_again_at_each_message() {
    // The default justification is CENTER, which has no indent.
    let script = r"Chat:SetJustifyH('LEFT') Chat:SetIndentedWordWrap(true)
        Chat:AddMessage('MM\nMM') Chat:AddMessage('MM\nMM')";
    let (batch, _) = draw(script, 200.0, 0.0);
    let mut lines: Vec<(f32, f32)> = Vec::new();
    for quad in batch.vertices.chunks(4) {
        if quad[0].tex_index != GLYPH_ATLAS_TEX_INDEX {
            continue;
        }
        let [left, top] = quad[0].position;
        match lines.iter_mut().find(|line| line.0 == top) {
            Some(line) => line.1 = line.1.min(left),
            None => lines.push((top, left)),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = lines[0].1;
    let insets: Vec<f32> = lines.iter().map(|line| line.1 - first).collect();
    assert_eq!(insets, [0.0, 15.0, 0.0, 15.0]);
}

/// Glyph tops, in screen pixels from the highest, of a native MessageFrame
/// `height` high after `script`, on a screen 900 pixels high.
#[cfg(not(feature = "client-wrath"))]
fn native_line_tops(script: &str, height: f32) -> Vec<i32> {
    const PPU: f32 = 900.0 / 768.0;
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r"Chat = CreateFrame('MessageFrame', 'T5Native') Chat:SetInsertMode('BOTTOM')
        Chat:SetFont('Fonts\\FRIZQT__.TTF', 12, '') {script}"
    ))
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T5Native").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let now = state.message_frames[&id].messages.last().unwrap().timestamp;
    let bounds = Rectangle {
        x: 0.0,
        y: 0.0,
        width: 300.0,
        height,
    };
    let mut batch = QuadBatch::new();
    let mut renderer = MessageFrameTextRenderer {
        batch: &mut batch,
        font_sys: &mut WowFontSystem::new_without_casc(),
        glyph_atlas: &mut GlyphAtlas::with_raster_scale(PPU),
    };
    emit_message_frame_text(
        &mut renderer,
        frame,
        bounds,
        &state.message_frames[&id],
        (1.0, now),
        |_| true,
    );
    let mut tops: Vec<i32> = batch
        .vertices
        .chunks(4)
        .map(|quad| (quad[0].position[1] * PPU).round() as i32)
        .collect();
    tops.sort_unstable();
    tops.dedup();
    let highest = tops.first().copied().unwrap_or_default();
    tops.iter().map(|top| top - highest).collect()
}

// Answer 213: H = 900 and h = 12 give a 14 px line and a 15 px slot. Three
// slots end exactly at 38.4 units; at 38.3 there are two.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_native_message_frame_places_messages_in_slots() {
    let three = "Chat:AddMessage('M') Chat:AddMessage('M') Chat:AddMessage('M')";
    assert_eq!(native_line_tops(three, 38.4), [0, 15, 30]);
    assert_eq!(native_line_tops(three, 38.3), [0, 15]);
}

// A message of two lines takes 2 slots, so the oldest of the three does not fit.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_native_message_takes_one_slot_for_each_line_height() {
    let messages = r"Chat:AddMessage('M') Chat:AddMessage('M\nM') Chat:AddMessage('M')";
    assert_eq!(native_line_tops(messages, 38.4), [0, 14, 29]);
}

/// What the whole frame draws in order: `1` and `2` for glyphs of the red and the green message, `T`
/// for the blue OVERLAY texture. Then the highest glyph of the red message.
#[cfg(not(feature = "client-wrath"))]
fn drawn_order(env: &wow_ui_sim::lua_api::WowLuaEnv) -> (String, f32) {
    use super::super::strata_emit::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    let buckets = {
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        state.get_strata_buckets().unwrap().clone()
    };
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("MovedLines").unwrap();
    let now = state.message_frames[&id].messages.last().unwrap().timestamp;
    let params = RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
        .root_name(Some("MovedLines"))
        .message_frames(Some(&state.message_frames))
        .elapsed_secs(now);
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let batch = build_quad_batch_for_registry(params.text_ctx(Some((&mut fonts, &mut atlas))));
    let (mut order, mut top) = (String::new(), f32::MAX);
    for vertex in &batch.vertices {
        let kind = match vertex.color {
            [1.0, 0.0, 0.0, _] => '1',
            [0.0, 1.0, 0.0, _] => '2',
            [0.0, 0.0, 1.0, _] => 'T',
            _ => continue,
        };
        if kind == '1' {
            top = top.min(vertex.position[1]);
        }
        if !order.ends_with(kind) {
            order.push(kind);
        }
    }
    (order, top)
}

/// Clean-room answer 261: the FontString of a message line is the line, so its layer moves the line.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_draw_layer_of_a_message_line_moves_only_its_place_in_the_order() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("MessageFrame", "MovedLines", UIParent)
        frame:SetPoint("CENTER")
        frame:SetSize(300, 100)
        frame:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        frame:SetShadowColor(0, 0, 0, 0)
        frame:SetInsertMode("TOP")
        local cover = frame:CreateTexture(nil, "OVERLAY")
        cover:SetAllPoints()
        cover:SetColorTexture(0, 0, 1)
        frame:AddMessage("first", 1, 0, 0, 1, 11)
        frame:AddMessage("second", 0, 1, 0, 1, 12)
        Line = frame:GetFontStringByID(11)
        "#,
    )
    .unwrap();
    let (order, top) = drawn_order(&env);
    assert!(order == "12T" || order == "21T", "{order}");
    env.exec("Line:SetDrawLayer('OVERLAY', 3); assert(select(2, Line:GetDrawLayer()) == 0)")
        .unwrap();
    assert_eq!(drawn_order(&env), ("2T1".to_owned(), top));
    env.exec("Line:SetDrawLayer('ARTWORK')").unwrap();
    assert_eq!(drawn_order(&env), (order, top));
}
