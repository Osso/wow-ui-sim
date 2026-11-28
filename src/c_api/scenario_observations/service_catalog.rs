//! Host-supplied garrison service quotes and collectable vendor records.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, read_input, register_methods,
    set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ServiceCatalog {
    reset_quotes: BTreeMap<u32, CostQuote>,
    research_quotes: Vec<ResearchQuote>,
    vendors: BTreeMap<u32, Vendor>,
}

#[derive(Debug, Default, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CostQuote {
    gold_cost: u64,
    currency_costs: Vec<CurrencyCost>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CurrencyCost {
    currency_type: u32,
    currency_quantity: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResearchKey {
    talent_id: u32,
    research_rank: u32,
    tree_id: u32,
    point_index: u32,
    is_respec: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResearchQuote {
    key: ResearchKey,
    cost: CostQuote,
    duration_secs: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Vendor {
    creature_name: String,
    zone_name: Option<String>,
    currency_type: Option<u32>,
    cost: Option<u64>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog: ServiceCatalog = read_input(state)?;
    let mut research_keys = BTreeSet::new();
    if catalog
        .research_quotes
        .iter()
        .any(|row| !research_keys.insert(row.key))
    {
        return Err(runtime_error("duplicate garrison research quote selector"));
    }
    borrow_state_mut(state)?
        .scenario_observations
        .service_catalog = catalog;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever GarrisonInfoDocumentation.lua:376,392.
    register_methods(
        state,
        "C_Garrison",
        &[
            ("GetTalentTreeResetInfo", reset_info),
            ("GetTalentTreeTalentPointResearchInfo", research_info),
        ],
    )?;
    // Retail and Forever ContentTrackingDocumentation.lua:166.
    register_methods(
        state,
        "C_ContentTracking",
        &[("GetVendorTrackingInfo", vendor_info)],
    )
}

fn push_cost(state: &mut LuaState, quote: CostQuote) {
    let table = create_table(state);
    for (index, cost) in quote.currency_costs.into_iter().enumerate() {
        let entry = create_table_with_fields(
            state,
            &[
                ("currencyType", Val::Num(f64::from(cost.currency_type))),
                ("currencyQuantity", Val::Num(cost.currency_quantity as f64)),
            ],
        );
        set_table_array(state, table, index as i64 + 1, entry);
    }
    state.push(Val::Num(quote.gold_cost as f64));
    state.push(table);
}

fn reset_info(state: &mut LuaState) -> LuaResult<u32> {
    let tree = u32::from_stack(state, 1)?;
    let quote = borrow_state(state)?
        .scenario_observations
        .service_catalog
        .reset_quotes
        .get(&tree)
        .cloned()
        .unwrap_or_default();
    push_cost(state, quote);
    Ok(2)
}

fn research_info(state: &mut LuaState) -> LuaResult<u32> {
    let key = ResearchKey {
        talent_id: u32::from_stack(state, 1)?,
        research_rank: u32::from_stack(state, 2)?,
        tree_id: u32::from_stack(state, 3)?,
        point_index: u32::from_stack(state, 4)?,
        is_respec: bool::from_stack(state, 5)?,
    };
    let quote = borrow_state(state)?
        .scenario_observations
        .service_catalog
        .research_quotes
        .iter()
        .find(|row| row.key == key)
        .cloned();
    let (cost, duration) = quote.map_or((CostQuote::default(), 0), |row| {
        (row.cost, row.duration_secs)
    });
    push_cost(state, cost);
    state.push(Val::Num(f64::from(duration)));
    Ok(3)
}

fn vendor_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let vendor = borrow_state(state)?
        .scenario_observations
        .service_catalog
        .vendors
        .get(&id)
        .cloned();
    let Some(vendor) = vendor else { return Ok(0) };
    let row = vendor_table(state, vendor);
    state.push(row);
    Ok(1)
}

fn vendor_table(state: &mut LuaState, vendor: Vendor) -> Val {
    let creature = create_string(state, &vendor.creature_name);
    let zone = vendor
        .zone_name
        .as_ref()
        .map_or(Val::Nil, |name| create_string(state, name));
    create_table_with_fields(
        state,
        &[
            ("creatureName", creature),
            ("zoneName", zone),
            (
                "currencyType",
                vendor
                    .currency_type
                    .map_or(Val::Nil, |id| Val::Num(f64::from(id))),
            ),
            (
                "cost",
                vendor.cost.map_or(Val::Nil, |cost| Val::Num(cost as f64)),
            ),
        ],
    )
}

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
