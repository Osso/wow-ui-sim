//! `FontString:SetAlphaGradient` (`docs/specs/fontstring-alpha-gradient.md`).
use wow_ui_sim::lua_api::WowLuaEnv;

fn stores_gradient(env: &WowLuaEnv) -> bool {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GradientText").unwrap();
    state.widgets.get(id).unwrap().alpha_gradient.is_some()
}

#[test]
fn alpha_gradient_completion_counts_visible_letters_and_can_restart() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame'):CreateFontString('GradientText')
        f:SetText('|cffff0000Hé H|r\nH') -- five letters: the space counts, the line break does not
        assert(f:SetAlphaGradient(4, 30), 'still incomplete before letter five')
        assert(not f:SetAlphaGradient(5, 30), 'completion must return false')
        assert(f:SetAlphaGradient(5, 30), 'the stored values again')
        assert(not f:SetAlphaGradient(-1, 30), 'a negative start')
        assert(not f:SetAlphaGradient(5.9, 30.9), 'cut toward zero')
        assert(f:SetAlphaGradient(5, 30), 'stored as whole numbers')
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

#[test]
fn an_argument_that_is_no_whole_number_in_range_is_refused() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame'):CreateFontString('GradientText')
        f:SetText('Hello')
        for _, call in ipairs({{'a', 30}, {0}, {0, {}}, {0, 2^31}, {-2^31 - 1, 30}}) do
            assert(not pcall(f.SetAlphaGradient, f, call[1], call[2]))
        end
    "#,
    )
    .unwrap();
    assert!(!stores_gradient(&env));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_length_of_zero_is_refused_and_keeps_the_stored_gradient() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame'):CreateFontString('GradientText')
        f:SetText('Hello')
        f:SetAlphaGradient(2, 30)
        for _, length in ipairs({0, 0.5, -1}) do
            local ok, message = pcall(f.SetAlphaGradient, f, 0, length)
            assert(not ok and message:find('SetAlphaGradient(): length must be greater than 0', 1, true))
        end
        local start, length = f:GetAlphaGradient()
        assert(start == 2 and length == 30)
    "#,
    )
    .unwrap();
}

/// `FrameXML/QuestInfo.lua:107` calls `(0, 0)` on a text that must stay visible.
#[cfg(feature = "client-wrath")]
#[test]
fn a_length_of_zero_removes_the_gradient() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame'):CreateFontString('GradientText')
        f:SetText('Hello')
        f:SetAlphaGradient(2, 30)
        f:SetAlphaGradient(0, 0)
    "#,
    )
    .unwrap();
    assert!(!stores_gradient(&env));
}
