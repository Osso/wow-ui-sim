//! Retail/PTR/Forever `C_Container` item queries over the bag and equipment
//! models: ContainerDocumentation.lua `PlayerHasHearthstone` and
//! `GetContainerItemEquipmentSetInfo` (identical in Retail 12.1.5 and Forever
//! 1.60.1), and `SetBagPortraitTexture` of every client.

use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Item 6948, Hearthstone. INFERRED R88g9 (native evidence pending): only this
/// carried item answers; toy hearthstones are not bag items.
const HEARTHSTONE_ITEM_ID: u32 = 6948;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_Container")?;
    table_set_rust_fn_static(state, namespace, "PlayerHasHearthstone", has_hearthstone)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "UseHearthstone", use_hearthstone)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetContainerItemEquipmentSetInfo",
        equipment_set_info,
    )
}

// ContainerDocumentation.lua: Retail and Forever :523, Mists, Era and Anniversary :402.
// Wrath has its own global function. VERIFIED R88h239 (Forever): an eligible item selects display 3, and a miss
// preserves the prior presentation. INFERRED: use sell-price eligibility
// until the native item-block predicate is identified.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn show_sell_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let sellable = {
        let sim = borrow_state(state)?;
        sim.bag_items
            .get(&(bag, slot))
            .filter(|item| item.stack_count > 0)
            .and_then(|item| sim.item_info(item.item_id))
            .is_some_and(|item| item.sell_price > 0)
    };
    if sellable {
        crate::lua_api::globals::real::cursor_presentation::display_vendor_hover(state)?;
    }
    Ok(0)
}

/// `itemID` of a carried Hearthstone, or nil.
fn has_hearthstone(state: &mut LuaState) -> LuaResult<u32> {
    let carried = borrow_state(state)?
        .bag_items
        .values()
        .any(|item| item.item_id == HEARTHSTONE_ITEM_ID);
    state.push(if carried {
        Val::Num(f64::from(HEARTHSTONE_ITEM_ID))
    } else {
        Val::Nil
    });
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn use_hearthstone(state: &mut LuaState) -> LuaResult<u32> {
    use super::item_location::ItemSlot;
    use super::item_spell::{item_cast::submit_item_use, item_equip::is_locked_at};
    let slot = {
        let sim = borrow_state(state)?;
        carried_hearthstone_slot(&sim)
            .map(|(bag, slot)| ItemSlot::Bag(bag, slot))
            .filter(|&slot| !is_locked_at(&sim, slot))
    };
    let used = match slot {
        Some(slot) => submit_item_use(state, slot, None)?,
        None => false,
    };
    state.push(Val::Bool(used));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn carried_hearthstone_slot(sim: &SimState) -> Option<(i32, i32)> {
    sim.bag_items
        .iter()
        .filter_map(|(&(bag, slot), item)| {
            let carried = sim_inventory::CARRIED_BAG_IDS.contains(&bag)
                && (1..=sim.inventory().bag_num_slots(bag)).contains(&slot);
            let hearthstone = item.item_id == HEARTHSTONE_ITEM_ID && item.stack_count > 0;
            (carried && hearthstone).then_some((bag, slot))
        })
        .min()
}

/// Names of the saved equipment sets that include the item ID in the slot.
/// INFERRED R88g9 (native evidence pending): sets match by item ID, in set
/// order, joined with ", "; an empty slot answers `false, ""`.
fn set_names_for_slot(sim: &SimState, bag: i32, slot: i32) -> Vec<String> {
    let Some(item) = sim.bag_items.get(&(bag, slot)) else {
        return Vec::new();
    };
    sim.equipment_manager
        .sets
        .iter()
        .filter(|set| set.item_ids.values().any(|id| *id == item.item_id))
        .map(|set| set.name.clone())
        .collect()
}

fn equipment_set_info(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let names = set_names_for_slot(&*borrow_state(state)?, bag, slot);
    state.push(Val::Bool(!names.is_empty()));
    let list = create_string(state, &names.join(", "));
    state.push(list);
    Ok(2)
}

/// Icon of the bag item in the bag's equipment slot, else the container's
/// own item record. INFERRED R88g9 (native evidence pending): a bag without
/// an item clears the texture.
fn bag_icon(sim: &SimState, bag: i32) -> Val {
    let Some(info) = sim.bag_info.get(&bag) else {
        return Val::Nil;
    };
    info.inventory_slot
        .and_then(|slot| sim.player.equipped_items.get(&slot))
        .map(|item| item.item_id)
        .or(info.item_id)
        .and_then(|id| sim.item_icon(id))
        .map_or(Val::Nil, |icon| Val::Num(f64::from(icon)))
}

/// `C_Container.SetBagPortraitTexture`; 3.3.5 has it as a global function.
pub(crate) fn bag_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    if !matches!(texture, Val::Table(_)) {
        return Err(runtime_error("SetBagPortraitTexture: expected a texture"));
    }
    let bag = i32::from_stack(state, 2)?;
    let icon = if bag == 0 && !crate::client_profile::ACTIVE.shares_retail_12_api() {
        // INFERRED: the Classic call draws the backpack for container 0.
        create_string(state, "Interface\\Buttons\\Button-Backpack-Up")
    } else {
        bag_icon(&*borrow_state(state)?, bag)
    };
    let key = state.gc.intern_string(b"SetTexture");
    let setter = state.gettable(texture, Val::Str(key))?;
    crate::lua_api::methods::call_function_state(state, setter, &[texture, icon])?;
    Ok(0)
}
