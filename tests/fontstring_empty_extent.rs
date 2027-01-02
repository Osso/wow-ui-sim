//! A FontString is at least 1 UI unit wide and high, without text and with a
//! smaller explicit size (docs/specs/rectangle-geometry-queries.md, answers 217
//! and 219).

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use sim_gui::render::GlyphAtlas;
use sim_gui::render::shader::GLYPH_ATLAS_TEX_INDEX;
use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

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

#[test]
fn an_explicit_size_below_one_reads_as_one() {
    env()
        .exec(
            r#"
            for _, size in ipairs({ 0.5, -5 }) do
                local fs = make()
                fs:SetSize(size, size)
                check_empty(fs, 1, "size " .. size)
                near(fs:GetWidth(true), 1, "GetWidth(true) " .. size)
                near(fs:GetHeight(true), 1, "GetHeight(true) " .. size)
                check_rect(fs, Parent:GetLeft() + 10, Parent:GetTop() - 11, "size " .. size)
                fs:SetText("Delve")
                near(fs:GetWidth(), 1, "with text " .. size)
                near(fs:GetWidth(true), 1, "with text GetWidth(true) " .. size)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn formatted_text_keeps_an_explicit_size_below_one() {
    env()
        .exec(
            r#"
            for _, size in ipairs({ 0.5, -5 }) do
                local fs = make()
                fs:SetText("Delve")
                fs:SetWidth(size)
                fs:SetHeight(size)
                for _, text in ipairs({ "Delve", "Delve Delve" }) do
                    fs:SetFormattedText("%s", text)
                    near(fs:GetWidth(), 1, text .. " GetWidth " .. size)
                    near(fs:GetHeight(), 1, text .. " GetHeight " .. size)
                end
            end
            local wide = make()
            wide:SetSize(50, 0.5)
            near(wide:GetWidth(), 50, "width beside a low height")
            near(wide:GetHeight(), 1, "low height")
            "#,
        )
        .unwrap();
}

#[test]
fn two_anchors_give_the_size_without_the_minimum() {
    env()
        .exec(
            r#"
            for offset, size in pairs({ [0.5] = 0.5, [-20] = 0, [40] = 40 }) do
                local fs = make()
                fs:SetPoint("BOTTOMRIGHT", Parent, "TOPLEFT", 10 + offset, -10 - offset)
                near(fs:GetWidth(), size, offset .. " GetWidth")
                near(fs:GetHeight(), size, offset .. " GetHeight")
                assert(fs:IsRectValid(), offset .. " IsRectValid")
                near(fs:GetWidth(true), math.max(size, 1), offset .. " GetWidth(true)")
                near(fs:GetHeight(true), 1, offset .. " GetHeight(true) without text")
                fs:SetSize(70, 30)
                near(fs:GetWidth(), size, offset .. " anchors over explicit width")
                near(fs:GetHeight(), size, offset .. " anchors over explicit height")
                near(fs:GetWidth(true), 70, offset .. " explicit width")
                near(fs:GetHeight(true), 30, offset .. " explicit height")
            end
            "#,
        )
        .unwrap();
}

#[test]
fn raw_getters_read_the_anchor_width_and_never_the_anchor_height() {
    env()
        .exec(
            r#"
            local function words()
                local fs = make()
                fs:SetText("Delve Delve Delve Delve")
                return fs
            end
            local one = words()
            local line, text = one:GetStringHeight(), one:GetStringWidth()
            near(one:GetWidth(true), text, "one anchor width")
            near(one:GetHeight(true), line, "one anchor height")
            local pair = words()
            pair:SetPoint("TOPRIGHT", Parent, "TOPLEFT", 10 + text / 2, -10)
            near(pair:GetWidth(true), text / 2, "TOPLEFT + TOPRIGHT width")
            assert(pair:GetHeight(true) > line, "TOPLEFT + TOPRIGHT wraps")
            local tall = words()
            tall:SetPoint("BOTTOMLEFT", Parent, "TOPLEFT", 10, -90)
            near(tall:GetWidth(true), text, "TOP + BOTTOM width")
            near(tall:GetHeight(true), line, "TOP + BOTTOM height")
            local inverted = words()
            inverted:SetPoint("TOPRIGHT", Parent, "TOPLEFT", -20, -10)
            near(inverted:GetWidth(true), 1, "inverted width")
            assert(inverted:GetHeight(true) > line, "inverted height at width 1")
            "#,
        )
        .unwrap();
}

/// Clean-room answer 684 (Retail and Forever): one nil, not an empty string.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn empty_text_of_font_strings_and_buttons_reads_nil() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function readsNil(object) return select('#', object:GetText()) == 1 and object:GetText() == nil end
        local frame = CreateFrame('Frame', nil, UIParent)
        local label = frame:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        local plain = CreateFrame('Button', nil, UIParent)
        local template = CreateFrame('Button', nil, UIParent, 'UIPanelButtonTemplate')
        for _, object in ipairs({label, plain, template}) do
            assert(readsNil(object), 'never set')
            object:SetText('')
            assert(readsNil(object), 'empty')
            object:SetText('word')
            assert(object:GetText() == 'word')
            object:SetText('')
            assert(readsNil(object), 'emptied')
        end
        label:SetText('word')
        label:SetText(nil)
        assert(readsNil(label), 'nil')
        local box = CreateFrame('EditBox', nil, UIParent)
        box:SetFontObject('GameFontNormal')
        box:SetText('')
        assert(box:GetText() == '', 'an edit box keeps its empty string')
    "#,
    )
    .unwrap();
}
