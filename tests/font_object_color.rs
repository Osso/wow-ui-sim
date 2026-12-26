//! A `<Font>` element's `<Color>` child is the text colour every FontString
//! inheriting the font starts with. It never reached the renderer: the XML
//! loader dropped the element, so `GameFontNormalSmall` and
//! `GameNormalNumberFont` answered (1, 1, 1) and FontStrings inheriting them
//! rendered white where the client draws them gold.

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;

fn assert_rgb(actual: (f64, f64, f64), expected: (f64, f64, f64), what: &str) {
    let close = |a: f64, b: f64| (a - b).abs() < 0.001;
    assert!(
        close(actual.0, expected.0) && close(actual.1, expected.1) && close(actual.2, expected.2),
        "{what}: expected {expected:?}, got {actual:?}"
    );
}

/// `NORMAL_FONT_COLOR` itself. Retail, PTR and Forever publish it from GlobalColor
/// row 1, packed 0xffffd200 (global_colors_retail.rs and
/// wowforever-1.60.1.70707/GlobalColor.tsv); literal `g=.82` fonts are unaffected.
fn normal_font_color() -> (f64, f64, f64) {
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        (1.0, 210.0 / 255.0, 0.0)
    } else {
        (1.0, 0.82, 0.0)
    }
}

/// Wrath has no `GameNormalNumberFont`; its gold number font is `NumberFontNormalYellow`.
const GOLD_NUMBER_FONT: &str = if cfg!(feature = "client-wrath") {
    "NumberFontNormalYellow"
} else {
    "GameNormalNumberFont"
};

#[test]
fn blizzard_gold_fonts_carry_their_colour_into_font_strings() {
    with_blizzard_addon_closure(
        &["Blizzard_Colors", "Blizzard_Fonts_Shared"],
        &[],
        |env, _| {
            // Wrath loads its fonts from FrameXML.
            crate::common::load_profile_framexml(env);
            env.exec(&format!("GOLD_NUMBER_FONT = {GOLD_NUMBER_FONT}"))
                .expect("gold number font");
            let (sr, sg, sb, nr, ng, nb, fr, fg, fb, hr, hg, hb, lr, lg, lb): (
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
            ) = env
                .eval(
                    r#"
                local sr, sg, sb = GameFontNormalSmall:GetTextColor()
                local nr, ng, nb = GOLD_NUMBER_FONT:GetTextColor()
                local fs = UIParent:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
                local fr, fg, fb = fs:GetTextColor()
                local hr, hg, hb = GameFontHighlightSmall:GetTextColor()
                local lr, lg, lb = GameFontNormalLarge:GetTextColor()
                return sr, sg, sb, nr, ng, nb, fr, fg, fb, hr, hg, hb, lr, lg, lb
                "#,
                )
                .expect("font colours");
            assert_rgb(
                (sr, sg, sb),
                normal_font_color(),
                "GameFontNormalSmall <Color color=NORMAL_FONT_COLOR>",
            );
            assert_rgb(
                (nr, ng, nb),
                (1.0, 0.82, 0.0),
                "gold number font <Color r=1 g=.82 b=0>",
            );
            assert_rgb(
                (fr, fg, fb),
                normal_font_color(),
                "a FontString inheriting GameFontNormalSmall",
            );
            assert_rgb(
                (hr, hg, hb),
                (1.0, 1.0, 1.0),
                "GameFontHighlightSmall <Color color=WHITE_FONT_COLOR>",
            );
            assert_rgb(
                (lr, lg, lb),
                (1.0, 0.82, 0.0),
                "GameFontNormalLarge <Color r=1.0 g=0.82 b=0>",
            );
        },
    );
}
