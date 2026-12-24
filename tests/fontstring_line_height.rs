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
            near(fs:GetStringHeight(), 2 * 13.2 * 2)
        "#,
        )
        .unwrap();
}
