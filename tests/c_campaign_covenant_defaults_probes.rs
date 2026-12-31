#![cfg(modern_retail_api)]
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn retail_missing_anima_record_returns_currency_id_and_zero_limit() {
    let env = env();
    let result: (i32, i32, i32) = env
        .eval(
            r#"
            local resultCount = select('#', C_CovenantSanctumUI.GetAnimaInfo())
            local animaCurrencyID, reservoirLimit = C_CovenantSanctumUI.GetAnimaInfo()
            return animaCurrencyID, reservoirLimit, resultCount
            "#,
        )
        .expect("missing anima record should return the native pair");
    assert_eq!(result, (1813, 0, 2));
}

#[test]
fn covenant_sanctum_starts_without_progress() {
    let env = env();
    env.exec(
        r#"
        assert(#C_CovenantSanctumUI.GetRenownRewardsForLevel(1, 5) == 0)
        assert(#C_CovenantSanctumUI.GetSoulCurrencies() == 0)
        assert(#C_CovenantSanctumUI.GetFeatures() == 0)
        assert(C_CovenantSanctumUI.CanDepositAnima() == false)
        assert(select('#', C_CovenantSanctumUI.DepositAnima()) == 0)
        assert(select('#', C_CovenantSanctumUI.EndInteraction()) == 0)
        "#,
    )
    .expect("the sanctum calls answer without progress");
}

#[test]
fn sanctum_current_tree_observes_absence_and_distinct_supplied_ids() {
    let env = env();
    env.exec(
        r#"
        local function check(expected)
            assert(select('#', C_CovenantSanctumUI.GetCurrentTalentTreeID()) == 1)
            assert(C_CovenantSanctumUI.GetCurrentTalentTreeID() == expected)
        end
        check(nil)
        A_Admin.SetCurrentGarrisonTalentTree(276)
        check(276)
        A_Admin.SetCurrentGarrisonTalentTree(277)
        check(277)
        A_Admin.SetCurrentGarrisonTalentTree(nil)
        check(nil)
        "#,
    )
    .unwrap();
}
