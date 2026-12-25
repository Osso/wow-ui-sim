//! Input defaults and the script handlers that switch input on.
//! See `docs/specs/frame-input.md`.

use super::load_test_xml;

/// Mouse clicks, mouse motion, mouse wheel, keyboard.
const DESCRIBE_INPUT: &str = r#"
function ZInput(f)
    local values = {
        f:IsMouseClickEnabled(), f:IsMouseMotionEnabled(),
        f:IsMouseWheelEnabled(), f:IsKeyboardEnabled(),
    }
    for i, value in ipairs(values) do values[i] = value and "1" or "0" end
    return table.concat(values)
end
"#;

const MOUSE: &str = "1100";
const MOUSE_AND_KEYBOARD: &str = "1101";
const NONE: &str = "0000";

#[test]
fn create_frame_gives_each_type_its_input_defaults() {
    let t = load_test_xml("input-defaults", "<Ui></Ui>");
    t.env.exec(DESCRIBE_INPUT).unwrap();

    for (kind, expected) in [
        ("Button", MOUSE),
        ("CheckButton", MOUSE),
        ("EditBox", MOUSE_AND_KEYBOARD),
        ("Slider", MOUSE),
        ("ColorSelect", MOUSE),
        ("Frame", NONE),
        ("StatusBar", NONE),
        ("ScrollFrame", NONE),
        ("MessageFrame", NONE),
        ("SimpleHTML", NONE),
        ("Cooldown", NONE),
        ("GameTooltip", NONE),
        ("Model", NONE),
        // Types outside the native table keep their input off.
        ("ModelScene", NONE),
        ("PlayerModel", NONE),
        ("Minimap", NONE),
    ] {
        let actual: String = t
            .env
            .eval(&format!("return ZInput(CreateFrame('{kind}'))"))
            .unwrap();
        assert_eq!(actual, expected, "{kind}");
    }
}
