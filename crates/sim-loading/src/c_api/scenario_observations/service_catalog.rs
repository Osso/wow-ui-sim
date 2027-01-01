//! Host-supplied garrison service quotes and collectable vendor records.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, read_input, register_methods,
    set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::scenario_observations::service_catalog::CostQuote;
use sim_base::c_api::scenario_observations::service_catalog::ResearchKey;
pub(super) use sim_base::c_api::scenario_observations::service_catalog::ServiceCatalog;
use sim_base::c_api::scenario_observations::service_catalog::Vendor;
use std::collections::BTreeSet;

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
