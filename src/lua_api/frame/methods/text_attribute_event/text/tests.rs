#[test]
fn repeated_set_text_keeps_raw_and_stripped_text_after_style_changes() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        PerfStageText = UIParent:CreateFontString('PerfStageText')
        local fs = PerfStageText
        local text = '|cff00ff00é猫|r'
        fs:SetText(text)
        fs:SetText(text)
        fs:SetWidth(40)
        fs:SetWordWrap(true)
        fs:SetFont('Fonts\\FRIZQT__.TTF', 18)
        fs:SetText(text)
        assert(fs:GetText() == text)
        assert(fs:GetWidth() == 40)
        local height = fs:GetStringHeight()
        fs:SetText(text)
        assert(fs:GetStringHeight() == height)
    "#,
    )
    .unwrap();
    let state = env.state();
    let sim = state.borrow();
    let frame = sim
        .widgets
        .get(sim.widgets.get_id_by_name("PerfStageText").unwrap())
        .unwrap();
    assert_eq!(frame.text.as_deref(), Some("|cff00ff00é猫|r"));
    assert_eq!(frame.text_stripped.as_deref(), Some("é猫"));
}
