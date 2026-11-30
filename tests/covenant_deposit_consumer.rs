//! The selected Retail sanctum upgrades tab projects the supplied deposit gate.
#![cfg(feature = "client-retail")]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[test]
fn covenant_upgrade_button_reads_supplied_deposit_eligibility() {
    let env = prefork_full_ui_preload::load_full_game_ui().expect("full game UI should load");
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))")
        .expect("the selected load-on-demand Sanctum UI should load");
    env.exec(
        r#"
        local tab = CovenantSanctumFrame.UpgradesTab
        A_Admin.SetWorldContentAvailability('{"animaDepositAllowed":true}')
        tab:UpdateDepositButton()
        assert(tab.DepositButton:IsEnabled())
        A_Admin.SetWorldContentAvailability('{"animaDepositAllowed":false}')
        tab:UpdateDepositButton()
        assert(not tab.DepositButton:IsEnabled())
    "#,
    )
    .unwrap();
}

#[test]
fn covenant_original_currency_display_reads_supplied_anima_info() {
    for (id, limit) in [(2245, 2000), (3089, 4000)] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        env.exec(&format!("A_Admin.SetAnimaInfo({id}, {limit})"))
            .unwrap();
        env.exec("assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))")
            .unwrap();
        env.exec(&format!(r#"
            local tab = CovenantSanctumFrame.UpgradesTab
            local _, limit = C_CovenantSanctumUI.GetAnimaInfo()
            assert(limit == {limit}, "display limit must round-trip")
            local count = 0
            for frame in tab.CurrencyDisplayGroup.currencyFramePool:EnumerateActive() do
                count = count + 1
                assert(frame.currencyID == {id})
                assert(frame.Text:GetText() == GetCurrencyString({id}, nil, nil, false))
            end
            assert(count == 1, 'original tab must display the supplied anima currency')
        "#)).unwrap();
    }
}
