//! Verified clean-room color curve interpolation and byte-normalized output.

use wow_ui_sim::lua_api::WowLuaEnv;

const APPROX: &str =
    "local function near(actual, expected) return math.abs(actual - expected) < 1e-9 end";

#[test]
fn color_curve_output_is_byte_normalized_and_linear_clamps() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        {APPROX}
        local empty = C_CurveUtil.CreateColorCurve()
        local r, g, b, a = empty:EvaluateUnpacked(0.25)
        assert(r == 0 and g == 0 and b == 0 and a == 0)
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetType(Enum.LuaCurveType.Linear)
        curve:AddPoint(0, {{ r = 0, g = 0, b = 0, a = 0 }})
        curve:AddPoint(3, {{ r = 1, g = 1, b = 1, a = 1 }})
        r, g, b, a = curve:EvaluateUnpacked(1)
        assert(near(r, 85 / 255) and near(g, 85 / 255) and near(b, 85 / 255)
            and near(a, 85 / 255))
        r, g, b, a = curve:EvaluateUnpacked(-5)
        assert(r == 0 and g == 0 and b == 0 and a == 0)
        r, g, b, a = curve:EvaluateUnpacked(20)
        assert(r == 1 and g == 1 and b == 1 and a == 1)
        "#,
        APPROX = APPROX
    ))
    .unwrap();
}

const STEP_COSINE_CUBIC: &str = r#"
        local step = C_CurveUtil.CreateColorCurve()
        step:SetType(Enum.LuaCurveType.Step)
        step:AddPoint(0, { r = 0, g = 0, b = 0, a = 0 })
        step:AddPoint(10, { r = 1, g = 0, b = 0, a = 1 })
        local r = step:EvaluateUnpacked(-1)
        assert(r == 0)
        r = step:EvaluateUnpacked(5)
        assert(r == 0)
        r = step:EvaluateUnpacked(10)
        assert(r == 1)
        r = step:EvaluateUnpacked(20)
        assert(r == 1)
        local function add_three(curve)
            curve:AddPoint(0, { r = 0, g = 0, b = 0, a = 0 })
            curve:AddPoint(1, { r = 0.2, g = 0.4, b = 0.6, a = 0.8 })
            curve:AddPoint(2, { r = 1, g = 1, b = 1, a = 1 })
        end
        local cosine = C_CurveUtil.CreateColorCurve()
        cosine:SetType(Enum.LuaCurveType.Cosine)
        add_three(cosine)
        local cubic = C_CurveUtil.CreateColorCurve()
        cubic:SetType(Enum.LuaCurveType.Cubic)
        add_three(cubic)
        for _, x in ipairs({ -1, 0, 0.25, 0.5, 1, 1.5, 2, 3 }) do
            local cr, cg, cb, ca = cosine:EvaluateUnpacked(x)
            local ur, ug, ub, ua = cubic:EvaluateUnpacked(x)
            assert(cr == ur and cg == ug and cb == ub and ca == ua, "cubic differs from cosine")
        end
        local cosine2 = C_CurveUtil.CreateColorCurve()
        cosine2:SetType(Enum.LuaCurveType.Cosine)
        cosine2:AddPoint(0, { r = 0, g = 0, b = 0, a = 0 })
        cosine2:AddPoint(2, { r = 1, g = 1, b = 1, a = 1 })
        local cubic2 = C_CurveUtil.CreateColorCurve()
        cubic2:SetType(Enum.LuaCurveType.Cubic)
        cubic2:AddPoint(0, { r = 0, g = 0, b = 0, a = 0 })
        cubic2:AddPoint(2, { r = 1, g = 1, b = 1, a = 1 })
        assert(cosine2:EvaluateUnpacked(0.75) == cubic2:EvaluateUnpacked(0.75))
        "#;

#[test]
fn color_curve_step_cosine_and_small_cubic_modes() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(STEP_COSINE_CUBIC).unwrap();
}

#[test]
fn color_curve_catmull_rom_clamps_inner_interval_and_wraps_byte_overflow() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cubic = C_CurveUtil.CreateColorCurve()
        cubic:SetType(Enum.LuaCurveType.Cubic)
        cubic:AddPoint(0, { r = 0, g = 0, b = 0, a = 0 })
        cubic:AddPoint(1, { r = 1, g = 1, b = 1, a = 1 })
        cubic:AddPoint(2, { r = 1, g = 1, b = 1, a = 1 })
        cubic:AddPoint(3, { r = 0, g = 0, b = 0, a = 0 })
        local r = cubic:EvaluateUnpacked(0)
        assert(r == 1, "below inner interval must clamp to second point")
        r = cubic:EvaluateUnpacked(-5)
        assert(r == 1)
        r = cubic:EvaluateUnpacked(3)
        assert(r == 1, "above inner interval must clamp to penultimate point")
        r = cubic:EvaluateUnpacked(4)
        assert(r == 1)
        r = cubic:EvaluateUnpacked(1.5)
        assert(math.abs(r - 31 / 255) < 1e-9, "overshoot byte wrap expected 31/255, got " .. tostring(r))
        "#,
    )
    .unwrap();
}

const COLOR_COSINE_ASYMMETRIC: &str = r#"
        local function near(actual, expected)
            return math.abs(actual - expected) < 1e-9
        end
        local cosine = C_CurveUtil.CreateColorCurve()
        cosine:SetType(Enum.LuaCurveType.Cosine)
        cosine:AddPoint(0, { r = 0.1, g = 0.2, b = 0.3, a = 0.4 })
        cosine:AddPoint(2, { r = 0.9, g = 0.6, b = 0.7, a = 0.8 })
        local start = cosine:Evaluate(0)
        assert(near(start.r, 0.1) and near(start.g, 0.2) and near(start.b, 0.3)
            and near(start.a, 0.4))
        local finish = cosine:Evaluate(2)
        assert(near(finish.r, 0.9) and near(finish.g, 0.6) and near(finish.b, 0.7)
            and near(finish.a, 0.8))
        local weight = (1 - math.cos(math.pi * 0.25)) * 0.5
        local middle = cosine:Evaluate(0.5)
        assert(near(middle.r, 0.1 + 0.8 * weight))
        assert(near(middle.g, 0.2 + 0.4 * weight))
        assert(near(middle.b, 0.3 + 0.4 * weight))
        assert(near(middle.a, 0.4 + 0.4 * weight))
        "#;

#[test]
fn color_curve_cosine_has_independent_asymmetric_endpoints_and_interior() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COLOR_COSINE_ASYMMETRIC).unwrap();
}

const COLOR_POINT_RECORDS: &str = r#"
        local curve = C_CurveUtil.CreateColorCurve()
        curve:SetPoints({
            {x=0.25, y={ r = 1, g = 0, b = 0, a = 1 }},
            {x=0.75, y={ r = 0, g = 1, b = 0, a = 1 }},
        })
        local point = curve:GetPoint(1)
        assert(point.x == 0.25 and point.y.r == 1 and point.y.g == 0)
        assert(point.GetXY == nil and point.SetXY == nil)
        local points = curve:GetPoints()
        assert(#points == 2 and points[2].x == 0.75 and points[2].y.g == 1)
        assert(points[1].GetXY == nil)
        local copy = curve:Copy()
        assert(copy:GetPoint(2).GetXY == nil)
        local many = {}
        for index = 1, 257 do
            many[index] = {x=index, y={ r = index / 257, g = 0, b = 0, a = 1 }}
        end
        curve:SetPoints(many)
        assert(curve:GetPointCount() == 257)
        assert(curve:GetPoint(1).x == 1 and curve:GetPoint(257).x == 257)
        "#;

#[test]
fn color_point_records_stay_plain_and_ignore_scalar_point_limit() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COLOR_POINT_RECORDS).unwrap();
}
