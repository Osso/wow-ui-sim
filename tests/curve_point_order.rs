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

#[test]
fn curve_fractional_half_index_truncates_after_subtraction() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 7)
        curve:AddPoint(5, 11)
        curve:AddPoint(9, 13)
        local first = curve:GetPoint(0.5)
        assert(first.x == 0 and first.y == 7)
        curve:RemovePoint(0.5)
        assert(curve:GetPointCount() == 2 and curve:GetPoint(1).x == 5)
        "#,
    )
    .expect("0.5 subtracts one and truncates toward zero to the first stored point");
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
        p1:SetXY(3, 4)
        assert(p1.x == 3 and p1.y == 4 and curve:GetPoint(1).x == 10)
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

/// The Classic clients have no secret values (`ClientProfile::uses_secret_values`).
#[cfg(modern_retail_api)]
const SECRET_CURVE_COORDINATES: &str = r#"
        local color = C_CurveUtil.CreateColorCurve()
        color:SetPoints({{x=secretwrap(7), y=CreateColor(1, 0, 0, 1)}})
        assert(color:HasSecretValues())
        local color_point = color:GetPoint(1)
        assert(issecretvalue(color_point.x) and secretunwrap(color_point.x) == 7,
            'GetPoint lost secret x wrapper')
        local color_points = color:GetPoints()
        assert(issecretvalue(color_points[1].x) and secretunwrap(color_points[1].x) == 7,
            'GetPoints lost secret x wrapper')
        local color_copy = color:Copy():GetPoint(1)
        assert(issecretvalue(color_copy.x) and secretunwrap(color_copy.x) == 7,
            'Copy lost secret x wrapper')
        local cr, cg, cb, ca = color:EvaluateUnpacked(7)
        assert(issecretvalue(cr) and secretunwrap(cr) == 1)
        assert(issecretvalue(cg) and secretunwrap(cg) == 0)
        assert(issecretvalue(cb) and secretunwrap(cb) == 0)
        assert(issecretvalue(ca) and secretunwrap(ca) == 1)

        local channel_curve = C_CurveUtil.CreateColorCurve()
        channel_curve:AddPoint(secretwrap(2), CreateColor(secretwrap(1), 0, 0, 1))
        local channel_point = channel_curve:GetPoint(1)
        assert(issecretvalue(channel_point.x) and secretunwrap(channel_point.x) == 2)
        assert(issecretvalue(channel_point.y.r) and secretunwrap(channel_point.y.r) == 1)
        local channel_copy = channel_curve:Copy():GetPoint(1)
        assert(issecretvalue(channel_copy.y.r) and secretunwrap(channel_copy.y.r) == 1)

        local added = C_CurveUtil.CreateCurve()
        added:AddPoint(secretwrap(3), secretwrap(4))
        assert(added:HasSecretValues())
        local added_point = added:GetPoint(1)
        assert(issecretvalue(added_point.x) and secretunwrap(added_point.x) == 3)
        assert(issecretvalue(added_point.y) and secretunwrap(added_point.y) == 4)
        local added_value = added:Evaluate(3)
        assert(issecretvalue(added_value) and secretunwrap(added_value) == 4)

        local scalar = C_CurveUtil.CreateCurve()
        scalar:SetPoints({{x=0, y=secretwrap(7)}, {x=1, y=9}})
        assert(scalar:HasSecretValues())
        local point = scalar:GetPoint(1)
        assert(issecretvalue(point.y) and secretunwrap(point.y) == 7)
        local points = scalar:GetPoints()
        assert(issecretvalue(points[1].y) and secretunwrap(points[1].y) == 7)
        local copy_point = scalar:Copy():GetPoint(1)
        assert(issecretvalue(copy_point.y) and secretunwrap(copy_point.y) == 7)
        local evaluated = scalar:Evaluate(0)
        assert(issecretvalue(evaluated) and secretunwrap(evaluated) == 7)
        local query = scalar:Evaluate(secretwrap(0.5))
        assert(issecretvalue(query) and secretunwrap(query) == 8)

        local reads = 0
        local dynamic = setmetatable({x=0}, {__index=function(_, key)
            if key == 'y' then
                reads = reads + 1
                return reads == 1 and secretwrap(7) or 9
            end
            error('unexpected field ' .. tostring(key))
        end})
        local once = C_CurveUtil.CreateCurve()
        once:SetPoints({dynamic})
        assert(reads == 1, 'SetPoints read y ' .. reads .. ' times')
        assert(once:HasSecretValues(), 'secret marker missed authenticated y read')
        local once_value = once:Evaluate(0)
        assert(issecretvalue(once_value) and secretunwrap(once_value) == 7)
        local once_point = once:GetPoint(1)
        assert(issecretvalue(once_point.y) and secretunwrap(once_point.y) == 7)

        local function addon()
            local secret_point = scalar:GetPoint(1)
            assert(issecretvalue(secret_point.y))
            assert(not pcall(secretunwrap, secret_point.y))
            assert(not pcall(function() return secret_point.y + 1 end))
            local secret_points = scalar:GetPoints()
            assert(issecretvalue(secret_points[1].y))
            assert(not pcall(secretunwrap, secret_points[1].y))
            local secret_copy = scalar:Copy():GetPoint(1)
            assert(issecretvalue(secret_copy.y))
            assert(not pcall(secretunwrap, secret_copy.y))
            local secret_result = scalar:Evaluate(1)
            assert(issecretvalue(secret_result))
            assert(not pcall(secretunwrap, secret_result))
        end
        debug.setobjecttaint(addon, 'CurveSecretProbe')
        addon()
"#;

#[cfg(modern_retail_api)]
#[test]
fn curve_secret_coordinates_stay_secret_through_getters_copy_and_evaluate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SECRET_CURVE_COORDINATES)
        .expect("secret curve coordinates stay secret through getters, Copy, and Evaluate");
}

const COLOR_STEP_FACTORY_SECRECY: &str = r#"
        local step = C_CurveUtil.CreateColorCurve()
        step:SetType(Enum.LuaCurveType.Step)
        step:AddPoint(0, CreateColor(secretwrap(0.375), 0, 0, 1))
        step:AddPoint(1, CreateColor(0.75, 0, 0, 1))
        local original = CreateColor
        local calls = {}
        CreateColor = function(...)
            local args = {...}
            calls[#calls + 1] = args
            return original(...)
        end
        local selected = step:Evaluate(1)
        local firstCalls = #calls
        local hidden = step:Evaluate(0)
        CreateColor = original
        assert(firstCalls == 1, 'expected one factory call, got ' .. firstCalls)
        local publicArgs = calls[1]
        assert(publicArgs[1] == 0.75 and publicArgs[2] == 0 and publicArgs[3] == 0
            and publicArgs[4] == 1, 'selected point channels not forwarded')
        assert(issecretvalue(selected), 'secret curve result lost wrapper')
        local selectedColor = secretunwrap(selected)
        assert(selectedColor.r == 0.75 and selectedColor.g == 0 and selectedColor.b == 0
            and selectedColor.a == 1, 'selected point color mismatch')
        assert(#calls == 2, 'expected a second factory call for secret selected point')
        local secretArgs = calls[2]
        assert(issecretvalue(secretArgs[1]), 'selected secret channel was decoded for factory')
        assert(secretunwrap(secretArgs[1]) == 0.375, 'selected secret channel mismatch')
        assert(secretArgs[2] == 0 and secretArgs[3] == 0 and secretArgs[4] == 1)
        assert(issecretvalue(hidden), 'secret selected point result lost wrapper')
        local hiddenColor = secretunwrap(hidden)
        assert(issecretvalue(hiddenColor.r) and secretunwrap(hiddenColor.r) == 0.375,
            'returned secret channel lost wrapping')
        for index, args in ipairs(calls) do
            for _, value in ipairs(args) do
                assert(not (type(value) == 'number' and value == 0.375),
                    'decoded secret leaked in factory call ' .. index)
                if not issecretvalue(value) then
                    assert(value == 0.75 or value == 0 or value == 1,
                        'unselected channel leaked in factory call ' .. index)
                end
            end
        end
"#;

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn color_step_factory_only_receives_wrapped_selected_point_channels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COLOR_STEP_FACTORY_SECRECY)
        .expect("color Step evaluation must not disclose unselected or decoded channels");
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const COLOR_HOOK_HELPER: &str = r#"
        local observed = {}
        local function observe_factory()
            hooksecurefunc('CreateColor', function(...)
                observed[#observed + 1] = {...}
            end)
        end
        local function assert_observed_result(color, label)
            assert(#observed == 1, label .. ' factory calls: ' .. #observed)
            local expected = {color.r, color.g, color.b, color.a}
            local args = observed[1]
            for index = 1, 4 do
                local value = args[index]
                if type(value) ~= 'number'
                    or math.abs(value - expected[index]) > 0.000001 then
                    error(label .. ' result did not reach hooked CreateColor')
                end
            end
        end
"#;

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn run_color_hook_probe(body: &str, expectation: &str) {
    let env = WowLuaEnv::new().unwrap();
    let script = format!("{COLOR_HOOK_HELPER}\n{body}");
    env.exec(&script).expect(expectation);
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_public_linear_result() {
    run_color_hook_probe(
        r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Linear)
        curve:AddPoint(0, CreateColor(0, 0, 0, 1))
        curve:AddPoint(1, CreateColor(1, 0, 0, 1))
        observe_factory()
        local low = curve:Evaluate(0.25)
        assert(low.r == 0.25 and low.g == 0 and low.b == 0 and low.a == 1)
        assert_observed_result(low, 'Linear first')
        observed = {}
        local high = curve:Evaluate(0.75)
        assert(high.r == 0.75 and high.g == 0 and high.b == 0 and high.a == 1)
        assert_observed_result(high, 'Linear second')
"#,
        "public Linear result must reach hooked CreateColor",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_public_cosine_result() {
    run_color_hook_probe(
        r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Cosine)
        curve:AddPoint(0, CreateColor(0, 0, 1, 1))
        curve:AddPoint(1, CreateColor(1, 0, 0, 1))
        observe_factory()
        local first = curve:Evaluate(0.25)
        local firstWeight = (1 - math.cos(math.pi * 0.25)) * 0.5
        assert(math.abs(first.r - firstWeight) < 0.000001
            and math.abs(first.b - (1 - firstWeight)) < 0.000001)
        assert_observed_result(first, 'Cosine first')
        observed = {}
        local second = curve:Evaluate(0.75)
        local secondWeight = (1 - math.cos(math.pi * 0.75)) * 0.5
        assert(math.abs(second.r - secondWeight) < 0.000001
            and math.abs(second.b - (1 - secondWeight)) < 0.000001)
        assert_observed_result(second, 'Cosine second')
"#,
        "public Cosine result must reach hooked CreateColor",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_public_cubic_result() {
    run_color_hook_probe(
        r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Cubic)
        curve:AddPoint(0, CreateColor(0, 0, 0, 1))
        curve:AddPoint(1, CreateColor(0, 0, 0, 1))
        curve:AddPoint(2, CreateColor(1, 0, 0, 1))
        curve:AddPoint(3, CreateColor(1, 0, 0, 1))
        observe_factory()
        local first = curve:Evaluate(1.25)
        assert(math.abs(first.r - 0.203125) < 0.000001)
        assert_observed_result(first, 'Cubic first')
        observed = {}
        local second = curve:Evaluate(1.75)
        assert(math.abs(second.r - 0.796875) < 0.000001)
        assert_observed_result(second, 'Cubic second')
"#,
        "public Cubic result must reach hooked CreateColor",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_public_empty_result() {
    run_color_hook_probe(
        r#"
        local curve = C_CurveUtil.CreateColorCurve()
        observe_factory()
        local color = curve:Evaluate(0)
        assert(color.r == 0 and color.g == 0 and color.b == 0 and color.a == 0)
        assert_observed_result(color, 'Empty')
"#,
        "public empty color result must reach hooked CreateColor",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const CUBIC_EVALUATE_REMOVES_POINT_FROM_HOOK: &str = r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Cubic)
        for i = 0, 3 do
            curve:AddPoint(i, CreateColor(i < 2 and 0 or 1, 0, 0, 1))
        end
        local removed = false
        local calls = {}
        hooksecurefunc('CreateColor', function(...)
            calls[#calls + 1] = {...}
            if not removed then
                removed = true
                curve:RemovePoint(4)
            end
        end)
        local color = curve:Evaluate(1.5)
        assert(color.r == 0.5, 'blended red expected 0.5, got ' .. tostring(color.r))
        assert(#calls == 1, 'expected one factory call, got ' .. #calls)
        assert(calls[1][1] == 0.5 and calls[1][2] == 0 and calls[1][3] == 0
            and calls[1][4] == 1, 'hook did not observe blended result')
        assert(curve:GetPointCount() == 3, 'hook removal did not leave three points')
"#;

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const COLOR_ENDPOINT_PROBES: &str = r#"
        local linear = C_CurveUtil.CreateColorCurve()
        linear:SetType(Enum.LuaCurveType.Linear)
        linear:AddPoint(0, CreateColor(0.2, 0, 0, 1))
        linear:AddPoint(1, CreateColor(0.8, 0, 0, 1))
        local cubic = C_CurveUtil.CreateColorCurve()
        cubic:SetType(Enum.LuaCurveType.Cubic)
        cubic:AddPoint(0, CreateColor(0, 0, 0, 1))
        cubic:AddPoint(1, CreateColor(0.25, 0, 0, 1))
        cubic:AddPoint(2, CreateColor(0.75, 0, 0, 1))
        cubic:AddPoint(3, CreateColor(1, 0, 0, 1))
        local single = C_CurveUtil.CreateColorCurve()
        single:AddPoint(0, CreateColor(0.4, 0, 0, 1))
        observe_factory()
        local low = linear:Evaluate(-1)
        assert(low.r == 0.2)
        assert_observed_result(low, 'Linear low endpoint')
        observed = {}
        local high = linear:Evaluate(2)
        assert(high.r == 0.8)
        assert_observed_result(high, 'Linear high endpoint')
        observed = {}
        local before = cubic:Evaluate(0.5)
        assert(before.r == 0.25)
        assert_observed_result(before, 'Cubic lower clamp')
        observed = {}
        local after = cubic:Evaluate(2.5)
        assert(after.r == 0.75)
        assert_observed_result(after, 'Cubic upper clamp')
        observed = {}
        local constant = single:Evaluate(5)
        assert(constant.r == 0.4)
        assert_observed_result(constant, 'Single-point endpoint')
"#;

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_mutation_during_cubic_evaluate_keeps_result() {
    run_color_hook_probe(
        CUBIC_EVALUATE_REMOVES_POINT_FROM_HOOK,
        "Cubic evaluation must finish reading points before the public factory hook runs",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_endpoint_results_once() {
    run_color_hook_probe(
        COLOR_ENDPOINT_PROBES,
        "endpoint evaluation must call hooked CreateColor exactly once",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn hooked_create_color_observes_step_selected_channels_only() {
    run_color_hook_probe(
        r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Step)
        curve:AddPoint(0, CreateColor(0.25, 0.5, 0.75, 1))
        curve:AddPoint(1, CreateColor(0.9, 0.8, 0.7, 1))
        observe_factory()
        local first = curve:Evaluate(0)
        assert(#observed == 1, 'Step first selection factory calls: ' .. #observed)
        local firstArgs = observed[1]
        assert(firstArgs[1] == 0.25 and firstArgs[2] == 0.5
            and firstArgs[3] == 0.75 and firstArgs[4] == 1)
        assert_observed_result(first, 'Step')
        observed = {}
        local second = curve:Evaluate(1)
        assert(#observed == 1, 'Step second selection factory calls: ' .. #observed)
        local secondArgs = observed[1]
        assert(secondArgs[1] == 0.9 and secondArgs[2] == 0.8
            and secondArgs[3] == 0.7 and secondArgs[4] == 1)
        assert_observed_result(second, 'Step')
"#,
        "public Step result must reach hooked CreateColor with selected channels only",
    );
}
