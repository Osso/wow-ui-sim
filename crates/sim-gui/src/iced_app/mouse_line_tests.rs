//! The pointer area of a Line (clean-room 154). UI scale 1, so screen pixels
//! are layout units.

use super::test_support::*;
use super::*;
use wow_ui_sim::screen::ScreenKind;

/// A horizontal line from (150, 200) to (350, 200), thickness 10, above a
/// button that spans x 100..400 and y 150..250.
const LINE_OVER_BUTTON: &str = r#"
    local below = CreateFrame("Button", "PointerBelow", UIParent)
    below:SetSize(300, 100)
    below:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -150)
    below:EnableMouse(true)

    local owner = CreateFrame("Frame", "PointerOwner", UIParent)
    owner:SetFrameStrata("HIGH")
    owner:SetSize(10, 10)
    owner:SetPoint("CENTER")
    PointerLine = owner:CreateLine("PointerLine", "ARTWORK")
    PointerLine:SetColorTexture(1, 1, 1, 1)
    PointerLine:SetThickness(10)
    PointerLine:SetStartPoint("TOPLEFT", UIParent, 150, -200)
    PointerLine:SetEndPoint("TOPLEFT", UIParent, 350, -200)
    PointerLine:SetScript("OnEnter", function() PointerEnters = (PointerEnters or 0) + 1 end)
"#;

fn line_over_button() -> App {
    let app = build_test_app(ScreenKind::Game);
    app.env.borrow().exec(LINE_OVER_BUTTON).unwrap();
    rebuild_hittable_cache(&app);
    app
}

/// Whether the pointer reaches the line (`true`) or the button below it.
fn hits_line(app: &App, x: f32, y: f32) -> bool {
    let target = app.hit_test(Point::new(x, y));
    let env = app.env.borrow();
    let state = env.state().borrow();
    let line = state.widgets.get_id_by_name("PointerLine");
    let below = state.widgets.get_id_by_name("PointerBelow");
    assert!(target == line || target == below, "{x}, {y}: {target:?}");
    target == line
}

fn assert_line_hits(app: &App, cases: &[(f32, f32, bool)]) {
    for &(x, y, expected) in cases {
        assert_eq!(hits_line(app, x, y), expected, "{x}, {y}");
    }
}

#[test]
fn line_is_hit_along_its_stroke_with_edges_included() {
    let mut app = line_over_button();
    // x 145..355 (half a width past each end), y 195..205.
    assert_line_hits(
        &app,
        &[
            (250.0, 200.0, true),
            (250.0, 205.0, true),
            (250.0, 206.0, false),
            (145.0, 200.0, true),
            (144.0, 200.0, false),
            (355.0, 195.0, true),
            (356.0, 200.0, false),
        ],
    );
    app.handle_mouse_move(Point::new(250.0, 200.0));
    app.env
        .borrow()
        .exec("assert(PointerEnters == 1); assert(not PointerLine:IsMouseOver())")
        .unwrap();
}

#[test]
fn line_hit_area_follows_thickness_hit_thickness_and_ends() {
    let app = line_over_button();
    let exec = |lua: &str| app.env.borrow().exec(lua).unwrap();
    exec("PointerLine:SetHitRectThickness(10)");
    // D = 20: x 140..360, y 190..210.
    assert_line_hits(&app, &[(250.0, 210.0, true), (140.0, 200.0, true)]);
    exec("PointerLine:SetThickness(30)");
    // D = 40: y 180..220.
    assert_line_hits(&app, &[(250.0, 220.0, true), (250.0, 221.0, false)]);
    exec("PointerLine:ClearAllPoints()");
    assert_line_hits(&app, &[(250.0, 200.0, false)]);
    exec(r#"PointerLine:SetStartPoint("TOPLEFT", UIParent, 150, -200)"#);
    assert_line_hits(&app, &[(150.0, 200.0, false)]);
}

#[test]
fn diagonal_line_is_not_hit_in_the_corners_of_its_rect() {
    let app = line_over_button();
    app.env
        .borrow()
        .exec(
            r#"
            PointerLine:SetStartPoint("TOPLEFT", UIParent, 150, -160)
            PointerLine:SetEndPoint("TOPLEFT", UIParent, 250, -240)
            "#,
        )
        .unwrap();
    assert_line_hits(&app, &[(200.0, 200.0, true), (240.0, 170.0, false)]);
}
