//! Queries projected from already modeled simulator records.
use super::{
    borrow_state, borrow_state_mut, create_table, read_input, register_methods, set_table_array,
};
use crate::lua_api::state::ProfessionQualityInfo;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail ActionBarFrameDocumentation.lua:394; Forever:404.
    register_methods(
        state,
        "C_ActionBar",
        &[("GetProfessionQuality", profession_quality)],
    )?;
    // Retail and Forever CurrencyInfoDocumentation.lua:486,501.
    register_methods(
        state,
        "C_CurrencyInfo",
        &[
            ("PlayerHasMaxQuantity", max_quantity),
            ("PlayerHasMaxWeeklyQuantity", max_weekly_quantity),
        ],
    )?;
    // Retail and Forever TransmogSetsDocumentation.lua:247.
    register_methods(
        state,
        "C_TransmogSets",
        &[("GetSourceIDsForSlot", sources_for_slot)],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetActionProfessionQuality", supply_profession_quality)?
        .set_function("SetCurrencyQuantityObservation", supply_currency_quantity)?
        .set_function("SetTransmogSetSlotSources", supply_set_slot_sources)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct QualityInput {
    inventory_quality: i32,
    icon_inventory: String,
    icon_quality_container: String,
}

fn supply_profession_quality(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let input: Option<QualityInput> = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("invalid action quality: {err}")))?;
    let mut sim = borrow_state_mut(state)?;
    match input {
        Some(input) => {
            sim.action_profession_quality.insert(
                slot,
                ProfessionQualityInfo {
                    inventory_quality: input.inventory_quality,
                    icon_inventory: input.icon_inventory,
                    icon_quality_container: input.icon_quality_container,
                },
            );
        }
        None => {
            sim.action_profession_quality.remove(&slot);
        }
    }
    Ok(0)
}

fn profession_quality(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let tier = borrow_state(state)?
        .action_profession_quality
        .get(&slot)
        .map(|row| row.inventory_quality);
    state.push(tier.map_or(Val::Nil, |tier| Val::Num(f64::from(tier))));
    Ok(1)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CurrencyQuantityInput {
    currency_id: i32,
    quantity: i32,
    max_quantity: i32,
    quantity_earned_this_week: i32,
    max_weekly_quantity: i32,
    total_earned: i32,
    use_total_earned_for_max_qty: bool,
}

fn supply_currency_quantity(state: &mut LuaState) -> LuaResult<u32> {
    let input: CurrencyQuantityInput = read_input(state)?;
    if [
        input.quantity,
        input.max_quantity,
        input.quantity_earned_this_week,
        input.max_weekly_quantity,
        input.total_earned,
    ]
    .iter()
    .any(|value| *value < 0)
    {
        return Err(runtime_error("currency quantity must be nonnegative"));
    }
    #[cfg(feature = "client-wowforever")]
    let (previous_quantity, currency_id) = store_currency_quantity(state, &input)?;
    #[cfg(not(feature = "client-wowforever"))]
    store_currency_quantity(state, &input)?;
    #[cfg(feature = "client-wowforever")]
    dispatch_currency_display_update(state, previous_quantity, currency_id, input.quantity)?;
    Ok(0)
}

fn store_currency_quantity(
    state: &mut LuaState,
    input: &CurrencyQuantityInput,
) -> LuaResult<(i32, i32)> {
    let mut sim = borrow_state_mut(state)?;
    let row = sim
        .currency_info
        .get_mut(&input.currency_id)
        .ok_or_else(|| runtime_error("unknown currency ID"))?;
    let previous_quantity = row.quantity;
    row.quantity = input.quantity;
    row.max_quantity = input.max_quantity;
    row.quantity_earned_this_week = input.quantity_earned_this_week;
    row.max_weekly_quantity = input.max_weekly_quantity;
    row.total_earned = input.total_earned;
    row.use_total_earned_for_max_qty = input.use_total_earned_for_max_qty;
    Ok((previous_quantity, input.currency_id))
}

#[cfg(feature = "client-wowforever")]
fn dispatch_currency_display_update(
    state: &mut LuaState,
    previous_quantity: i32,
    currency_id: i32,
    quantity: i32,
) -> LuaResult<()> {
    // VERIFIED (R88h266): a native path carries all five declared fields.
    // INFERRED: this supplied write uses that path; gain source/destroy reason stay UNKNOWN.
    let change = i64::from(quantity) - i64::from(previous_quantity);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "CURRENCY_DISPLAY_UPDATE",
        &[
            Val::Num(f64::from(currency_id)),
            Val::Num(f64::from(quantity)),
            Val::Num(change as f64),
            Val::Nil,
            Val::Nil,
        ],
    )
}

fn max_quantity(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let at_max = borrow_state(state)?
        .currency_info
        .get(&id)
        .is_some_and(|row| {
            let quantity = if row.use_total_earned_for_max_qty {
                row.total_earned
            } else {
                row.quantity
            };
            row.max_quantity > 0 && quantity >= row.max_quantity
        });
    state.push(Val::Bool(at_max));
    Ok(1)
}

fn max_weekly_quantity(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let at_max = borrow_state(state)?
        .currency_info
        .get(&id)
        .is_some_and(|row| {
            row.max_weekly_quantity > 0 && row.quantity_earned_this_week >= row.max_weekly_quantity
        });
    state.push(Val::Bool(at_max));
    Ok(1)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SlotSourceInput {
    set_id: i32,
    slot: i32,
    sources: Vec<i64>,
}

fn supply_set_slot_sources(state: &mut LuaState) -> LuaResult<u32> {
    let input: SlotSourceInput = read_input(state)?;
    borrow_state_mut(state)?
        .transmog_sets
        .slot_sources
        .insert((input.set_id, input.slot), input.sources);
    Ok(0)
}

fn sources_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let set = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let sources = borrow_state(state)?
        .transmog_sets
        .slot_sources
        .get(&(set, slot))
        .cloned();
    let Some(sources) = sources else { return Ok(0) };
    let table = create_table(state);
    for (index, source) in sources.into_iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(source as f64));
    }
    state.push(table);
    Ok(1)
}

#[cfg(test)]
#[test]
fn profession_quality_projects_existing_overlay_row() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetActionProfessionQuality(1, '{"inventoryQuality":2,"iconInventory":"icon-a","iconQualityContainer":"container-a"}')
        A_Admin.SetActionProfessionQuality(2, '{"inventoryQuality":3,"iconInventory":"icon-b","iconQualityContainer":"container-b"}')
        assert(C_ActionBar.GetProfessionQuality(1) == 2)
        assert(C_ActionBar.GetProfessionQuality(2) == 3)
        assert(C_ActionBar.GetProfessionQualityInfo(1).inventoryQuality == 2)
        A_Admin.SetActionProfessionQuality(1, 'null')
        assert(C_ActionBar.GetProfessionQuality(1) == nil and C_ActionBar.GetProfessionQuality(2) == 3)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn currency_cap_queries_read_same_currency_row() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":2245,"quantity":399,"maxQuantity":400,"quantityEarnedThisWeek":100,"maxWeeklyQuantity":100,"totalEarned":405,"useTotalEarnedForMaxQty":false}')
        assert(C_CurrencyInfo.GetCurrencyInfo(2245).quantity == 399)
        assert(not C_CurrencyInfo.PlayerHasMaxQuantity(2245))
        assert(C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(2245))
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":2245,"quantity":399,"maxQuantity":400,"quantityEarnedThisWeek":99,"maxWeeklyQuantity":100,"totalEarned":405,"useTotalEarnedForMaxQty":true}')
        assert(C_CurrencyInfo.PlayerHasMaxQuantity(2245))
        assert(not C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(2245))
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":2245,"quantity":0,"maxQuantity":0,"quantityEarnedThisWeek":0,"maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false}')
        assert(not C_CurrencyInfo.PlayerHasMaxQuantity(2245) and not C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(2245))
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn set_slot_sources_share_existing_transmog_catalog() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":0,"sources":[101,102]}')
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":1,"sources":[103]}')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,0), ',') == '101,102')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,1), ',') == '103')
        assert(table.concat(C_TransmogOutfitInfo.GetSourceIDsForSlot(71,0), ',') == '101,102')
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":0,"sources":[201]}')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,0), ',') == '201')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,1), ',') == '103')
    "#,
        )
        .unwrap();
}
