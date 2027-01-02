//! Line height of a FontString: the face height rounded to physical pixels, or
//! the exact font height after a changed `SetTextHeight` (answer 211).

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

fn env_at(screen_height: f32) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    env.set_display_size(screen_height * 4.0 / 3.0, screen_height)
        .unwrap();
    env
}

// Two lines of FRIZQT 12 fit if 2 x P <= height x H / 768, P = round(12 x H / 768).
#[test]
fn two_lines_fit_by_physical_pixels() {
    let cases = [
        (768.0, 12.0, [false, true, true]),
        (900.0, 14.0, [false, true, true]),
        (1080.0, 17.0, [false, false, true]),
        (1440.0, 23.0, [false, false, true]),
        (2160.0, 34.0, [false, false, true]),
    ];
    for (screen, pixels, [at_22, at_24, at_29]) in cases {
        env_at(screen)
            .exec(&format!(
                r#"
                local fs = CreateFrame('Frame'):CreateFontString()
                fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
                fs:SetWidth(200)
                fs:SetText('first\nsecond')
                local unit = 768 / {screen}
                local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
                near(fs:GetLineHeight(), {pixels} * unit)
                near(fs:GetStringHeight(), 2 * {pixels} * unit)
                for height, fits in pairs({{ [22] = {at_22}, [24] = {at_24}, [29] = {at_29} }}) do
                    fs:SetHeight(height)
                    assert(fs:IsTruncated() == not fits, 'height ' .. height)
                end
                fs:SetMaxLines(2)
                fs:SetHeight(22)
                assert(not fs:IsTruncated(), 'two lines are permitted by maxLines')
            "#
            ))
            .unwrap();
    }
}

#[test]
fn a_changed_set_text_height_turns_pixel_rounding_off_for_good() {
    env_at(768.0)
        .exec(
            r#"
            local fs = CreateFrame('Frame'):CreateFontString()
            local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
            fs:SetFont('Fonts\\FRIZQT__.TTF', 13.2)
            fs:SetText('a\nb')
            near(fs:GetLineHeight(), 13)
            fs:SetTextHeight(13.2)
            near(fs:GetLineHeight(), 13)
            fs:SetTextHeight(13.4)
            near(fs:GetLineHeight(), 13.4)
            fs:SetFont('Fonts\\FRIZQT__.TTF', 13.2)
            near(fs:GetLineHeight(), 13.2)
            fs:SetTextScale(2)
            near(fs:GetLineHeight(), 13.2)
            near(fs:GetStringHeight(), 2 * 13.2)
        "#,
        )
        .unwrap();
}

// The spacing has no text scale (answer 213): P = 16 x 1.5 = 24, S = 6, not 9.
#[test]
fn the_text_scale_does_not_apply_to_the_spacing() {
    env_at(768.0)
        .exec(
            r#"
            local fs = CreateFrame('Frame'):CreateFontString()
            fs:SetFont('Fonts\\FRIZQT__.TTF', 16)
            fs:SetText('a\nb')
            fs:SetTextScale(1.5)
            fs:SetSpacing(6)
            local height = fs:GetStringHeight()
            assert(math.abs(height - 54) < .001, height)
        "#,
        )
        .unwrap();
}

// With maxLines the permitted height is maxLines x (P + e x ceil(s)) pixels.
// e = 0.5, font 16, spacing 1: P = 8, S = 1, 3 x 8.5 pixels hold two lines.
// The equal `SetWidth` clears the stored height (answer 286 a).
#[test]
fn max_lines_permits_a_height_with_the_spacing_scaled_after_rounding() {
    env_at(768.0)
        .exec(
            r#"
            local parent = CreateFrame('Frame', nil, UIParent)
            parent:SetScale(0.5)
            local fs = parent:CreateFontString()
            fs:SetFont('Fonts\\FRIZQT__.TTF', 16)
            fs:SetWidth(200)
            fs:SetSpacing(1)
            fs:SetText('a\nb\nc')
            local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
            near(fs:GetStringHeight(), 52)
            fs:SetMaxLines(3)
            fs:SetWidth(200)
            near(fs:GetStringHeight(), 34)
        "#,
        )
        .unwrap();
}

const FIVE_LINES: &str = r#"
local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
local function five_lines(anchored)
    local fs = CreateFrame('Frame', nil, UIParent):CreateFontString()
    if anchored then fs:SetPoint('CENTER', UIParent) end
    fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
    fs:SetWidth(200)
    fs:SetText('a\na\na\na\na')
    near(fs:GetHeight(), 60)
    return fs
end
"#;

// Answer 286 (a), case 1: the resolve in `GetHeight` clears the string height,
// so the next read counts the new limit; the rectangle keeps five lines.
#[test]
fn a_resolve_lets_the_string_height_follow_a_later_line_limit() {
    let case = r#"
        local fs = five_lines(true)
        fs:SetMaxLines(1)
        near(fs:GetStringHeight(), 12)
        near(fs:GetHeight(), 60)
    "#;
    env_at(768.0).exec(&format!("{FIVE_LINES}{case}")).unwrap();
}

// Answer 286 (a): the next resolve measures with the new limit.
#[test]
fn the_next_resolve_measures_with_the_new_line_limit() {
    let case = r#"
        local fs = five_lines(true)
        fs:SetMaxLines(1)
        fs:SetPoint('CENTER', UIParent, 1, 0)
        near(fs:GetHeight(), 12)
    "#;
    env_at(768.0).exec(&format!("{FIVE_LINES}{case}")).unwrap();
}

// Answer 286 (a): inline textures that are not at the top make the client measure again
// after the resolve, so the string height keeps the old limit.
#[test]
fn inline_textures_keep_the_string_height_under_a_later_line_limit() {
    let case = r#"
        for justify, lines in pairs({ TOP = 1, MIDDLE = 5, BOTTOM = 5 }) do
            local fs = five_lines(true)
            fs:SetJustifyV(justify)
            fs:SetText('a|TInterface\\Icons\\Temp:12|t\na\na\na\na')
            fs:GetHeight()
            fs:SetMaxLines(1)
            local height = fs:GetStringHeight()
            assert(height >= 12 * lines and height < 12 * lines + 4, justify .. ' ' .. height)
        end
    "#;
    env_at(768.0).exec(&format!("{FIVE_LINES}{case}")).unwrap();
}

const LIMIT_AFTER_RESOLVE: &str = r#"
local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
function CheckLimitAfterResolve(parent, before_limit)
    local fs = parent:CreateFontString()
    fs:SetPoint('CENTER', UIParent)
    fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
    fs:SetWidth(200)
    fs:SetText('a\na\na\na\na')
    near(fs:GetHeight(), 60)
    if before_limit then before_limit(parent) end
    fs:SetMaxLines(1)
    near(fs:GetStringHeight(), 12)
    near(fs:GetHeight(), 60)
end
function SizedParent()
    local parent = CreateFrame('Frame', nil, UIParent)
    parent:SetPoint('CENTER')
    parent:SetSize(10, 10)
    return parent
end
function ResolvedParent()
    local parent = SizedParent()
    assert(parent:GetRect())
    return parent
end
"#;

/// A later line limit keeps the resolved rectangle of a text anchored to UIParent
/// (answer 201 d), for each state of its parent.
fn check_limit_after_resolve(case: &str) {
    env_at(768.0)
        .exec(&format!("{LIMIT_AFTER_RESOLVE}{case}"))
        .unwrap();
}

#[test]
fn a_line_limit_keeps_the_rect_under_an_unresolved_parent() {
    check_limit_after_resolve("CheckLimitAfterResolve(CreateFrame('Frame', nil, UIParent))");
}

#[test]
fn a_line_limit_keeps_the_rect_under_ui_parent() {
    check_limit_after_resolve("CheckLimitAfterResolve(UIParent)");
}

#[test]
fn a_line_limit_keeps_the_rect_under_a_parent_without_parent() {
    check_limit_after_resolve("CheckLimitAfterResolve(CreateFrame('Frame'))");
}

#[test]
fn a_line_limit_keeps_the_rect_under_a_sized_parent() {
    check_limit_after_resolve("CheckLimitAfterResolve(SizedParent())");
}

#[test]
fn a_line_limit_keeps_the_rect_after_a_query_of_the_sized_parent() {
    check_limit_after_resolve(
        "CheckLimitAfterResolve(SizedParent(), function(parent) parent:GetRect() end)",
    );
}

#[test]
fn a_line_limit_keeps_the_rect_after_a_query_of_the_unresolved_parent() {
    check_limit_after_resolve(
        "CheckLimitAfterResolve(CreateFrame('Frame', nil, UIParent), function(parent) parent:GetRect() end)",
    );
}

// Answer 372 (b): a move or a new size of the parent does not reach a text that is
// anchored to UIParent.
#[test]
fn a_line_limit_keeps_the_rect_after_a_parent_move() {
    check_limit_after_resolve(
        "CheckLimitAfterResolve(ResolvedParent(), function(parent) parent:SetPoint('CENTER', 50, 20) end)",
    );
}

#[test]
fn a_line_limit_keeps_the_rect_after_a_parent_resize() {
    check_limit_after_resolve(
        "CheckLimitAfterResolve(ResolvedParent(), function(parent) parent:SetWidth(80) end)",
    );
}

const LIMIT_BEFORE_RESOLVE: &str = r#"
function CheckLimitBeforeResolve(change, anchor_to_parent)
    local parent = CreateFrame('Frame', nil, UIParent)
    parent:SetPoint('CENTER')
    parent:SetSize(200, 100)
    assert(parent:GetRect())
    local fs = parent:CreateFontString()
    fs:SetPoint('TOP', anchor_to_parent and parent or UIParent)
    fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
    fs:SetWidth(200)
    fs:SetText('a\na\na\na\na')
    assert(math.abs(fs:GetHeight() - 60) < .001, fs:GetHeight())
    change(parent)
    fs:SetMaxLines(1)
    assert(math.abs(fs:GetHeight() - 12) < .001, fs:GetHeight())
end
"#;

/// The change makes the rectangle of the text invalid (answer 372 b), so the next
/// resolve measures with the new limit (INFERRED from answer 286 a).
fn check_limit_before_resolve(case: &str) {
    env_at(768.0)
        .exec(&format!("{LIMIT_BEFORE_RESOLVE}{case}"))
        .unwrap();
}

#[test]
fn a_line_limit_counts_after_a_move_of_the_anchor_parent() {
    check_limit_before_resolve(
        "CheckLimitBeforeResolve(function(parent) parent:SetPoint('CENTER', 50, 20) end, true)",
    );
}

#[test]
fn a_line_limit_counts_after_a_resize_of_the_anchor_parent() {
    check_limit_before_resolve(
        "CheckLimitBeforeResolve(function(parent) parent:SetWidth(80) end, true)",
    );
}

#[test]
fn a_line_limit_counts_after_a_scale_change_of_the_parent() {
    check_limit_before_resolve(
        r#"
        for _, anchor_to_parent in ipairs({ true, false }) do
            CheckLimitBeforeResolve(function(parent) parent:SetScale(.5) end, anchor_to_parent)
        end
    "#,
    );
}

// Answer 286 (a), cases 2 and 3: a height read without a rectangle, or after the
// last resolve, stays until a clear such as an equal `SetWidth`.
#[test]
fn a_stored_string_height_ignores_a_later_line_limit() {
    let case = r#"
        for _, anchored in ipairs({ false, true }) do
            local fs = five_lines(anchored)
            if anchored then near(fs:GetStringHeight(), 60) end
            fs:SetMaxLines(1)
            near(fs:GetStringHeight(), 60)
            near(fs:GetHeight(), 60)
        end
        local fs = five_lines(false)
        fs:SetMaxLines(1)
        fs:SetWidth(200)
        near(fs:GetStringHeight(), 12)
    "#;
    env_at(768.0).exec(&format!("{FIVE_LINES}{case}")).unwrap();
}

// Answer 288: the stored height is in screen pixels. At scale 1.02 the face
// stays 12 pixels, at 1.1 it is 13 pixels and the text is measured again.
#[test]
fn a_scale_change_measures_again_only_for_another_face_size() {
    env_at(768.0)
        .exec(
            r#"
            local parent = CreateFrame('Frame', nil, UIParent)
            local fs = parent:CreateFontString()
            fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
            fs:SetText('a')
            local function near(a, b) assert(math.abs(a - b) < .001, a .. ' vs ' .. b) end
            near(fs:GetStringHeight(), 12)
            parent:SetScale(1.02)
            near(fs:GetStringHeight(), 12 / 1.02)
            parent:SetScale(1.1)
            near(fs:GetStringHeight(), 13 / 1.1)
            fs:SetTextHeight(13.2)
            near(fs:GetStringHeight(), 13.2)
        "#,
        )
        .unwrap();
}

// Answer 216 (d): SetTextToFit stores no height. At text scale 1.5 an exact line
// is the font height 16, and a pixel line is 16 x 1.5 = 24.
#[test]
fn set_text_to_fit_leaves_the_height_to_the_text() {
    env_at(768.0).exec(TEXT_TO_FIT_HEIGHTS).unwrap();
}

const TEXT_TO_FIT_HEIGHTS: &str = r#"
local friz = 'Fonts\\FRIZQT__.TTF'
-- SetTextHeight(16) changes a font of 12 and not a font of 16.
for _, case in ipairs({ { font = 12, line = 16 }, { font = 16, line = 24 } }) do
    local fs = CreateFrame('Frame'):CreateFontString()
    fs:SetFont(friz, case.font)
    fs:SetTextHeight(16)
    fs:SetTextScale(1.5)
    fs:SetSpacing(6)
    local function near(height)
        assert(math.abs(fs:GetHeight() - height) < .001, fs:GetHeight() .. ' vs ' .. height)
    end
    fs:SetTextToFit('')
    fs:SetTextToFit('a')
    near(case.line)
    fs:SetTextToFit('a\nb')
    near(2 * case.line + 6)
    assert(math.abs(fs:GetStringHeight() - fs:GetHeight()) < .001, fs:GetStringHeight())
    fs:SetHeight(50)
    fs:SetTextToFit('a')
    near(50)
end
"#;

// Answers 266 and 277 (e): natively only a FontString has SetTextToFit, and an
// EditBox has no SetFormattedText. The stock buttons get SetTextToFit from a mixin.
#[test]
fn only_a_font_string_has_set_text_to_fit_and_an_edit_box_has_no_formatted_text() {
    env_at(768.0)
        .exec(
            r#"
            local fs = CreateFrame('Frame'):CreateFontString()
            assert(fs.SetTextToFit and fs.SetFormattedText)
            for _, kind in ipairs({ 'Frame', 'Button', 'EditBox', 'SimpleHTML' }) do
                assert(CreateFrame(kind).SetTextToFit == nil, kind)
            end
            assert(CreateFrame('EditBox').SetFormattedText == nil)
            local FitMixin = { SetTextToFit = function(self, text) self:SetText(text) end }
            local button = Mixin(CreateFrame('Button'), FitMixin)
            button:SetTextToFit('Create')
            assert(button:GetText() == 'Create')
            button:SetFormattedText('%s %d', 'Create', 2)
            assert(button:GetText() == 'Create 2')
        "#,
        )
        .unwrap();
}

// XML `smoothScaling` calls the setter in every profile (answer 213): `true`
// gives the exact font height, `false` keeps the rounded face height.
#[test]
fn xml_smooth_scaling_turns_pixel_rounding_off_in_every_profile() {
    let env = env_at(768.0);
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("ScalingFixture.toc");
    std::fs::write(&toc, "## Title: ScalingFixture\nfixture.xml\n").unwrap();
    std::fs::write(
        directory.path().join("fixture.xml"),
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
          <FontString name="ExactLineTemplate" virtual="true" smoothScaling="true"/>
          <Frame name="ScalingOrdinary"><Layers><Layer>
            <FontString parentKey="Exact" smoothScaling="true"/>
            <FontString parentKey="Snapped" smoothScaling="false"/>
          </Layer></Layers></Frame>
        </Ui>
    "#,
    )
    .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        local template = ScalingOrdinary:CreateFontString(nil, 'ARTWORK', 'ExactLineTemplate')
        for fs, height in pairs({ [ScalingOrdinary.Exact] = 13.2,
                [ScalingOrdinary.Snapped] = 13, [template] = 13.2 }) do
            fs:SetFont('Fonts\\FRIZQT__.TTF', 13.2)
            assert(math.abs(fs:GetLineHeight() - height) < .001, fs:GetLineHeight())
        end
    "#,
    )
    .unwrap();
}

// EditBox auto height (answer 213): string height and vertical insets; a newline
// at the end adds one line without spacing; an empty string takes one line.
#[test]
fn a_multiline_editbox_takes_its_height_from_the_string_and_the_insets() {
    env_at(768.0)
        .exec(
            r#"
            local box = CreateFrame('EditBox', nil, UIParent)
            box:SetMultiLine(true)
            box:SetWidth(200)
            box:SetPoint('CENTER')
            box:SetFont('Fonts\\FRIZQT__.TTF', 12, '')
            box:SetSpacing(3)
            box:SetText('a')
            box:SetTextInsets(0, 0, 5, 7)
            for _, case in ipairs({ { 'a', 24 }, { 'a\nb', 39 }, { 'a\n', 36 },
                    { '\n', 36 }, { '', 24 } }) do
                box:SetText(case[1])
                assert(math.abs(box:GetHeight() - case[2]) < .001,
                    case[1] .. ': ' .. box:GetHeight())
            end
        "#,
        )
        .unwrap();
}

// The automatic height wraps at the drawn content width, which is narrower than
// the EditBox by its side padding of 4 units each.
#[test]
fn a_multiline_editbox_height_wraps_at_the_drawn_width() {
    env_at(768.0)
        .exec(
            r#"
            local probe = CreateFrame('Frame'):CreateFontString()
            probe:SetFont('Fonts\\FRIZQT__.TTF', 12)
            probe:SetText('mmmm mmmm')
            local width = probe:GetStringWidth()
            local box = CreateFrame('EditBox', nil, UIParent)
            box:SetMultiLine(true)
            box:SetPoint('CENTER')
            box:SetFont('Fonts\\FRIZQT__.TTF', 12, '')
            box:SetText('mmmm mmmm')
            for added, height in pairs({ [4] = 24, [10] = 12 }) do
                box:SetWidth(width + added)
                assert(math.abs(box:GetHeight() - height) < .001, added .. ': ' .. box:GetHeight())
            end
        "#,
        )
        .unwrap();
}

// The automatic height of an EditBox follows SetFont, SetFontObject and a
// change of the linked Font object. SetFont ends that link for the font.
#[test]
fn a_multiline_editbox_height_follows_a_font_change() {
    env_at(768.0).exec(EDIT_BOX_FONT_CHANGES).unwrap();
}

const EDIT_BOX_FONT_CHANGES: &str = r#"
local friz = 'Fonts\\FRIZQT__.TTF'
local function font(name, height)
    local object = CreateFont(name)
    object:SetFont(friz, height, '')
    return object
end
local box = CreateFrame('EditBox', nil, UIParent)
box:SetMultiLine(true)
box:SetWidth(200)
box:SetPoint('CENTER')
box:SetFont(friz, 12, '')
box:SetText('a')
local function near(height)
    assert(math.abs(box:GetHeight() - height) < .001, box:GetHeight() .. ' vs ' .. height)
end
near(12)
box:SetFont(friz, 20, '')
near(20)
local linked = font('EditHeightFont', 14)
box:SetFontObject(linked)
near(14)
linked:SetFont(friz, 18, '')
near(18)
box:SetFont(friz, 16, '')
linked:SetFont(friz, 22, '')
near(16)
box:SetFontObject(font('OtherEditHeightFont', 15))
near(15)
"#;

// The line height in pixels and the padding depend on the screen.
#[test]
fn a_multiline_editbox_height_follows_a_screen_change() {
    let env = env_at(768.0);
    env.exec(
        r#"
        local box = CreateFrame('EditBox', 'ScreenHeightBox', UIParent)
        box:SetMultiLine(true)
        box:SetWidth(200)
        box:SetPoint('CENTER')
        box:SetFont('Fonts\\FRIZQT__.TTF', 12, '')
        box:SetText('a')
        assert(math.abs(box:GetHeight() - 12) < .001, box:GetHeight())
    "#,
    )
    .unwrap();
    env.set_display_size(1200.0, 900.0).unwrap();
    env.exec(
        r#"
        local height = 14 * 768 / 900
        assert(math.abs(ScreenHeightBox:GetHeight() - height) < .001, ScreenHeightBox:GetHeight())
    "#,
    )
    .unwrap();
}
