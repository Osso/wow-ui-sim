use crate::iced_app::issue90_line_tests::{build_batch_of, env_with};
use wow_ui_sim::lua_api::WowLuaEnv;

/// A texture from 0 to 100 on both axes.
const DIAL: &str = r#"
    DialRoot = CreateFrame("Frame", "DialRoot", UIParent)
    DialRoot:SetAllPoints(UIParent)
    Dial = DialRoot:CreateTexture()
    Dial:SetPoint("TOPLEFT", DialRoot)
    Dial:SetSize(100, 100)
    Dial:SetColorTexture(1, 0.25, 0.5, 1)
    function Turn(percent, first, cut, reverse)
        Dial:SetRadialProgressBarPercent(percent)
        Dial:SetRadialProgressBarStartOffset(first)
        Dial:SetRadialProgressBarEndOffset(cut)
        Dial:SetRadialProgressBarReverse(reverse)
    end
"#;

type Point = [f32; 2];

fn side(a: Point, b: Point, p: Point) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn holds([a, b, c]: [Point; 3], point: Point) -> bool {
    let sides = [side(a, b, point), side(b, c, point), side(c, a, point)];
    sides.iter().all(|&s| s > 0.0) || sides.iter().all(|&s| s < 0.0)
}

/// Whether the texture covers a point near the middle of each quarter: top left, top
/// right, bottom right, bottom left. The points are off the diagonals.
fn quarters(env: &WowLuaEnv) -> [bool; 4] {
    let batch = build_batch_of(env, "DialRoot");
    let corners: Vec<Point> = batch
        .indices
        .iter()
        .map(|&index| &batch.vertices[index as usize])
        .filter(|vertex| vertex.color[..3] == [1.0, 0.25, 0.5])
        .map(|vertex| vertex.position)
        .collect();
    [[25.0, 28.0], [75.0, 28.0], [75.0, 72.0], [25.0, 72.0]].map(|point| {
        corners
            .chunks_exact(3)
            .any(|corner| holds([corner[0], corner[1], corner[2]], point))
    })
}

fn quarters_after(env: &WowLuaEnv, lua: &str) -> [bool; 4] {
    env.exec(lua).unwrap();
    quarters(env)
}

#[test]
fn the_bar_fills_clockwise_from_its_start_offset() {
    let env = env_with(DIAL);
    assert_eq!(quarters(&env), [true; 4]);
    let cases = [
        ("Turn(0, 0, 0, false)", [false; 4]),
        ("Turn(0.25, 0, 0, false)", [false, false, false, true]),
        ("Turn(0.75, 0, 0, false)", [true, true, false, true]),
        ("Turn(0.25, 0.5, 0, false)", [false, true, false, false]),
        ("Turn(1, 0.5, 0, false)", [true; 4]),
    ];
    for (lua, expected) in cases {
        assert_eq!(quarters_after(&env, lua), expected, "{lua}");
    }
}

/// The two half circles of the stock gamepad reticle.
#[test]
fn half_circles_fill_upwards_on_their_own_side() {
    let env = env_with(DIAL);
    let cases = [
        ("Turn(0.5, 0, 0.5, false)", [false, false, false, true]),
        ("Turn(1, 0, 0.5, false)", [true, false, false, true]),
        ("Turn(0.5, 0, 0.5, true)", [false, false, true, false]),
        ("Turn(1, 0, 0.5, true)", [false, true, true, false]),
    ];
    for (lua, expected) in cases {
        assert_eq!(quarters_after(&env, lua), expected, "{lua}");
    }
}

/// The ring of the stock gamepad key icon starts at the top.
#[test]
fn the_bar_turns_with_its_texture() {
    let env = env_with(DIAL);
    let lua = "Turn(0.25, 0, 0, false) Dial:SetRotation(math.pi)";
    assert_eq!(quarters_after(&env, lua), [false, true, false, false]);
}

#[test]
fn clear_draws_the_whole_texture_again() {
    let env = env_with(DIAL);
    let half = quarters_after(&env, "Turn(1, 0, 0.5, false)");
    assert_eq!(half, [true, false, false, true]);
    let cleared = quarters_after(&env, "Dial:ClearRadialProgressBar()");
    assert_eq!(cleared, [true; 4]);
}

#[test]
fn an_offset_alone_cuts_the_full_bar() {
    let env = env_with(DIAL);
    let half = quarters_after(&env, "Dial:SetRadialProgressBarEndOffset(0.5)");
    assert_eq!(half, [true, false, false, true]);
}

#[test]
fn an_animation_moves_the_bar() {
    let env = env_with(DIAL);
    env.exec(
        r#"
        Turn(1, 0.5, 0, false)
        DialGroup = Dial:CreateAnimationGroup()
        local turn = DialGroup:CreateAnimation("RadialProgress")
        turn:SetFromPercent(0)
        turn:SetToPercent(1)
        turn:SetDuration(1)
        DialGroup:Play()
        "#,
    )
    .unwrap();
    assert_eq!(quarters(&env), [false; 4]);
    env.fire_on_update(0.5).unwrap();
    assert_eq!(quarters(&env), [false, true, true, false]);
    env.fire_on_update(0.6).unwrap();
    assert_eq!(quarters(&env), [true; 4]);
}

#[test]
fn a_start_delay_leaves_the_bar_as_it_is() {
    let env = env_with(DIAL);
    env.exec(
        r#"
        DialGroup = Dial:CreateAnimationGroup()
        local turn = DialGroup:CreateAnimation("RadialProgress")
        turn:SetFromPercent(0)
        turn:SetToPercent(0.5)
        turn:SetStartDelay(1)
        turn:SetDuration(1)
        Dial:SetRadialProgressBarPercent(0.75)
        DialGroup:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(Dial:GetRadialProgressBarPercent() == 0.75)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(Dial:GetRadialProgressBarPercent() == 0.25)")
        .unwrap();
}

#[test]
fn a_radial_status_bar_keeps_the_size_of_its_fill() {
    let env = env_with(DIAL);
    env.exec(
        r#"
        DialBar = CreateFrame("StatusBar", nil, DialRoot)
        DialBar:SetPoint("TOPLEFT", DialRoot)
        DialBar:SetSize(100, 100)
        DialBar:SetStatusBarTexture(Dial)
        DialBar:SetMinMaxValues(0, 100)
        DialBar:SetRenderMode(Enum.StatusBarRenderMode.Radial)
        DialBar:SetValue(25)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec("assert(Dial:GetWidth() == 100 and Dial:GetRadialProgressBarPercent() == 0.25)")
        .unwrap();
    env.exec("DialBar:SetRenderMode(Enum.StatusBarRenderMode.Linear)")
        .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec("assert(Dial:GetWidth() == 25 and Dial:GetRadialProgressBarPercent() == 1)")
        .unwrap();
}

#[test]
fn the_render_mode_is_the_low_byte_of_a_number() {
    let env = env_with(DIAL);
    env.exec(
        r#"
        local bar = CreateFrame("StatusBar", nil, DialRoot)
        assert(bar:GetRenderMode() == 0)
        for _, case in ipairs({{"1", 1}, {"Radial", 0}, {257, 1}, {256, 0}}) do
            bar:SetRenderMode(case[1])
            assert(bar:GetRenderMode() == case[2], case[1])
        end
        for _, mode in ipairs({2, -1}) do
            assert(not pcall(bar.SetRenderMode, bar, mode), mode)
        end
        "#,
    )
    .unwrap();
}
