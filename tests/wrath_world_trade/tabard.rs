use super::{open_env, run};

#[test]
fn the_tabard_event_opens_the_designer_and_the_close_event_ends_it() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetTabardVendorScenario(true, false, 134400, 134414, 134414, 134400)
        A_Admin.FireEvent("OPEN_TABARD_FRAME")
        assert(TabardFrame:IsVisible() and TabardModel:IsVisible())
        assert(TabardFrameCostMoneyFrame.staticMoney == 100000, TabardFrameCostMoneyFrame.staticMoney)
        local upper = assert(TabardFrameEmblemTopLeft:GetTexture())
        local lower = assert(TabardFrameEmblemBottomLeft:GetTexture())
        assert(upper ~= lower, upper)
        TabardFrameCustomization1RightButton:Click()
        assert(TabardFrameEmblemTopLeft:GetTexture() == lower)
        assert(TabardFrameEmblemBottomLeft:GetTexture() == upper)
        "#,
    );
    run(&env, "CloseTabardCreation()");
    env.process_timers().expect("timer pass");
    run(&env, "assert(not TabardFrame:IsShown())");
}

#[test]
fn the_tabard_event_opens_the_window_without_a_supplied_vendor() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.FireEvent("OPEN_TABARD_FRAME")
        assert(TabardFrame:IsVisible())
        assert(not TabardFrameAcceptButton:IsEnabled() or TabardFrameAcceptButton:IsEnabled() == 0)
        "#,
    );
}
