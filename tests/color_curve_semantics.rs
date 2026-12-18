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
        curve:AddPoint(0, CreateColor(0, 0, 0, 0))
        curve:AddPoint(3, CreateColor(1, 1, 1, 1))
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
        step:AddPoint(0, CreateColor(0, 0, 0, 0))
        step:AddPoint(10, CreateColor(1, 0, 0, 1))
        local r = step:EvaluateUnpacked(-1)
        assert(r == 0)
        r = step:EvaluateUnpacked(5)
        assert(r == 0)
        r = step:EvaluateUnpacked(10)
        assert(r == 1)
        r = step:EvaluateUnpacked(20)
        assert(r == 1)
        local function add_three(curve)
            curve:AddPoint(0, CreateColor(0, 0, 0, 0))
            curve:AddPoint(1, CreateColor(0.2, 0.4, 0.6, 0.8))
            curve:AddPoint(2, CreateColor(1, 1, 1, 1))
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
        cosine2:AddPoint(0, CreateColor(0, 0, 0, 0))
        cosine2:AddPoint(2, CreateColor(1, 1, 1, 1))
        local cubic2 = C_CurveUtil.CreateColorCurve()
        cubic2:SetType(Enum.LuaCurveType.Cubic)
        cubic2:AddPoint(0, CreateColor(0, 0, 0, 0))
        cubic2:AddPoint(2, CreateColor(1, 1, 1, 1))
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
        cubic:AddPoint(0, CreateColor(0, 0, 0, 0))
        cubic:AddPoint(1, CreateColor(1, 1, 1, 1))
        cubic:AddPoint(2, CreateColor(1, 1, 1, 1))
        cubic:AddPoint(3, CreateColor(0, 0, 0, 0))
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
