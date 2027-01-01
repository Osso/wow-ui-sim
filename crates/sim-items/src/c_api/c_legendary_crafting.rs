use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::c_legendary_crafting::CurrencyCost;
pub use sim_base::c_api::c_legendary_crafting::RuneforgeAvailability;
pub use sim_base::c_api::c_legendary_crafting::RuneforgeInteraction;
#[cfg(modern_retail_api)]
use sim_base::c_api::c_legendary_crafting::RuneforgePower;
#[cfg(modern_retail_api)]
pub mod crafting;

/// VERIFIED (clean-room answer 508).
#[cfg(modern_retail_api)]
pub const LEGENDARY_CRAFT_SPELL_ID: u32 = 288_097;

/// `Enum.PlayerInteractionType.LegendaryCrafting`,
/// PlayerInteractionManagerConstantsDocumentation.lua:61.
const LEGENDARY_CRAFTING_INTERACTION: i32 = 48;

#[cfg(modern_retail_api)]
pub fn get_craft_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(LEGENDARY_CRAFT_SPELL_ID)));
    Ok(1)
}

/// WM33-A: close the legendary-crafting target, then submit a close request
/// whenever transport exists, whether or not a target closed.
pub fn close_runeforge_interaction(state: &mut LuaState) -> LuaResult<u32> {
    close_runeforge_target(state)?;
    submit_runeforge_close_request(state)?;
    Ok(0)
}

fn close_runeforge_target(state: &mut LuaState) -> LuaResult<()> {
    let close_callback_installed = {
        let interaction = &borrow_state(state)?.runeforge_interaction;
        let is_runeforge_target = interaction.interaction_type == LEGENDARY_CRAFTING_INTERACTION
            && !interaction.target_guid.is_empty();
        if !is_runeforge_target {
            return Ok(());
        }
        interaction.close_callback_installed
    };
    if close_callback_installed {
        // State is not cleared first, so a Lua close re-entering from this
        // event repeats the whole sequence before the outer close resumes.
        dispatch_event_now(state, "RUNEFORGE_LEGENDARY_CRAFTING_CLOSED", &[])?;
    }
    // The hide carries the type current at dispatch: zero after a nested reset.
    let hide_type = borrow_state(state)?.runeforge_interaction.interaction_type;
    dispatch_event_now(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
        &[Val::Num(f64::from(hide_type))],
    )?;
    reset_runeforge_target(&mut borrow_state_mut(state)?.runeforge_interaction);
    Ok(())
}

fn reset_runeforge_target(interaction: &mut RuneforgeInteraction) {
    interaction.interaction_type = 0;
    interaction.target_guid.clear();
    interaction.close_callback_installed = false;
}

fn submit_runeforge_close_request(state: &mut LuaState) -> LuaResult<()> {
    let interaction = &mut borrow_state_mut(state)?.runeforge_interaction;
    if interaction.transport_available {
        interaction.submitted_close_requests += 1;
    }
    Ok(())
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRuneforgeAvailability", set_availability)
}

fn set_availability(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let availability = serde_json::from_str(&input).map_err(|error| {
        rilua::runtime_error(format!("Invalid runeforge availability: {error}"))
    })?;
    borrow_state_mut(state)?.runeforge_availability = availability;
    Ok(0)
}

pub fn register_open_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Retail and Forever LegendaryCraftingDocumentation.lua:81–87,125–131,199–219,245–257.
    for (name, handler) in [
        (
            "GetRuneforgeLegendaryCurrencies",
            currencies as rilua::RustFn,
        ),
        ("GetRuneforgeModifiers", modifiers),
        ("IsRuneforgeLegendary", is_legendary),
        ("IsRuneforgeLegendaryMaxLevel", is_max_level),
        ("IsValidRuneforgeBaseItem", is_base_item),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub fn push_ids(state: &mut LuaState, ids: Vec<u32>) -> LuaResult<u32> {
    let table = create_table(state);
    for (i, id) in ids.into_iter().enumerate() {
        super::helpers::set_table_array(state, table, i as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(table);
    Ok(1)
}

fn currencies(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .runeforge_availability
        .currencies
        .clone();
    push_ids(state, ids)
}

fn modifiers(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .runeforge_availability
        .modifier_items
        .clone();
    push_ids(state, ids)
}

fn is_legendary(state: &mut LuaState) -> LuaResult<u32> {
    item_matches(state, |a| &a.legendary_items)
}

fn is_max_level(state: &mut LuaState) -> LuaResult<u32> {
    item_matches(state, |a| &a.max_level_items)
}

fn is_base_item(state: &mut LuaState) -> LuaResult<u32> {
    item_matches(state, |a| &a.base_items)
}

fn item_matches(
    state: &mut LuaState,
    ids: impl Fn(&RuneforgeAvailability) -> &[u32],
) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    let slot = super::item_location::read_numeric_item_slot(state, location);
    let matched = {
        let sim = borrow_state(state)?;
        slot.and_then(|slot| slot.item_id(&sim))
            .is_some_and(|id| ids(&sim.runeforge_availability).contains(&id))
    };
    state.push(Val::Bool(matched));
    Ok(1)
}

pub fn register_catalog_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Retail and Forever LegendaryCraftingDocumentation.lua:57,90,134,149,229.
    for (name, handler) in [
        ("GetRuneforgeLegendaryCost", base_cost as rilua::RustFn),
        ("GetRuneforgeLegendaryUpgradeCost", upgrade_cost),
        ("IsUpgradeItemValidForRuneforgeLegendary", valid_upgrade),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

fn owned_item_id(state: &mut LuaState, index: i32) -> LuaResult<Option<u32>> {
    let location = stack_val(state, index);
    let slot = super::item_location::read_numeric_item_slot(state, location);
    let sim = borrow_state(state)?;
    Ok(slot.and_then(|slot| slot.item_id(&sim)))
}

pub fn missing_observation(kind: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("No supplied runeforge {kind}"))
}

pub fn push_record(state: &mut LuaState, record: impl serde::Serialize) -> LuaResult<u32> {
    let json = serde_json::to_value(record)
        .map_err(|error| rilua::runtime_error(format!("Invalid runeforge record: {error}")))?;
    let value = super::helpers::allocate_lua_value_from_json(state, &json);
    state.push(value);
    Ok(1)
}

fn base_cost(state: &mut LuaState) -> LuaResult<u32> {
    let id = owned_item_id(state, 1)?.ok_or_else(|| missing_observation("base item"))?;
    let costs = borrow_state(state)?
        .runeforge_availability
        .base_costs
        .get(&id)
        .cloned()
        .ok_or_else(|| missing_observation("base cost"))?;
    push_record(state, costs)
}

fn lookup_upgrade(state: &mut LuaState) -> LuaResult<Option<Vec<CurrencyCost>>> {
    let legendary = owned_item_id(state, 1)?;
    let upgrade = owned_item_id(state, 2)?;
    let sim = borrow_state(state)?;
    let offer = sim
        .runeforge_availability
        .upgrade_offers
        .iter()
        .find(|offer| {
            Some(offer.legendary_item_id) == legendary && Some(offer.upgrade_item_id) == upgrade
        });
    Ok(offer.map(|offer| offer.costs.clone()))
}

fn valid_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let valid = lookup_upgrade(state)?.is_some();
    state.push(Val::Bool(valid));
    Ok(1)
}

fn upgrade_cost(state: &mut LuaState) -> LuaResult<u32> {
    let costs = lookup_upgrade(state)?.ok_or_else(|| missing_observation("upgrade offer"))?;
    push_record(state, costs)
}
