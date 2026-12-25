//! A FontString without text is 1 UI unit wide and high
//! (docs/specs/rectangle-geometry-queries.md, answer 217).

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::GlyphAtlas;
use wow_ui_sim::render::font::WowFontSystem;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

const HELPERS: &str = r#"
    Parent = CreateFrame("Frame", nil, UIParent)
    Parent:SetSize(200, 100)
    Parent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)

    function make()
        local fs = Parent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 12)
        fs:SetPoint("TOPLEFT", 10, -10)
        return fs
    end
    function near(got, want, what)
        assert(math.abs(got - want) < 0.001, what .. ": " .. tostring(got) .. " ~= " .. want)
    end
    function check_empty(fs, width, case)
        near(fs:GetHeight(), 1, case .. " GetHeight")
        near(fs:GetWidth(), width, case .. " GetWidth")
        near(fs:GetStringHeight(), 0, case .. " GetStringHeight")
        near(fs:GetStringWidth(), 0, case .. " GetStringWidth")
        near(fs:GetNumLines(), 0, case .. " GetNumLines")
    end
    function check_rect(fs, left, bottom, case)
        local x, y, w, h = fs:GetRect()
        near(x, left, case .. " left")
        near(y, bottom, case .. " bottom")
        near(w, 1, case .. " rect width")
        near(h, 1, case .. " rect height")
    end
    Empty = {
        ["SetText('')"] = function(fs) fs:SetText("") end,
        ["SetText(nil)"] = function(fs) fs:SetText(nil) end,
        ["ClearText()"] = function(fs) fs:ClearText() end,
        ["SetFormattedText('')"] = function(fs) fs:SetFormattedText("%s", "") end,
    }
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn a_font_string_without_text_is_one_unit_wide_and_high() {
    env()
        .exec(
            r#"
            local fs = make()
            check_empty(fs, 1, "never set")
            check_rect(fs, Parent:GetLeft() + 10, Parent:GetTop() - 11, "never set")
            for name, clear in pairs(Empty) do
                local read = make()
                read:SetText("Delve\nDelve")
                assert(read:GetHeight() > 12 and read:GetWidth() > 1, name .. " control")
                clear(read)
                check_empty(read, 1, name)
                check_rect(read, Parent:GetLeft() + 10, Parent:GetTop() - 11, name)
                local unread = make()
                unread:SetText("Delve")
                clear(unread)
                check_empty(unread, 1, name .. " without a read")
            end
            check_empty(Parent:CreateFontString(), 1, "without anchors")
            "#,
        )
        .unwrap();
}

#[test]
fn an_explicit_width_stays_and_the_height_is_one_unit() {
    env()
        .exec(
            r#"
            for name, clear in pairs(Empty) do
                local fs = make()
                fs:SetWidth(50)
                fs:SetWordWrap(true)
                check_empty(fs, 50, "explicit width, never set")
                fs:SetText("Delve Delve Delve Delve")
                assert(fs:GetHeight() > 12, name .. " control")
                clear(fs)
                check_empty(fs, 50, "explicit width, " .. name)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn one_anchor_places_the_one_unit_rectangle() {
    env()
        .exec(
            r#"
            local x, y = Parent:GetCenter()
            for point, offset in pairs({ BOTTOM = { -0.5, 0 }, CENTER = { -0.5, -0.5 } }) do
                local fs = make()
                fs:ClearAllPoints()
                fs:SetPoint(point, Parent, "CENTER")
                check_rect(fs, x + offset[1], y + offset[2], point)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn the_region_scale_keeps_the_one_unit() {
    env()
        .exec(
            r#"
            Parent:SetScale(2)
            local fs = make()
            check_empty(fs, 1, "scale 2")
            local _, _, width, height = fs:GetRect()
            near(width, 1, "rect width")
            near(height, 1, "rect height")
            local _, _, scaled_width, scaled_height = fs:GetScaledRect()
            near(scaled_width, 2, "scaled width")
            near(scaled_height, 2, "scaled height")
            "#,
        )
        .unwrap();
}

#[test]
fn a_region_below_follows_text_empty_text_and_text_again() {
    env()
        .exec(
            r#"
            local fs = make()
            local below = Parent:CreateTexture()
            below:SetSize(5, 5)
            below:SetPoint("TOPLEFT", fs, "BOTTOMLEFT")
            near(below:GetTop(), fs:GetTop() - 1, "never set")
            fs:SetText("Delve")
            local width, height = fs:GetWidth(), fs:GetHeight()
            near(below:GetTop(), fs:GetTop() - height, "text")
            fs:SetText("")
            check_empty(fs, 1, "empty")
            near(below:GetTop(), fs:GetTop() - 1, "empty")
            fs:SetText("Delve")
            near(fs:GetWidth(), width, "text again width")
            near(fs:GetHeight(), height, "text again height")
            near(below:GetTop(), fs:GetTop() - height, "text again")
            "#,
        )
        .unwrap();
}

/// ClearText is a FontString method on every client with a uiobjects list;
/// Wrath is INFERRED.
#[test]
fn clear_text_reads_like_empty_text_and_belongs_to_font_strings_only() {
    env()
        .exec(
            r##"
            local cleared, empty = make(), make()
            for _, fs in ipairs({ cleared, empty }) do
                fs:SetWidth(20)
                fs:SetWordWrap(false)
                fs:SetText("Delve Delve Delve")
                assert(fs:IsTruncated() == true, "control")
            end
            assert(select("#", cleared:ClearText()) == 0)
            empty:SetText("")
            assert(cleared:GetText() == empty:GetText(), tostring(cleared:GetText()))
            assert(cleared:IsTruncated() == false)
            for _, kind in ipairs({ "Frame", "Button", "EditBox", "MessageFrame",
                "SimpleHTML", "GameTooltip" }) do
                assert(CreateFrame(kind).ClearText == nil, kind)
            end
            assert(Parent:CreateTexture().ClearText == nil, "Texture")
            "##,
        )
        .unwrap();
}

#[test]
fn clear_text_removes_the_drawn_glyphs() {
    let env = env();
    env.set_screen_size(1024.0, 768.0);
    env.exec(
        r#"
        local root = CreateFrame("Frame", "DrawnRoot", UIParent)
        root:SetSize(200, 40)
        root:SetPoint("CENTER")
        local text = root:CreateFontString("DrawnText", "OVERLAY")
        text:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        text:SetPoint("CENTER")
        text:SetText("Delve")
        assert(text:GetRect())
        "#,
    )
    .unwrap();
    assert!(drawn_glyph_vertices(&env) > 0, "control");
    env.exec("DrawnText:ClearText(); DrawnText:GetRect()")
        .unwrap();
    assert_eq!(drawn_glyph_vertices(&env), 0);
}

fn drawn_glyph_vertices(env: &WowLuaEnv) -> usize {
    let mut fonts = WowFontSystem::new_without_casc();
    let mut glyphs = GlyphAtlas::new();
    let sim = env.state().borrow();
    let buckets = [vec![sim.widgets.get_id_by_name("DrawnText").unwrap()]];
    let params = RegistryQuadBatchParams::new(&sim.widgets, (1024.0, 768.0), &buckets)
        .root_name(Some("DrawnRoot"))
        .text_ctx(Some((&mut fonts, &mut glyphs)));
    build_quad_batch_for_registry(params)
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .count()
}
