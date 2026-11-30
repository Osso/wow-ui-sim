//! Original challenge-mode party menu state.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn original_party_menu_reflects_challenge_run_lifetime() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_UnitPopupShared"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_UnitPopupShared"));
            env.exec(r#"
                local abandon = UnitPopupPartyInstanceAbandonButtonMixin
                local uninvite = UnitPopupUninviteButtonMixin
                assert(debug.getinfo(abandon.CanShow, "S").source:find("UnitPopupSharedButtonMixins.lua", 1, true))
                assert(not abandon:CanShow({}) and uninvite:IsEnabled({}))
                A_Admin.StartChallengeRun({mapChallengeModeID=9001, eventMapID=7001, level=2,
                    affixIDs={}, wasActiveKeystoneCharged=false, numDeaths=0, timeLost=0})
                assert(abandon:CanShow({}) and not uninvite:IsEnabled({}))
                A_Admin.ClearChallengeRun()
                assert(not abandon:CanShow({}) and uninvite:IsEnabled({}))
            "#).unwrap();
        },
    );
}
