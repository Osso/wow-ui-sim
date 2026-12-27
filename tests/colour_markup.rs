//! Color escapes of texts (docs/specs/colour-markup.md). Wrath is not
//! here: it has no evidence for `|cn`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::strip_markup_with_colors;

const GREEN: [u8; 3] = [0x19, 0xff, 0x19];
const POOR: [u8; 3] = [0x9d, 0x9d, 0x9d];
const EPIC: [u8; 3] = [0xa3, 0x35, 0xee];

type Painted = Vec<(String, Option<[u8; 3]>)>;

/// The visible text of a FontString cut at its color changes.
fn painted(env: &WowLuaEnv, text: &str) -> Painted {
    let overrides = env.state().borrow().widgets.item_quality_overrides;
    let (visible, changes) = strip_markup_with_colors(text, &overrides);
    let chars: Vec<char> = visible.chars().collect();
    let mut cuts = vec![(0, None)];
    cuts.extend(changes.iter().map(|change| {
        let rgb = change.rgba.map(|[r, g, b, _]| [r, g, b]);
        (change.scalar_position, rgb)
    }));
    cuts.iter()
        .enumerate()
        .map(|(index, &(start, color))| {
            let end = cuts.get(index + 1).map_or(chars.len(), |next| next.0);
            (chars[start..end].iter().collect::<String>(), color)
        })
        .filter(|(text, _)| !text.is_empty())
        .collect()
}

fn segments(expected: &[(&str, Option<[u8; 3]>)]) -> Painted {
    expected
        .iter()
        .map(|&(text, color)| (text.to_owned(), color))
        .collect()
}

#[test]
fn a_row_name_colors_its_span_and_a_name_without_a_row_stays_as_text() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(
        painted(&env, "a |cnGREEN_FONT_COLOR:b|r c"),
        segments(&[("a ", None), ("b", Some(GREEN)), (" c", None)])
    );
    for rejected in ["DOES_NOT_EXIST", "green_font_color"] {
        assert_eq!(
            painted(&env, &format!("|cn{rejected}:x|r y")),
            segments(&[(&format!("|cn{rejected}:x"), None), (" y", None)])
        );
    }
    // INFERRED: the `|r` after a rejected name still closes the outer color.
    assert_eq!(
        painted(&env, "|cnGREEN_FONT_COLOR:a|cnNOPE:b|r c"),
        segments(&[("a|cnNOPE:b", Some(GREEN)), (" c", None)])
    );
}

#[test]
fn an_item_quality_name_takes_the_low_byte_of_its_decimal_prefix() {
    let env = WowLuaEnv::new().unwrap();
    for (name, color) in [
        ("IQ4", EPIC),
        ("IQ4x", EPIC),
        ("IQx", POOR),
        ("IQ256", POOR),
    ] {
        assert_eq!(
            painted(&env, &format!("|cn{name}:x|r")),
            segments(&[("x", Some(color))]),
            "{name}"
        );
    }
    for name in ["IQ9", "IQ-1", "IQ"] {
        assert_eq!(
            painted(&env, &format!("|cn{name}:x|r")),
            segments(&[(&format!("|cn{name}:x"), None)]),
            "{name}"
        );
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn quality_8_reads_override_7_until_it_is_removed() {
    let env = WowLuaEnv::new().unwrap();
    let token = [("x", Some([0x00, 0xcc, 0xff]))];
    assert_eq!(painted(&env, "|cnIQ8:x|r"), segments(&token));
    env.exec("C_ColorOverrides.SetColorOverride(7, { r = 0, g = 1, b = 0, a = 1 })")
        .unwrap();
    assert_eq!(
        painted(&env, "|cnIQ8:x|r"),
        segments(&[("x", Some([0, 255, 0]))])
    );
    // A row name does not read the override store.
    assert_eq!(
        painted(&env, "|cnITEM_WOW_TOKEN_COLOR:x|r"),
        segments(&token)
    );
    env.exec("C_ColorOverrides.RemoveColorOverride(7)").unwrap();
    assert_eq!(painted(&env, "|cnIQ8:x|r"), segments(&token));
}

#[test]
fn capital_color_codes_read_as_the_small_ones() {
    let env = WowLuaEnv::new().unwrap();
    let red = segments(&[("a", Some([255, 0, 0])), (" b", None)]);
    for text in [
        "|cffff0000a|r b",
        "|CFFFF0000a|R b",
        "|CffFF0000a|r b",
        "|cffff0000a|R b",
    ] {
        assert_eq!(painted(&env, text), red, "{text}");
    }
    for text in ["|CNGREEN_FONT_COLOR:a|R", "|CnGREEN_FONT_COLOR:a|r"] {
        assert_eq!(
            painted(&env, text),
            segments(&[("a", Some(GREEN))]),
            "{text}"
        );
    }
}

// The reader rejects the code (answer 371). INFERRED: its characters are drawn.
#[test]
fn a_color_code_without_eight_hex_digits_stays_as_text() {
    let env = WowLuaEnv::new().unwrap();
    for rejected in ["|CFFGG0000a", "|cFFGG0000a", "|CFF00", "|cFF00", "|C", "|c"] {
        assert_eq!(
            painted(&env, &format!("{rejected}|r b")),
            segments(&[(rejected, None), (" b", None)])
        );
    }
}

#[test]
fn capital_color_codes_take_no_width_and_stay_in_get_text() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local text = CreateFrame("Frame"):CreateFontString()
            text:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            local function width(markup)
                text:SetText(markup)
                assert(text:GetText() == markup, text:GetText())
                return text:GetStringWidth()
            end
            local small = width("|cffff0000a|r")
            assert(small > 0 and width("|CFFFF0000a|R") == small)
            assert(width("|CFFGG0000a|R") > small)
            "#,
        )
        .unwrap();
}

/// The glyph colors of a FontString with `markup`.
#[cfg(feature = "gui")]
fn drawn_colors(env: &WowLuaEnv, markup: &str) -> Vec<[f32; 4]> {
    use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
    use wow_ui_sim::render::{GlyphAtlas, WowFontSystem};

    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!(
        r#"
        local frame = CreateFrame("Frame", "ColorMarkupProbe", UIParent)
        frame:SetSize(200, 40)
        frame:SetPoint("CENTER")
        local text = frame:CreateFontString("ColorMarkupProbeText", "OVERLAY")
        text:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        text:SetPoint("CENTER")
        text:SetText({markup:?})
        assert(text:GetText() == {markup:?})
        assert(text:GetRect())
        "#
    ))
    .unwrap();
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let sim = env.state().borrow();
    let text = sim.widgets.get_id_by_name("ColorMarkupProbeText").unwrap();
    let buckets = [vec![text]];
    let params = RegistryQuadBatchParams::new(&sim.widgets, (1600.0, 1200.0), &buckets)
        .root_name(Some("ColorMarkupProbe"))
        .text_ctx(Some((&mut fonts, &mut glyphs)));
    let colors: Vec<[f32; 4]> = build_quad_batch_for_registry(params)
        .vertices
        .into_iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.color)
        .collect();
    assert!(!colors.is_empty(), "no glyph was drawn");
    colors
}

#[cfg(feature = "gui")]
#[test]
fn the_renderer_draws_a_capital_color_code() {
    let colors = drawn_colors(&WowLuaEnv::new().unwrap(), "|CFFFF0000a|R");
    assert!(
        colors.iter().all(|&color| color == [1.0, 0.0, 0.0, 1.0]),
        "{colors:?}"
    );
}

#[cfg(all(
    feature = "gui",
    any(feature = "client-retail", feature = "client-wowforever")
))]
#[test]
fn the_renderer_draws_an_overridden_quality_and_get_text_keeps_the_markup() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("C_ColorOverrides.SetColorOverride(4, { r = 0, g = 1, b = 0, a = 1 })")
        .unwrap();
    let colors = drawn_colors(&env, "|cnIQ4:Sword|r");
    assert!(
        colors.iter().all(|&color| color == [0.0, 1.0, 0.0, 1.0]),
        "{colors:?}"
    );
}

/// Retail and PTR are the clients where a plain `AddLine` colors the markup.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
mod tooltip_lines {
    use super::{GREEN, Painted, WowLuaEnv, segments};

    const BASE: [u8; 3] = [51, 102, 153];

    fn line(env: &WowLuaEnv, text: &str) -> Painted {
        env.exec(&format!(
            "GameTooltip:ClearLines(); GameTooltip:AddLine({text:?}, 0.2, 0.4, 0.6)"
        ))
        .unwrap();
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
        state.tooltips.get(&id).unwrap().lines[0]
            .left_segments
            .iter()
            .map(|segment| {
                let (r, g, b) = segment.color;
                let rgb = [r, g, b].map(|channel| (channel * 255.0).round() as u8);
                (segment.text.clone(), Some(rgb))
            })
            .collect()
    }

    #[test]
    fn a_changed_lua_global_has_no_effect_on_a_name() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            GREEN_FONT_COLOR = { r = 1, g = 0, b = 0 }
            ONLY_A_GLOBAL_COLOR = { r = 1, g = 0, b = 0 }
            "#,
        )
        .unwrap();
        assert_eq!(
            line(&env, "|cnGREEN_FONT_COLOR:b|r c"),
            segments(&[("b", Some(GREEN)), (" c", Some(BASE))])
        );
        assert_eq!(
            line(&env, "|cnONLY_A_GLOBAL_COLOR:b|r c"),
            segments(&[("|cnONLY_A_GLOBAL_COLOR:b", Some(BASE)), (" c", Some(BASE))])
        );
    }

    #[test]
    fn an_owned_battle_pet_link_has_its_quality_color() {
        let env = WowLuaEnv::new().unwrap();
        let link: String = env
            .eval(
                r#"
                for _, id in ipairs(C_PetJournal.GetOwnedPetIDs()) do
                    local link = C_PetJournal.GetBattlePetLink(id)
                    if link and link:find("^|cnIQ3:") then
                        return link
                    end
                end
                error("no owned pet of rare quality")
                "#,
            )
            .unwrap();
        let superior = [0x00, 0x70, 0xdd];
        let painted = line(&env, &link);
        assert_eq!(painted.len(), 1, "{painted:?}");
        assert_eq!(painted[0].1, Some(superior));
        assert!(painted[0].0.starts_with("|Hbattlepet:"), "{painted:?}");
    }
}
