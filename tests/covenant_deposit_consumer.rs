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
