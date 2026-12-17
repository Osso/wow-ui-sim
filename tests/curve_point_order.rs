//! Numeric curve ordering for the actual EncounterTimeline alpha point sequence.

use wow_ui_sim::lua_api::WowLuaEnv;

const TIMELINE_POINTS: &str = r#"
    curve = C_CurveUtil.CreateCurve()
    curve:AddPoint(3, 0.6)
    curve:AddPoint(2, 1.0)
    curve:AddPoint(1, 1.0)
    curve:AddPoint(0, 1.0)
    curve:AddPoint(4, 1.0)
"#;

#[test]
fn numeric_curve_evaluates_timeline_points_in_x_order() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(TIMELINE_POINTS).unwrap();
    env.exec(
        r#"
        assert(curve:GetPointCount() == 5)
        local samples = {{1, 1}, {0, 1}, {2, 1}, {2.5, 0.8}, {3, 0.6}, {4, 1}}
        for _, sample in ipairs(samples) do
            local actual = curve:Evaluate(sample[1])
            assert(math.abs(actual - sample[2]) < 0.000001,
                string.format('x=%g: expected %g, got %g', sample[1], sample[2], actual))
        end
        "#,
    )
    .expect("descending and ascending insertions evaluate by numeric x position");
}

#[test]
fn numeric_curve_copy_preserves_ordered_values_and_point_isolation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(TIMELINE_POINTS).unwrap();
    env.exec(
        r#"
        local copy = curve:Copy()
        assert(copy ~= curve and copy:GetPointCount() == 5)
        assert(math.abs(copy:Evaluate(2.5) - 0.8) < 0.000001)
        copy:AddPoint(2.5, 0.75)
        assert(copy:GetPointCount() == 6 and curve:GetPointCount() == 5)
        assert(copy:Evaluate(2.5) == 0.75)
        assert(math.abs(curve:Evaluate(2.5) - 0.8) < 0.000001)
        "#,
    )
    .expect("copied numeric curves retain ordered interpolation and independent points");
}

#[test]
fn curves_reject_out_of_range_remove_without_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 7)
        curve:AddPoint(5, 9)
        for _, index in ipairs({ -1, 0, 3, 4, 1.5, 0 / 0, math.huge, "1" }) do
            local ok = pcall(curve.RemovePoint, curve, index)
            assert(not ok, "accepted out of range index " .. tostring(index))
            assert(curve:GetPointCount() == 2)
            local first, second = curve:GetPoint(1), curve:GetPoint(2)
            assert(first.x == 0 and first.y == 7)
            assert(second.x == 5 and second.y == 9)
        end
        local single = C_CurveUtil.CreateCurve()
        single:AddPoint(0, 7)
        assert(not pcall(single.RemovePoint, single, 2))
        assert(single:GetPointCount() == 1 and single:GetPoint(1).y == 7)
        local color = C_CurveUtil.CreateColorCurve()
        color:AddPoint(0, CreateColor(1, 0, 0, 1))
        assert(not pcall(color.RemovePoint, color, 2))
        assert(color:GetPointCount() == 1)
        curve:RemovePoint(2)
        assert(curve:GetPointCount() == 1 and curve:GetPoint(1).y == 7)
        "#,
    )
    .expect("out-of-range point removal leaves curve contents unchanged");
}
