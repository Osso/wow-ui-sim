pub(super) use sim_loading::c_api::scenario_observations::service_catalog::register;
pub(super) use sim_loading::c_api::scenario_observations::service_catalog::supply;
#[cfg(test)]
const GARRISON_CASE: &str = r#"
    A_Admin.SetServiceCatalog('{"resetQuotes":{"1":{"goldCost":110,"currencyCosts":[{"currencyType":300,"currencyQuantity":25}]},"2":{"goldCost":220,"currencyCosts":[{"currencyType":400,"currencyQuantity":35}]}},"researchQuotes":[{"key":{"talentId":11,"researchRank":1,"treeId":1,"pointIndex":2,"isRespec":false},"cost":{"goldCost":330,"currencyCosts":[{"currencyType":500,"currencyQuantity":45}]},"durationSecs":100},{"key":{"talentId":11,"researchRank":1,"treeId":1,"pointIndex":2,"isRespec":true},"cost":{"goldCost":440,"currencyCosts":[{"currencyType":600,"currencyQuantity":55}]},"durationSecs":200}]}')
    local gold,costs = C_Garrison.GetTalentTreeResetInfo(1)
    assert(gold == 110 and #costs == 1 and costs[1].currencyType == 300 and costs[1].currencyQuantity == 25)
    gold,costs = C_Garrison.GetTalentTreeResetInfo(2)
    assert(gold == 220 and #costs == 1 and costs[1].currencyType == 400 and costs[1].currencyQuantity == 35)
    local duration
    gold,costs,duration = C_Garrison.GetTalentTreeTalentPointResearchInfo(11,1,1,2,false)
    assert(gold == 330 and #costs == 1 and costs[1].currencyType == 500 and costs[1].currencyQuantity == 45 and duration == 100)
    gold,costs,duration = C_Garrison.GetTalentTreeTalentPointResearchInfo(11,1,1,2,true)
    assert(gold == 440 and #costs == 1 and costs[1].currencyType == 600 and costs[1].currencyQuantity == 55 and duration == 200)
    gold,costs,duration = C_Garrison.GetTalentTreeTalentPointResearchInfo(11,2,1,2,true)
    assert(gold == 0 and #costs == 0 and duration == 0)
    A_Admin.SetServiceCatalog('{}')
    gold,costs = C_Garrison.GetTalentTreeResetInfo(1)
    assert(gold == 0 and #costs == 0)
"#;

#[cfg(test)]
#[test]
fn garrison_quotes_preserve_costs_and_all_selectors() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(GARRISON_CASE)
        .unwrap();
}

#[cfg(test)]
#[test]
fn vendor_tracking_catalog_projects_distinct_optional_fields() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetServiceCatalog('{"vendors":{"30":{"creatureName":"First Vendor","zoneName":"First Zone","currencyType":500,"cost":123},"40":{"creatureName":"Second Vendor","cost":456}}}')
        local a,b = C_ContentTracking.GetVendorTrackingInfo(30), C_ContentTracking.GetVendorTrackingInfo(40)
        assert(a.creatureName == 'First Vendor' and a.zoneName == 'First Zone' and a.currencyType == 500 and a.cost == 123)
        assert(b.creatureName == 'Second Vendor' and b.zoneName == nil and b.currencyType == nil and b.cost == 456)
        a.creatureName = 'Changed'
        assert(C_ContentTracking.GetVendorTrackingInfo(30).creatureName == 'First Vendor')
        A_Admin.SetServiceCatalog('{}')
        assert(select('#', C_ContentTracking.GetVendorTrackingInfo(30)) == 0)
    "#).unwrap();
}
