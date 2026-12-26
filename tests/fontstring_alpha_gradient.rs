//! T4 simulator-policy contract, not a native-behavior oracle.
use wow_ui_sim::lua_api::WowLuaEnv;

fn stores_gradient(env: &WowLuaEnv) -> bool {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GradientText").unwrap();
    state.widgets.get(id).unwrap().alpha_gradient.is_some()
}

#[test]
fn alpha_gradient_completion_uses_visible_unicode_scalars_and_can_restart() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame'):CreateFontString('GradientText')
        f:SetText('|cffff0000Hé H|r\nH') -- six scalars, including space/newline
        assert(f:SetAlphaGradient(5, 30), 'still incomplete before scalar six')
        assert(not f:SetAlphaGradient(6, 30), 'completion must return false')
    "#,
    )
    .unwrap();
    assert!(stores_gradient(&env), "completion retains stored gradient");
    env.exec(
        r#"
        local f = GradientText
        assert(f:SetAlphaGradient(0, 30), 'replacement restarts rendering')
        f:ClearAlphaGradient()
    "#,
    )
    .unwrap();
    assert!(!stores_gradient(&env));
    env.exec(
        r#"
        local f = GradientText
        f:SetText('')
        assert(not f:SetAlphaGradient(0, 30), 'empty text completes immediately')
    "#,
    )
    .unwrap();
}
