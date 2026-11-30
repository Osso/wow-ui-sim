//! The selected Retail sanctum upgrades tab projects the supplied deposit gate.
#![cfg(feature = "client-retail")]

#[test]
fn covenant_upgrade_button_reads_supplied_deposit_eligibility() {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let loaded =
        load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_CovenantSanctum"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_CovenantSanctum"));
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
