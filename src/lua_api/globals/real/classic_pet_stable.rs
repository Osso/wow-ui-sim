//! Pet stable windows of Wrath, Mists, Era and Anniversary over one state: the slot
//! records that `A_Admin.SetStablePetInfo` supplies, the bought slots and the selection.
//!
//! Consumers: `PetStable.lua` and `PetStable.xml` (Wrath FrameXML, `Classic/` on Era
//! and Anniversary, `Cata/` on Mists) and Wrath `StaticPopup.lua`.
//!
//! Mists, Era and Anniversary follow clean-room answer 197 (Mists VERIFIED, the other two
//! INFERRED); Wrath keeps what its stock Lua reads.

use crate::c_api::c_stable_info::active_list::PetInfo;
use crate::c_api::c_stable_info::food_catalog::family_foods;
use crate::lua_api::globals::real::{cursor_model, pet_bar::change};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{CursorInfo, SimState};
use crate::lua_api::wrath_arguments::convert_number;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
#[cfg(classic_client_api)]
use {
    crate::c_api::helpers::ensure_namespace, crate::client_profile::ACTIVE,
    crate::lua_api::methods::extract_frame_id, crate::lua_bridge::table_set_rust_fn_static,
    crate::widget::WidgetType, rilua::LuaApiMut,
};

/// Slot key of the current pet. Wrath numbers it 0; Era and Anniversary number it 1
/// (`Classic/PetStable.xml:42`); Mists has five active slots from 1.
const CURRENT_PET: u32 = if cfg!(feature = "client-wrath") { 0 } else { 1 };
/// Stable slots for sale: 4 on Wrath, 2 on Era and Anniversary (`NUM_PET_STABLE_SLOTS`).
/// No Mists price row is supplied.
const SLOTS_FOR_SALE: u32 = if cfg!(feature = "client-wrath") {
    4
} else if cfg!(feature = "client-mists") {
    0
} else {
    2
};
/// Copper price of the stable slots in order (INFERRED: 3.3.5 `StableSlotPrices`; the
/// first two are the vanilla prices).
const SLOT_PRICES: [i64; 4] = [500, 50_000, 500_000, 1_500_000];
/// Mists: 5 active slots, then 20 pages of 10 (`Cata/PetStable.lua:1-3`).
#[cfg(classic_client_api)]
const MISTS_LAST_SLOT: u32 = 5 + 20 * 10;

#[cfg(classic_client_api)]
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let globals: [(&str, rilua::RustFn); 10] = [
        ("GetStablePetInfo", get_stable_pet_info),
        ("GetStablePetFoodTypes", get_stable_pet_food_types),
        ("PickupStablePet", pickup_stable_pet),
        ("ClickStablePet", click_stable_pet),
        ("GetSelectedStablePet", get_selected_stable_pet),
        ("GetNumStableSlots", get_num_stable_slots),
        ("GetNextStableSlotCost", get_next_stable_slot_cost),
        ("BuyStableSlot", buy_stable_slot),
        ("SetPetStablePaperdoll", set_pet_stable_paperdoll),
        // Mists calls it from the pet page (`Cata/PetPaperDollFrame.xml:185`).
        ("GetPetFoodTypes", get_pet_food_types),
    ];
    for (name, function) in globals {
        LuaApiMut::register_function(lua, name, function)?;
    }
    if ACTIVE.is_vanilla_client() {
        register_vanilla(lua)
    } else {
        register_mists(lua)
    }
}

/// The pet reader that only the Era and Anniversary window calls.
#[cfg(classic_client_api)]
fn register_vanilla(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let namespace = ensure_namespace(state, "C_StableInfo")?;
    table_set_rust_fn_static(state, namespace, "GetNumStablePets", get_num_stable_pets)
}

/// The drop target and pet model of the Mists window.
#[cfg(classic_client_api)]
fn register_mists(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetPetSlot", set_pet_slot)?;
    let state = lua.state_mut();
    let namespace = ensure_namespace(state, "C_PlayerInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPetStableCreatureDisplayInfoID",
        get_pet_stable_display_id,
    )
}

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

/// The numeric argument of the Mists, Era and Anniversary stable functions.
fn read_index(state: &mut LuaState, function: &str) -> LuaResult<i64> {
    let value = stack_val(state, 1);
    convert_number(state, value)?
        .map(|number| number as i64)
        .ok_or_else(|| runtime_error(format!("Usage: {function}(index)")))
}

/// The slot a reader uses. Outside Wrath, an index below 1 reads the current pet
/// (answer 197; `Classic/PetStable.lua:148` reads slot 0).
fn read_slot(state: &mut LuaState, function: &str) -> LuaResult<u32> {
    if cfg!(feature = "client-wrath") {
        return u32::from_stack(state, 1);
    }
    let index = read_index(state, function)?;
    Ok(index.clamp(i64::from(CURRENT_PET), i64::from(u32::MAX)) as u32)
}

pub(crate) fn pet_in(state: &LuaState, slot: u32) -> LuaResult<Option<PetInfo>> {
    Ok(borrow_state(state)?
        .stable_pet_slots
        .get(&slot)
        .and_then(Clone::clone))
}

fn push_number(state: &mut LuaState, number: f64) -> LuaResult<u32> {
    state.push(Val::Num(number));
    Ok(1)
}

pub(crate) fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

pub(crate) fn get_num_stable_slots(state: &mut LuaState) -> LuaResult<u32> {
    let slots = borrow_state(state)?.wrath_legacy.stable_slots;
    push_number(state, f64::from(slots))
}

/// Pets in the slots for sale.
pub(crate) fn get_num_stable_pets(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        (CURRENT_PET + 1..=CURRENT_PET + SLOTS_FOR_SALE)
            .filter(|slot| sim.stable_pet_slots.get(slot).is_some_and(Option::is_some))
            .count()
    };
    push_number(state, count as f64)
}

fn next_price(sim: &SimState) -> Option<i64> {
    let bought = sim.wrath_legacy.stable_slots;
    (bought < SLOTS_FOR_SALE).then(|| SLOT_PRICES[bought as usize])
}

pub(crate) fn get_next_stable_slot_cost(state: &mut LuaState) -> LuaResult<u32> {
    let price = next_price(&*borrow_state(state)?).unwrap_or(0);
    push_number(state, price as f64)
}

pub(crate) fn buy_stable_slot(state: &mut LuaState) -> LuaResult<u32> {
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

/// `icon, name, level, family` and a fifth value: the loyalty on Era and Anniversary
/// (`Classic/PetStable.lua:81`), else the talent tree.
pub(crate) fn get_stable_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state, "GetStablePetInfo")?;
    let Some(pet) = pet_in(state, slot)? else {
        return Ok(push_empty_slot_info(state));
    };
    let fifth = if crate::client_profile::ACTIVE.is_vanilla_client() {
        "loyaltyName"
    } else {
        "specialization"
    };
    state.push(Val::Num(pet.number_field("icon")));
    push_text(state, pet.text_field("name"));
    state.push(Val::Num(pet.number_field("level")));
    push_text(state, pet.text_field("familyName"));
    let fifth = pet.text_field(fifth);
    if fifth.is_empty() && !cfg!(feature = "client-wrath") {
        state.push(Val::Nil);
    } else {
        push_text(state, fifth);
    }
    Ok(5)
}

/// Wrath: nothing. Else `nil, nil, 0, nil, nil` (answer 197).
fn push_empty_slot_info(state: &mut LuaState) -> u32 {
    if cfg!(feature = "client-wrath") {
        return 0;
    }
    for value in [Val::Nil, Val::Nil, Val::Num(0.0), Val::Nil, Val::Nil] {
        state.push(value);
    }
    5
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

pub(crate) fn get_stable_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state, "GetStablePetFoodTypes")?;
    push_foods(state, slot)
}

pub(crate) fn get_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    push_foods(state, CURRENT_PET)
}

/// The selected slot, else one less than the current pet's: -1 on Wrath, 0 on Era.
pub(crate) fn get_selected_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let selected = {
        let mut sim = borrow_state_mut(state)?;
        if !cfg!(feature = "client-wrath") {
            drop_stale_selection(&mut sim);
        }
        sim.wrath_legacy.selected_stable_pet
    };
    let none = f64::from(CURRENT_PET) - 1.0;
    push_number(state, selected.map_or(none, f64::from))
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

/// An emptied slot resolves to no pet.
fn drop_stale_selection(sim: &mut SimState) {
    let selected = sim.wrath_legacy.selected_stable_pet;
    let holds_pet = |slot| sim.stable_pet_slots.get(&slot).is_some_and(Option::is_some);
    sim.wrath_legacy.selected_stable_pet = selected.filter(|slot| holds_pet(*slot));
}

/// Swaps two slots. The selection is a pet, so it moves with the pet.
#[cfg(classic_client_api)]
fn swap_pets_and_selection(sim: &mut SimState, origin: u32, destination: u32) {
    swap_pets(sim, origin, destination);
    let selected = &mut sim.wrath_legacy.selected_stable_pet;
    if *selected == Some(origin) {
        *selected = Some(destination);
    } else if *selected == Some(destination) {
        *selected = Some(origin);
    }
}

/// Ends a swap. One that leaves the current slot empty has stabled the summoned pet, so
/// the unit "pet" leaves (INFERRED). Mists has five active slots and no record of which
/// one is summoned, so its pet stays.
fn finish_swap(state: &mut LuaState, origin: u32, destination: u32) -> LuaResult<()> {
    let has_current_slot = !cfg!(feature = "client-mists");
    if has_current_slot
        && [origin, destination].contains(&CURRENT_PET)
        && pet_in(state, CURRENT_PET)?.is_none()
    {
        change::dismiss_pet(state)?;
    }
    dispatch_event_now(state, "PET_STABLE_UPDATE", &[])
}

/// Wrath: selects a slot, or drops the held pet there. 1 when the slot can be used
/// (`PetStable.xml:43` tests the value).
#[cfg(not(classic_client_api))]
pub(crate) fn click_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if slot > CURRENT_PET + borrow_state(state)?.wrath_legacy.stable_slots {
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
    if let Some(origin) = held {
        cursor_model::clear(state)?;
        cursor_model::legacy_changed(state);
        finish_swap(state, origin, slot)?;
    }
    push_number(state, 1.0)
}

/// Without a held pet, true: selects the pet in `slot`; 0 or an empty slot selects none.
#[cfg(classic_client_api)]
pub(crate) fn click_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_index(state, "ClickStablePet")?;
    let slot = index.clamp(0, i64::from(u32::MAX)) as u32;
    if let Some(origin) = held_pet(state)? {
        return drop_held_pet(state, origin, slot);
    }
    let selected = pet_in(state, slot)?.map(|_| slot);
    borrow_state_mut(state)?.wrath_legacy.selected_stable_pet = selected;
    state.push(Val::Bool(true));
    Ok(1)
}

/// On its own slot, one nil and the selection stays. Else true and the held pet is selected,
/// also when the move is refused. The server's answer is applied at once.
#[cfg(classic_client_api)]
fn drop_held_pet(state: &mut LuaState, origin: u32, destination: u32) -> LuaResult<u32> {
    cursor_model::clear(state)?;
    cursor_model::legacy_changed(state);
    if origin == destination {
        state.push(Val::Nil);
        return Ok(1);
    }
    let moved = {
        let mut sim = borrow_state_mut(state)?;
        sim.wrath_legacy.selected_stable_pet = Some(origin);
        let usable = (CURRENT_PET..=last_slot(&sim)).contains(&destination);
        if usable {
            swap_pets_and_selection(&mut sim, origin, destination);
        }
        usable
    };
    if moved {
        finish_swap(state, origin, destination)?;
    }
    state.push(Val::Bool(true));
    Ok(1)
}

/// The last slot that takes a pet: Mists, its last page; else the last bought slot.
#[cfg(classic_client_api)]
fn last_slot(sim: &SimState) -> u32 {
    if ACTIVE.is_vanilla_client() {
        CURRENT_PET + sim.wrath_legacy.stable_slots
    } else {
        MISTS_LAST_SLOT
    }
}

pub(crate) fn pickup_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state, "PickupStablePet")?;
    if borrow_state(state)?.pet_stables_open && pet_in(state, slot)?.is_some() {
        cursor_model::place(state, CursorInfo::StablePet { slot })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

/// `SetPetSlot(slot, destination)`: the drop of a held pet on a Mists slot
/// (`Cata/PetStable.lua` `PetStableSlot_OnReceiveDrag`).
#[cfg(classic_client_api)]
fn set_pet_slot(state: &mut LuaState) -> LuaResult<u32> {
    let origin = u32::from_stack(state, 1)?;
    let destination = u32::from_stack(state, 2)?;
    let usable = {
        let sim = borrow_state(state)?;
        sim.pet_stables_open
            && origin != destination
            && (1..=MISTS_LAST_SLOT).contains(&destination)
            && sim
                .stable_pet_slots
                .get(&origin)
                .is_some_and(Option::is_some)
    };
    if usable {
        swap_pets_and_selection(&mut *borrow_state_mut(state)?, origin, destination);
        dispatch_event_now(state, "PET_STABLE_UPDATE", &[])?;
    }
    Ok(0)
}

#[cfg(classic_client_api)]
fn get_pet_stable_display_id(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let Some(pet) = pet_in(state, slot)? else {
        return Ok(0);
    };
    push_number(state, pet.number_field("displayID"))
}

/// `SetPetStablePaperdoll(model)`: no values. Showing the 3D model is a permanent gap.
#[cfg(classic_client_api)]
fn set_pet_stable_paperdoll(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let id = extract_frame_id(state, value);
    let widget_type = match id {
        Some(id) => borrow_state(state)?
            .widgets
            .get(id)
            .map(|frame| frame.widget_type),
        None => None,
    };
    if !matches!(
        widget_type,
        Some(WidgetType::Model | WidgetType::PlayerModel)
    ) {
        return Err(runtime_error(
            "Usage: SetPetStablePaperdoll(characterModel)",
        ));
    }
    Ok(0)
}
