use super::item_spec_derive::item_spec_input;
use crate::c_api::classic_bag_slots;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::state::CursorItemOrigin;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(modern_retail_api)]
use sim_base::c_api::ammo_slot;
#[cfg(modern_retail_api)]
use sim_base::c_api::item_spell::cursor_slot_compatibility::PROFESSION_CLASS;
#[cfg(modern_retail_api)]
use sim_base::c_api::item_spell::cursor_slot_compatibility::UNLISTED_PROFESSION_KEY;
pub(super) use sim_base::c_api::item_spell::cursor_slot_compatibility::cursor_owned_item;
pub(crate) use sim_base::c_api::item_spell::cursor_slot_compatibility::is_item_compatible;
use sim_base::c_api::item_spell::cursor_slot_compatibility::is_reagent_bag;
#[cfg(modern_retail_api)]
use sim_base::c_api::item_spell::cursor_slot_compatibility::profession_key;
#[cfg(modern_retail_api)]
const MAX_SLOT_ARGUMENT: f64 = 4_294_967_295.0;
/// Public slot 0 after the decrement.
#[cfg(modern_retail_api)]
const NATIVE_AMMO_SLOT: u32 = u32::MAX;

#[cfg(modern_retail_api)]
pub fn can_cursor_go_in_slot(state: &mut LuaState) -> LuaResult<u32> {
    let native_slot = read_native_slot(state)?;
    let primaries = primary_profession_skill_lines(state);
    let compatible = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        if native_slot == NATIVE_AMMO_SLOT {
            ammo_slot::cursor_ammo(&sim).is_some()
        } else {
            is_cursor_compatible(&sim, native_slot, primaries)
        }
    };
    state.push(Val::Bool(compatible));
    Ok(1)
}

/// Classic paper dolls ask with the native global; the Cata variant that
/// Mists, Era and Anniversary ship also asks through `C_PaperDollInfo`.
pub fn register_classic(state: &mut LuaState) -> LuaResult<()> {
    let has_namespace = match ACTIVE {
        ClientProfile::Wrath => false,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => true,
        _ => return Ok(()),
    };
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "CursorCanGoInSlot", classic_can_go_in_slot)?;
    if has_namespace {
        let ns = crate::c_api::ensure_namespace(state, "C_PaperDollInfo")?;
        table_set_rust_fn_static(state, ns, "CanCursorCanGoInSlot", classic_can_go_in_slot)?;
        #[cfg(classic_client_api)]
        table_set_rust_fn_static(
            state,
            ns,
            "CanAutoEquipCursorItem",
            can_auto_equip_cursor_item,
        )?;
    }
    Ok(())
}

// Slot 0 is the classic ammo slot, which no modeled item fits.
fn classic_can_go_in_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let primaries = primary_profession_skill_lines(state);
    let compatible = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        classic_slot_accepts(&sim, slot, primaries)
    };
    state.push(Val::Bool(compatible));
    Ok(1)
}

/// The bag slot numbers differ per classic client, so the bag model decides
/// them; the masks below carry the modern numbers.
fn classic_slot_accepts(sim: &SimState, slot: u32, primaries: [Option<i32>; 2]) -> bool {
    if classic_bag_slots::bag_of_slot(sim, slot as i32).is_some() {
        return cursor_owned_item(sim)
            .is_some_and(|(item_id, _)| classic_bag_slots::is_bag(item_id));
    }
    slot.checked_sub(1)
        .is_some_and(|native_slot| is_cursor_compatible(sim, native_slot, primaries))
}

/// INFERRED auto-equip policy: use compatible modeled equipment slots,
/// prefer an empty one, then replace the first valid occupied slot.
pub fn auto_equip_slot(state: &LuaState) -> LuaResult<Option<i32>> {
    let primaries = primary_profession_skill_lines(state);
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let mut compatible =
        (1..=29).filter(|slot| is_cursor_compatible(&sim, (*slot - 1) as u32, primaries));
    let first = compatible.next();
    let empty = first
        .into_iter()
        .chain(compatible)
        .find(|slot| !sim.player.equipped_items.contains_key(slot));
    Ok(empty.or(first))
}

#[cfg(not(feature = "client-wrath"))]
pub fn can_auto_equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let can_equip = auto_equip_slot(state)?.is_some();
    state.push(Val::Bool(can_equip));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn register_profession_query(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_TradeSkillUI")?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetProfessionForCursorItem",
        profession_for_cursor_item,
    )
}

/// The profession of the held tool or accessory; nil for each other item.
#[cfg(modern_retail_api)]
fn profession_for_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let profession = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        cursor_owned_item(&sim)
            .and_then(|(item_id, _)| item_spec_input(item_id))
            .filter(|item| item.class == PROFESSION_CLASS)
            .and_then(|item| profession_key(item.subclass))
            .filter(|key| *key != UNLISTED_PROFESSION_KEY)
    };
    state.push(profession.map_or(Val::Nil, |key| Val::Num(f64::from(key))));
    Ok(1)
}

/// Range-check, then decrement before truncation; public 0 wraps to all-ones.
#[cfg(modern_retail_api)]
fn read_native_slot(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    match rilua::table_security::unwrap_secret(state, value)? {
        Val::Num(slot) if (0.0..=MAX_SLOT_ARGUMENT).contains(&slot) => {
            let decremented = (slot - 1.0).trunc() as i64;
            Ok(decremented as u32)
        }
        _ => Err(rilua::runtime_error(
            "C_PaperDollInfo.CanCursorCanGoInSlot: expected slotIndex",
        )),
    }
}

fn is_cursor_compatible(sim: &SimState, native_slot: u32, primaries: [Option<i32>; 2]) -> bool {
    let Some((item_id, origin)) = cursor_owned_item(sim) else {
        return false;
    };
    let contents_allowed =
        is_container_exempt(native_slot) || !holds_contents(sim, origin, item_id);
    contents_allowed && is_item_compatible(sim, item_id, native_slot, primaries)
}

fn is_container_exempt(native_slot: u32) -> bool {
    matches!(native_slot, 30..=34 | 63..=68 | 100..=104)
}

/// A reagent bag and the reagent bag slot take only each other.
pub(crate) fn bag_fits_container(item_id: u32, bag: i32) -> bool {
    let reagent_bag = item_spec_input(item_id)
        .is_some_and(|item| is_reagent_bag(item.inventory_type, item.subclass));
    reagent_bag == sim_inventory::is_reagent_bag_id(bag)
}

/// A container's contents are modeled only for an equipped bag.
fn holds_contents(sim: &SimState, origin: CursorItemOrigin, item_id: u32) -> bool {
    let CursorItemOrigin::Equipped { slot } = origin else {
        return false;
    };
    let mut bags = sim
        .bag_info
        .iter()
        .filter(|(_, bag)| bag.inventory_slot == Some(slot) && bag.item_id == Some(item_id));
    bags.any(|(&bag_id, _)| sim.bag_items.keys().any(|&(bag, _)| bag == bag_id))
}
