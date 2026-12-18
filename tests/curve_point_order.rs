//! Numeric curve ordering and documented scalar point collection semantics.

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
        for _, index in ipairs({ -1, 0, 3, 4, 0 / 0, math.huge, "1" }) do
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

#[test]
fn curve_indices_truncate_and_truncated_indices_select_expected_points() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 7)
        curve:AddPoint(5, 11)
        curve:AddPoint(9, 13)
        assert(curve:GetPoint(0) == nil)
        assert(curve:GetPoint(4) == nil)
        for _, index in ipairs({ -1, -0.5, 2147483648, 0 / 0, math.huge, "1" }) do
            assert(not pcall(curve.GetPoint, curve, index), "GetPoint accepted bad index")
            assert(not pcall(curve.RemovePoint, curve, index), "RemovePoint accepted bad index")
        end
        assert(curve:GetPoint(1.9).x == 0 and curve:GetPoint(1.9).y == 7)
        curve:RemovePoint(2.9)
        assert(curve:GetPointCount() == 2)
        local first, second = curve:GetPoint(1), curve:GetPoint(2)
        assert(first.x == 0 and first.y == 7 and second.x == 9 and second.y == 13)
        assert(not pcall(curve.RemovePoint, curve, 0))
        assert(curve:GetPointCount() == 2)
        curve:RemovePoint(1)
        assert(curve:GetPointCount() == 1 and curve:GetPoint(1).y == 13)
        "#,
    )
    .expect(
        "truncated indices select and remove one-based points while bad numeric conversions error",
    );
}

const SCALAR_POINT_COLLECTION: &str = r#"
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(10, 1)
        curve:AddPoint(20, 2)
        local p1, p2 = curve:GetPoint(1), curve:GetPoint(1)
        assert(p1 ~= nil and p2 ~= nil and p1 ~= p2)
        assert(p1.x == 10 and p1.y == 1 and type(p1.GetXY) == 'function')
        local x, y = p1:GetXY()
        assert(x == 10 and y == 1)
        p1.x, p1.y = 99, 99
        assert(curve:GetPoint(1).x == 10 and curve:GetPoint(1).y == 1)
        local points = curve:GetPoints()
        assert(#points == 2 and points[1].x == 10 and points[2].x == 20)
        points[1].x = 77
        assert(curve:GetPoint(1).x == 10)
        curve:SetPoints({ {x=7, y=4}, {x=1, y=3}, {x=4, y=2} })
        local sorted = curve:GetPoints()
        assert(#sorted == 3)
        for index, expected in ipairs({ {1,3}, {4,2}, {7,4} }) do
            assert(sorted[index].x == expected[1] and sorted[index].y == expected[2])
        end
        local many = {}
        for index = 1, 257 do many[index] = {x=index, y=index} end
        assert(not pcall(curve.SetPoints, curve, many))
        assert(curve:GetPointCount() == 3 and curve:GetPoint(1).y == 3)
        local limit = {}
        for index = 1, 256 do limit[index] = {x=index, y=index} end
        curve:SetPoints(limit)
        assert(curve:GetPointCount() == 256 and curve:GetPoint(256).y == 256)
        "#;

#[test]
fn scalar_point_collection_is_fresh_dense_sorted_and_bounded() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SCALAR_POINT_COLLECTION).expect(
        "scalar point access is fresh, dense, sorted, one-based, and rejects over 256 points",
    );
}
