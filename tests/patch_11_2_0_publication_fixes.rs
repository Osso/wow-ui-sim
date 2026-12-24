//! Bounded simulator state/publication contracts, not native 11.2.0 parity.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn patch_11_2_0_player_combat_reads_live_state() {
    let env = WowLuaEnv::new().unwrap();
    let other = WowLuaEnv::new().unwrap();
    assert!(!env.eval::<bool>("return PlayerIsInCombat()").unwrap());
    env.state().borrow_mut().player.in_combat = true;
    assert!(env.eval::<bool>("return PlayerIsInCombat()").unwrap());
    assert!(!other.eval::<bool>("return PlayerIsInCombat()").unwrap());
    env.state().borrow_mut().player.in_combat = false;
    assert!(!env.eval::<bool>("return PlayerIsInCombat()").unwrap());
}

#[test]
fn patch_11_2_0_font_gradient_reads_set_and_clear_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local fs = CreateFrame('Frame'):CreateFontString()
        local other = CreateFrame('Frame'):CreateFontString()
        fs:SetAlphaGradient(12, 48)
        local start, length = fs:GetAlphaGradient()
        assert(start == 12 and length == 48)
        fs:SetAlphaGradient(6, 24)
        start, length = fs:GetAlphaGradient()
        assert(start == 6 and length == 24)
        start, length = other:GetAlphaGradient()
        assert(start == 0 and length == 0)
        fs:ClearAlphaGradient()
        start, length = fs:GetAlphaGradient()
        assert(start == 0 and length == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn patch_11_2_0_removed_members_stay_absent_on_repeated_lookup() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for i = 1, 2 do
            assert(C_Bank.FetchNextPurchasableBankTabCost == nil)
            assert(C_Container.SortReagentBankBags == nil)
            assert(C_TooltipInfo.GetVoidDepositItem == nil)
            assert(C_TooltipInfo.GetVoidItem == nil)
            assert(C_TooltipInfo.GetVoidWithdrawalItem == nil)
        end
        assert(type(C_Container.GetContainerNumSlots) == 'function')
        assert(type(C_TooltipInfo.GetItemByID) == 'function')
        "#,
    )
    .unwrap();
}

#[test]
fn patch_11_2_0_browser_keeps_navigation_used_by_current_photo_sharing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local browser = CreateFrame('Browser')
        -- Page row says removed; Blizzard_PhotoSharingBrowser.lua:66,73 still calls it.
        assert(type(browser.NavigateTo) == 'function')
        assert(select('#', browser:NavigateTo('https://example.invalid')) == 0)
        assert(type(browser.NavigateHome) == 'function')
        assert(select('#', browser:NavigateHome()) == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn patch_11_2_0_fog_cvars_publish_captured_defaults() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- The 11.2.0 page documents 0 for all four; the 12.1.5.70783 capture
        -- has 1 for the 16-bit texture.
        for name, default in pairs({
            volumeFogDisableLightScattering = '0', volumeFogDisableNoise = '0',
            volumeFogDisableShadows = '0', volumeFogUse16BitTexture = '1',
        }) do
            assert(C_CVar.GetCVarDefault(name) == default, name)
            assert(C_CVar.GetCVarDefault(string.upper(name)) == default, name)
        end
        "#,
    )
    .unwrap();
}
