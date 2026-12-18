#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLASSIC_HEAL_PREDICTION_CHECK: &str = r#"
        local p = CreateUnitHealPredictionCalculator()
        assert(type(p) == 'userdata')
        local methods = {
            'GetMissingHealth', 'GetCurrentHealthPercent', 'GetMissingHealthPercent',
            'EvaluateCurrentHealthPercent', 'EvaluateMissingHealthPercent',
            'GetTotalDamageAbsorbs', 'GetTotalHealAbsorbs', 'GetTotalIncomingHeals',
            'GetTotalIncomingHealsFromHealer', 'GetMaximumHealAbsorbs',
            'GetMaximumIncomingHeals', 'GetMaximumDamageAbsorbs',
        }
        for _, name in ipairs(methods) do
            assert(type(p[name]) == 'function', 'missing heal prediction method ' .. name)
        end
        p:SetPredictedValues({ health = 25, healthMax = 100,
            totalDamageAbsorbs = 10, totalHealAbsorbs = 5,
            totalIncomingHeals = 30, totalIncomingHealsFromHealer = 12 })
        assert(p:GetCurrentHealthPercent() == 0.25)
        assert(p:GetMissingHealth() == 75)
        assert(p:GetMissingHealthPercent() == 0.75)
        assert(p:GetTotalDamageAbsorbs() == 10)
        assert(p:GetTotalHealAbsorbs() == 5)
        assert(p:GetTotalIncomingHeals() == 30)
        assert(p:GetTotalIncomingHealsFromHealer() == 12)
        assert(p:GetMaximumHealAbsorbs() == 25)
        assert(p:GetMaximumIncomingHeals() == 75)
        assert(p:GetMaximumDamageAbsorbs() == 50)
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 0)
        curve:AddPoint(1, 100)
        assert(p:EvaluateCurrentHealthPercent(curve) == 25)
        assert(p:EvaluateMissingHealthPercent(curve) == 75)
        p:SetPredictedValues({ health = 80, healthMax = 100,
            totalDamageAbsorbs = 7, totalHealAbsorbs = 2,
            totalIncomingHeals = 11, totalIncomingHealsFromHealer = 3 })
        assert(p:GetCurrentHealthPercent() == 0.8)
        assert(p:GetMissingHealth() == 20)
        assert(p:GetMissingHealthPercent() == 0.2)
        assert(p:GetTotalDamageAbsorbs() == 7)
        assert(p:GetTotalHealAbsorbs() == 2)
        assert(p:GetTotalIncomingHeals() == 11)
        assert(p:GetTotalIncomingHealsFromHealer() == 3)
        assert(p:GetMaximumIncomingHeals() == 20)
        assert(p:GetMaximumDamageAbsorbs() == 11)
        assert(p:EvaluateCurrentHealthPercent(curve) == 80)
        p.customField = 'writable'
        assert(p.customField == 'writable' and p.GetCurrentHealthPercent ~= nil)
"#;

#[test]
fn classic_profiles_publish_twelve_heal_prediction_methods() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CLASSIC_HEAL_PREDICTION_CHECK)
        .expect("Mists/Era/Anniversary heal prediction methods must compute");
}
