//! Wrath pet stable: slot 0 is the current pet, slots 1 to 4 are stable slots.
//!
//! Consumer: Wrath `PetStable.lua`, `PetStable.xml`, `StaticPopup.lua`.
//! Pets are the `C_StableInfo` records that `A_Admin.SetStablePetInfo` supplies.

use super::super::flag;
use crate::c_api::c_stable_info::active_list::PetInfo;
use crate::c_api::c_stable_info::food_catalog::family_foods;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{CursorInfo, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const CURRENT_PET: u32 = 0;
const STABLE_SLOTS: u32 = 4;
/// Copper price of stable slots 1 to 4 (INFERRED: 3.3.5 `StableSlotPrices`).
const SLOT_PRICES: [i64; STABLE_SLOTS as usize] = [500, 50_000, 500_000, 1_500_000];

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("OpenPetStable", open_pet_stable)
}

/// The stable master's greeting.
fn open_pet_stable(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.pet_stables_open = true;
        sim.wrath_legacy.selected_stable_pet = None;
    }
    dispatch_event_now(state, "PET_STABLE_SHOW", &[])?;
    Ok(0)
}

fn pet_in(state: &LuaState, slot: u32) -> LuaResult<Option<PetInfo>> {
    Ok(borrow_state(state)?
        .stable_pet_slots
        .get(&slot)
        .and_then(Clone::clone))
}

fn push_number(state: &mut LuaState, number: f64) -> LuaResult<u32> {
    state.push(Val::Num(number));
    Ok(1)
}

fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

pub(super) fn is_at_stable_master(state: &mut LuaState) -> LuaResult<u32> {
    let open = borrow_state(state)?.pet_stables_open;
    state.push(flag(open));
    Ok(1)
}

pub(super) fn get_num_stable_slots(state: &mut LuaState) -> LuaResult<u32> {
    let slots = borrow_state(state)?.wrath_legacy.stable_slots;
    push_number(state, f64::from(slots))
}

pub(super) fn get_num_stable_pets(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        (1..=STABLE_SLOTS)
            .filter(|slot| sim.stable_pet_slots.get(slot).is_some_and(Option::is_some))
            .count()
    };
    push_number(state, count as f64)
}

fn next_price(sim: &SimState) -> Option<i64> {
    let bought = usize::try_from(sim.wrath_legacy.stable_slots).ok()?;
    SLOT_PRICES.get(bought).copied()
}

pub(super) fn get_next_stable_slot_cost(state: &mut LuaState) -> LuaResult<u32> {
    let price = next_price(&*borrow_state(state)?).unwrap_or(0);
    push_number(state, price as f64)
}

pub(super) fn buy_stable_slot(state: &mut LuaState) -> LuaResult<u32> {
    let bought = {
        let mut sim = borrow_state_mut(state)?;
        let Some(price) = next_price(&sim).filter(|_| sim.pet_stables_open) else {
            return Ok(0);
        };
        let affordable = sim.player.money >= price;
        if affordable {
            sim.player.money -= price;
            sim.wrath_legacy.stable_slots += 1;
        }
        affordable
    };
    if bought {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "PET_STABLE_UPDATE", &[])?;
    } else {
        let message = crate::c_api::global_val(state, "ERR_NOT_ENOUGH_MONEY");
        dispatch_event_now(state, "UI_ERROR_MESSAGE", &[message])?;
    }
    Ok(0)
}

/// `icon, name, level, family, talentTree`; nothing for an empty slot.
pub(super) fn get_stable_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let Some(pet) = pet_in(state, slot)? else {
        return Ok(0);
    };
    state.push(Val::Num(pet.number_field("icon")));
    push_text(state, pet.text_field("name"));
    state.push(Val::Num(pet.number_field("level")));
    push_text(state, pet.text_field("familyName"));
    push_text(state, pet.text_field("specialization"));
    Ok(5)
}

fn push_foods(state: &mut LuaState, slot: u32) -> LuaResult<u32> {
    let Some(pet) = pet_in(state, slot)? else {
        return Ok(0);
    };
    let mut count = 0;
    for food in family_foods(pet.text_field("familyName")) {
        push_text(state, food);
        count += 1;
    }
    Ok(count)
}

pub(super) fn get_stable_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    push_foods(state, slot)
}

pub(super) fn get_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    push_foods(state, CURRENT_PET)
}

pub(super) fn get_pet_talent_tree(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pet) = pet_in(state, CURRENT_PET)? else {
        return Ok(0);
    };
    push_text(state, pet.text_field("specialization"));
    Ok(1)
}

pub(super) fn get_selected_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.wrath_legacy.selected_stable_pet;
    push_number(state, selected.map_or(-1.0, f64::from))
}

fn held_pet(state: &LuaState) -> LuaResult<Option<u32>> {
    Ok(match borrow_state(state)?.cursor_item {
        Some(CursorInfo::StablePet { slot }) => Some(slot),
        _ => None,
    })
}

fn swap_pets(sim: &mut SimState, origin: u32, destination: u32) {
    if origin == destination {
        return;
    }
    let moved = sim.stable_pet_slots.remove(&origin).flatten();
    let displaced = sim.stable_pet_slots.remove(&destination).flatten();
    for (slot, pet) in [(destination, moved), (origin, displaced)] {
        let pet = pet.map(|mut pet| {
            pet.set_slot(slot);
            pet
        });
        sim.stable_pet_slots.insert(slot, pet);
    }
}

/// Selects a slot, or drops the held pet there. 1 when the slot can be used.
pub(super) fn click_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if slot > borrow_state(state)?.wrath_legacy.stable_slots {
        return Ok(0);
    }
    let held = held_pet(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.wrath_legacy.selected_stable_pet = Some(slot);
        if let Some(origin) = held {
            swap_pets(&mut sim, origin, slot);
        }
    }
    if held.is_some() {
        cursor_model::clear(state)?;
        cursor_model::legacy_changed(state);
        dispatch_event_now(state, "PET_STABLE_UPDATE", &[])?;
    }
    push_number(state, 1.0)
}

pub(super) fn pickup_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if borrow_state(state)?.pet_stables_open && pet_in(state, slot)?.is_some() {
        cursor_model::place(state, CursorInfo::StablePet { slot })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}
