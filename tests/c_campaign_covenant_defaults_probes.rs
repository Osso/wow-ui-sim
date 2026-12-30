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

#[cfg(not(classic_client_api))]
#[cfg(not(feature = "retail-12-1-5"))]
#[test]
fn non_retail_covenant_sanctum_scenario_keeps_previous_reward() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local rewards = C_CovenantSanctumUI.GetRenownRewardsForLevel(1, 5)
            if #rewards ~= 1 or rewards[1].name ~= "Path of Ascension" then return "reward" end
            if #C_CovenantSanctumUI.GetRenownRewardsForLevel(1, 6) ~= 0 then return "other-rewards" end
            if #C_CovenantSanctumUI.GetSoulCurrencies() ~= 0 then return "currencies" end
            local anima, maxAnima = C_CovenantSanctumUI.GetAnimaInfo()
            if anima ~= 0 or maxAnima ~= 0 then return "anima" end
            if C_CovenantSanctumUI.CanDepositAnima() ~= false then return "deposit" end
            if C_CovenantSanctumUI.DepositAnima() ~= nil then return "deposit-call" end
            if C_CovenantSanctumUI.EndInteraction() ~= nil then return "end" end
            if #C_CovenantSanctumUI.GetFeatures() ~= 0 then return "features" end
            return "ok"
            "#,
        )
        .expect("covenant sanctum defaults should be callable");

    assert_eq!(result, "ok");
    assert_current_tree_default(&env);
}

#[cfg(not(classic_client_api))]
#[cfg(not(feature = "retail-12-1-5"))]
fn assert_current_tree_default(env: &WowLuaEnv) {
    // VERIFIED R88h166: Forever marks the ID absent without a current ID or fallback.
    // The optional publisher pushes one nil; the interaction lifecycle is UNKNOWN.
    let (count, tree): (i32, Option<i32>) = env
        .eval("return select('#', C_CovenantSanctumUI.GetCurrentTalentTreeID()), C_CovenantSanctumUI.GetCurrentTalentTreeID()")
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(
        tree,
        if cfg!(feature = "client-wowforever") {
            None
        } else {
            Some(0)
        }
    );
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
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
