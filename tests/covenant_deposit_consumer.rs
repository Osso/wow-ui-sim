//! The selected Retail sanctum upgrades tab projects supplied sanctum observations.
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
fn original_sanctum_currency_rows_follow_supplied_soul_currencies() {
    for ids in ["2245", "2245,3089"] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        env.exec(&format!("A_Admin.SetSanctumSoulCurrencies({{{ids}}})"))
            .unwrap();
        env.exec("assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))")
            .unwrap();
        env.exec(&format!(r#"
            local expected = {{[1813]=true}}
            for _, id in ipairs({{{ids}}}) do expected[id] = true end
            local group = CovenantSanctumFrame.UpgradesTab.CurrencyDisplayGroup
            local actual = {{}}
            for frame in group.currencyFramePool:EnumerateActive() do
                actual[frame.currencyID] = true
                assert(expected[frame.currencyID], 'unexpected currency row')
            end
            for id in pairs(expected) do
                assert(actual[id], 'missing currency row: '..id)
            end
        "#)).unwrap();
    }
}

#[test]
fn original_sanctum_travel_selection_follows_supplied_feature() {
    for tree in [123, 456] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        env.exec(&format!(r#"
            A_Admin.SetCovenantRenown(1, 1, {{{{level=1,locked=false,isMilestone=false,isCapstone=false}}}}, false, false)
            A_Admin.SetSanctumFeatures({{{{garrTalentTreeID={tree},featureType=Enum.GarrTalentFeatureType.TravelPortals,uiOrder=1}}}})
            A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.CovenantSanctum)
            local panel = CovenantSanctumFrame
            assert(panel:IsShown(), 'original sanctum panel not shown')
            assert(panel.UpgradesTab:GetSelectedTree() == {tree}, 'travel tree selection')
        "#)).unwrap();
    }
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
