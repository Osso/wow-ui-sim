//! Every `<Scripts>` tag of the handler table is installed, with the argument
//! names that inline bodies read. Contract: docs/specs/xml-wrapper-w13.md.

use crate::common::wowless_loader_fixture::{load_addon, write_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-mists")]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// One handler tag on one owner type, the names its inline body reads, the
/// values a caller passes and the text the body records for them.
struct Case {
    element: &'static str,
    tag: &'static str,
    names: &'static str,
    passed: &'static str,
    recorded: &'static str,
}

const fn case(
    element: &'static str,
    tag: &'static str,
    names: &'static str,
    passed: &'static str,
    recorded: &'static str,
) -> Case {
    Case {
        element,
        tag,
        names,
        passed,
        recorded,
    }
}

const fn bare(element: &'static str, tag: &'static str) -> Case {
    case(element, tag, "", "", "")
}

const CASES: &[Case] = &[
    case(
        "ColorSelect",
        "OnColorSelect",
        "r, g, b",
        "1, 0.5, 0",
        "1 0.5 0",
    ),
    bare("Model", "OnAnimStarted"),
    bare("CinematicModel", "OnPanFinished"),
    case(
        "DressUpModel",
        "OnDressModel",
        "itemModifiedAppearanceID, invSlot, removed",
        "101, 16, false",
        "101 16 false",
    ),
    // Wrath has no `ModelScene`.
    #[cfg(not(feature = "client-wrath"))]
    case(
        "ModelScene",
        "OnDressModel",
        "itemModifiedAppearanceID, invSlot, removed",
        "7, 1, true",
        "7 1 true",
    ),
    // Wrath has no browser frames.
    #[cfg(not(feature = "client-wrath"))]
    case("Browser", "OnButtonUpdate", "action", "'back'", "back"),
    #[cfg(not(feature = "client-wrath"))]
    case("Browser", "OnError", "msg", "'refused'", "refused"),
    #[cfg(not(feature = "client-wrath"))]
    case(
        "Browser",
        "OnExternalLink",
        "url",
        "'https://a'",
        "https://a",
    ),
    #[cfg(not(feature = "client-wrath"))]
    case(
        "Checkout",
        "OnExternalLink",
        "url",
        "'https://b'",
        "https://b",
    ),
    #[cfg(not(feature = "client-wrath"))]
    case(
        "Checkout",
        "OnRequestNewSize",
        "width, height",
        "640, 480",
        "640 480",
    ),
    bare("Cooldown", "OnCooldownDone"),
    bare("EditBox", "OnCharComposition"),
    bare("MovieFrame", "OnMovieFinished"),
    // Only the Wrath `MovieFrame.xml` uses the subtitle tags.
    #[cfg(feature = "client-wrath")]
    case(
        "MovieFrame",
        "OnMovieShowSubtitle",
        "text",
        "'line'",
        "line",
    ),
    #[cfg(feature = "client-wrath")]
    bare("MovieFrame", "OnMovieHideSubtitle"),
    case("StatusBar", "OnMinMaxChanged", "min, max", "2, 9", "2 9"),
    case("Slider", "OnMinMaxChanged", "min, max", "3, 8", "3 8"),
    #[cfg(not(feature = "client-wrath"))]
    case("Frame", "OnGamePadButtonDown", "button", "'PAD1'", "PAD1"),
    #[cfg(not(feature = "client-wrath"))]
    case("Frame", "OnGamePadButtonUp", "button", "'PAD2'", "PAD2"),
    // The Mainline schema has no achievement or equipment-set tooltip tag.
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    bare("GameTooltip", "OnTooltipSetAchievement"),
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    bare("GameTooltip", "OnTooltipSetEquipmentSet"),
];

fn scripts_xml(element: &str) -> String {
    let bodies: String = CASES
        .iter()
        .filter(|case| case.element == element)
        .map(|case| {
            let separator = if case.names.is_empty() { "" } else { ", " };
            format!(
                "<{tag}>Record(\"{tag}\"{separator}{names})</{tag}>",
                tag = case.tag,
                names = case.names
            )
        })
        .collect();
    format!("<Scripts>{bodies}</Scripts>")
}

/// Per owner type: a template, a frame with its own scripts and one that
/// inherits them. `CreateFrame` from the template is the third path.
fn fixture_xml() -> String {
    let mut elements: Vec<&str> = CASES.iter().map(|case| case.element).collect();
    elements.dedup();
    let frames: String = elements
        .iter()
        .map(|element| {
            let scripts = scripts_xml(element);
            format!(
                r#"<{element} name="Tag{element}Template" virtual="true">{scripts}</{element}>
<{element} name="TagInline{element}">{scripts}</{element}>
<{element} name="TagInherited{element}" inherits="Tag{element}Template"/>"#
            )
        })
        .collect();
    format!(
        r##"<Ui><Script>
    function Record(handler, ...)
        local values = {{}}
        for index = 1, select("#", ...) do values[index] = tostring((select(index, ...))) end
        Seen = handler .. ":" .. table.concat(values, " ")
    end
</Script>{frames}</Ui>"##
    )
}

fn check_lua(case: &Case) -> String {
    let Case {
        element,
        tag,
        passed,
        recorded,
        ..
    } = case;
    let separator = if passed.is_empty() { "" } else { ", " };
    format!(
        r#"
        local created = CreateFrame("{element}", nil, UIParent, "Tag{element}Template")
        for _, frame in ipairs({{ TagInline{element}, TagInherited{element}, created }}) do
            local handler = frame:GetScript("{tag}")
            assert(handler, "{element} {tag} is not installed")
            Seen = nil
            handler(frame{separator}{passed})
            assert(Seen == "{tag}:{recorded}", "{element} {tag}: " .. tostring(Seen))
        end
        "#
    )
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

/// The installed `OnColorSelect` body runs from both setters, on a change only.
fn assert_color_select_notifies(env: &WowLuaEnv) {
    env.exec(
        r#"
        Seen = nil
        TagInlineColorSelect:SetColorRGB(0.25, 0.5, 0.75)
        assert(Seen == "OnColorSelect:0.25 0.5 0.75", tostring(Seen))
        Seen = nil
        TagInlineColorSelect:SetColorHSV(120, 1, 1)
        assert(Seen == "OnColorSelect:0 1 0", tostring(Seen))
        Seen = nil
        TagInlineColorSelect:SetColorHSV(120, 1, 1)
        assert(Seen == nil, "an unchanged color notified")
        "#,
    )
    .unwrap();
}

#[test]
fn xml_installs_every_handler_tag_with_its_argument_names() {
    test_timeout! {
        let root = tempfile::tempdir().unwrap();
        let xml = fixture_xml();
        write_addon(root.path(), "XmlHandlerTags", "", &[("tags.xml", xml.as_str())]);
        let env = load_addon(root.path(), "XmlHandlerTags");
        assert_no_lua_errors(&env);
        for case in CASES {
            env.exec(&check_lua(case))
                .unwrap_or_else(|error| panic!("{} {}: {error}", case.element, case.tag));
        }
        assert_color_select_notifies(&env);
        assert_no_lua_errors(&env);
    }
}

/// Patch 10.2.0 removed the subtitle scripts; of the simulated clients only Wrath has them.
#[test]
fn only_the_wrath_movie_frame_has_the_subtitle_scripts() {
    let env = WowLuaEnv::new().unwrap();
    let supported: (bool, bool, bool) = env
        .eval(
            r#"
            local movie = CreateFrame("MovieFrame")
            return movie:HasScript("OnMovieShowSubtitle"), movie:HasScript("OnMovieHideSubtitle"),
                movie:HasScript("OnMovieFinished")
            "#,
        )
        .unwrap();
    let wrath = cfg!(feature = "client-wrath");
    assert_eq!(supported, (wrath, wrath, true));
}

/// The solid fill that `SetColorTexture` commits.
#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn assert_color(swatch: &wow_ui_sim::widget::Frame, expected: [f32; 3]) {
    let color = swatch.color_texture.unwrap();
    for (actual, expected) in [color.r, color.g, color.b].into_iter().zip(expected) {
        assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_original_color_picker_xml_handler_follows_the_color() {
    test_timeout! {
        let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
        env.state().borrow_mut().lua_errors.clear();
        env.exec(
            r#"
            SwatchCalls = 0
            assert(ColorPickerFrame:GetScript("OnColorSelect"), "vendor OnColorSelect is not installed")
            ColorPickerFrame:SetupColorPickerAndShow({ r = 0.2, g = 0.4, b = 0.6,
                swatchFunc = function() SwatchCalls = SwatchCalls + 1 end })
            assert(SwatchCalls == 1, SwatchCalls)
            ColorPickerFrame:SetColorRGB(0.8, 0.2, 0.4)
            assert(SwatchCalls == 2, SwatchCalls)
            "#,
        )
        .unwrap();
        assert_no_lua_errors(&env);
        let state = env.state().borrow();
        let swatch = state.widgets.get_id_by_name("ColorSwatch").unwrap();
        assert_color(state.widgets.get(swatch).unwrap(), [0.8, 0.2, 0.4]);
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_color_picker_follows_an_hsv_change() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
        &["Blizzard_ColorPickerFrame"],
        &[],
        |env, _| {
            env.exec(
                r#"
                ColorPickerFrame:SetupColorPickerAndShow({ r = 0.2, g = 0.4, b = 0.6 })
                ColorPickerFrame.Content.ColorPicker:SetColorHSV(120, 1, 1)
                "#,
            )
            .unwrap();
            let state = env.state().borrow();
            let picker = state.widgets.get_id_by_name("ColorPickerFrame").unwrap();
            let content = state.widgets.get(picker).unwrap().children_keys["Content"];
            let swatch = state.widgets.get(content).unwrap().children_keys["ColorSwatchCurrent"];
            assert_color(state.widgets.get(swatch).unwrap(), [0.0, 1.0, 0.0]);
        },
    );
}
