//! State-backed pet action-bar globals consumed by `Blizzard_ActionBar/Shared/PetActionBar.lua`.
//!
//! Modern profiles keep the live API shape below. Wrath projects the same
//! supplied records to its native seven-value name/subtext/texture tuple;
//! see `docs/specs/wrath-action-callback-queries.md`.
//!
//! Modern API shape:
//!
//! - `GetPetActionInfo(index)` → 9-tuple
//!   `(name, texture, isToken, isActive, autoCastAllowed, autoCastEnabled,
//!   spellID, _unused, passive)`. Empty slots return
//!   `(nil, nil, false, false, false, false, nil, false, false)` to match
//!   the bootstrap stub's previous shape. PTR and Forever return no values.
//! - `GetPetActionCooldown(index)` → `(start, duration, enable)` from
//!   `slot.cooldown`. Missing entries report `(0, 0, 1)`.
//! - `GetPetActionSlotUsable(index)` → true for bound pet action slots.
//! - `CastPetAction(index, target?)` → gives the command of an order or stance
//!   slot; toggles `is_active` on another slot. Both fire `PET_BAR_UPDATE`.
//!   Out-of-range / passive slots no-op.
//! - `TogglePetAutocast(index)` → flips `auto_cast_enabled` on the indexed
//!   slot if `auto_cast_allowed`; fires `PET_BAR_UPDATE`.
//! - `CancelPetPossess()` → clears the active flag on every slot, fires
//!   `PET_BAR_UPDATE`. Possession state itself is not modeled.
//! - `PetHasActionBar()` → true when any slot has `has_action = true`.
//! - `GetPetIcon()` → the current summoned pet portrait texture, or nil.
//! - `HasPetUI()` → `(hasPetUI, isHunterPet)` from the pet and its action slots.
//!
//! The `runtime_surface_bootstrap.lua` `if ... == nil` guards on
//! `GetPetActionInfo`, `GetPetActionCooldown` and `PetHasActionBar` are
//! now no-ops — registration here runs before the bootstrap script.

pub(crate) mod change;
mod commands;

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::PetActionSlot;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Stable slot of the current pet: 1 on Mists, Era and Anniversary (`Classic/PetStable.xml:42`),
/// 0 on the other clients.
pub(crate) const CURRENT_PET_SLOT: u32 = if cfg!(classic_client_api) { 1 } else { 0 };

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn slot_index_to_zero_based(index: i32) -> Option<usize> {
    usize::try_from(index.checked_sub(crate::lua_api::state::FIRST_PET_ACTION_SLOT)?).ok()
}

fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
    match value {
        Some(s) => {
            let v = create_string(state, s);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
}

const WRATH_INFO: bool = cfg!(feature = "client-wrath");

fn push_wrath_flag(state: &mut LuaState, value: bool) {
    state.push(if value { Val::Num(1.0) } else { Val::Nil });
}

fn push_wrath_pet_action_info(state: &mut LuaState, slot: &PetActionSlot) -> u32 {
    push_optional_string(state, slot.name.as_deref());
    push_optional_string(state, if slot.is_token { None } else { Some("") });
    push_optional_string(state, slot.texture.as_deref());
    push_wrath_flag(state, slot.is_token);
    push_wrath_flag(state, slot.is_token && slot.is_active);
    push_wrath_flag(state, !slot.is_token && slot.auto_cast_allowed);
    push_wrath_flag(state, !slot.is_token && slot.auto_cast_enabled);
    7
}

fn push_pet_action_info(state: &mut LuaState, slot: &PetActionSlot) -> u32 {
    if WRATH_INFO {
        return push_wrath_pet_action_info(state, slot);
    }
    if slot.forever_command_strings().is_some() {
        return push_forever_pet_command_info(state, slot);
    }
    push_optional_string(state, slot.name.as_deref());
    push_optional_string(state, slot.texture.as_deref());
    state.push(Val::Bool(slot.is_token));
    state.push(Val::Bool(slot.is_active));
    state.push(Val::Bool(slot.auto_cast_allowed));
    state.push(Val::Bool(slot.auto_cast_enabled));
    match slot.spell_id {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Nil),
    }
    state.push(Val::Bool(false));
    state.push(Val::Bool(slot.passive));
    9
}

fn push_forever_pet_command_info(state: &mut LuaState, slot: &PetActionSlot) -> u32 {
    push_optional_string(state, slot.name.as_deref());
    push_optional_string(state, slot.texture.as_deref());
    state.push(Val::Num(1.0)); // The documented token is truthy, but is not a boolean.
    state.push(Val::Bool(slot.is_active));
    state.push(Val::Bool(false)); // autocast allowed
    state.push(Val::Bool(false)); // autocast enabled
    state.push(Val::Nil); // no spell ID
    state.push(Val::Bool(false)); // checks range
    state.push(Val::Bool(false)); // in range
    9
}

/// VERIFIED (clean room answer 236): an empty entry gives no values on PTR and Forever.
fn push_empty_pet_action_info(state: &mut LuaState) -> u32 {
    if cfg!(ptr_forever_api) {
        return 0;
    }
    if WRATH_INFO {
        for _ in 0..7 {
            state.push(Val::Nil);
        }
        return 7;
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    9
}

fn pet_action_info_index(state: &LuaState) -> LuaResult<Option<i32>> {
    if !WRATH_INFO {
        return Ok(stack_i32(state, 1));
    }
    let value = stack_val(state, 1);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error("Usage: GetPetActionInfo(index)"))?;
    Ok(Some(number as i32))
}

/// Modern nine-value or native Wrath seven-value projection of supplied slots.
fn get_pet_action_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = pet_action_info_index(state)? else {
        return Ok(push_empty_pet_action_info(state));
    };
    let Some(zero_based) = slot_index_to_zero_based(index) else {
        return Ok(push_empty_pet_action_info(state));
    };
    let slot = read_pet_slot(state, zero_based)?;
    let Some(slot) = slot else {
        return Ok(push_empty_pet_action_info(state));
    };
    if !slot.has_action {
        return Ok(push_empty_pet_action_info(state));
    }
    Ok(push_pet_action_info(state, &slot))
}

fn read_pet_slot(state: &LuaState, index: usize) -> LuaResult<Option<PetActionSlot>> {
    let sim = borrow_state(state)?;
    let Some(mut slot) = sim.pet_actions.get(index).cloned() else {
        return Ok(None);
    };
    if crate::client_profile::ACTIVE.uses_retail_model() || sim.pet.is_present() {
        commands::project_command_slot(&sim.pet, &mut slot);
    }
    Ok(Some(slot))
}

/// `GetPetActionCooldown(index)` — `(start, duration, enable)`. Missing or
/// expired entries report `(0, 0, 1)`.
fn get_pet_action_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let cooldown = slot_index_to_zero_based(index)
        .and_then(|zero_based| {
            borrow_state(state)
                .ok()?
                .pet_actions
                .get(zero_based)
                .cloned()
        })
        .and_then(|slot| slot.cooldown);
    let (start, duration) = cooldown
        .map(|cd| (cd.start, cd.duration))
        .unwrap_or((0.0, 0.0));
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

/// `GetPetActionSlotUsable(index)` — true when the indexed slot has a
/// renderable/bound action. Classic pet bars use this only to dim icons.
fn get_pet_action_slot_usable(state: &mut LuaState) -> LuaResult<u32> {
    let usable = stack_i32(state, 1)
        .and_then(slot_index_to_zero_based)
        .and_then(|index| {
            borrow_state(state)
                .ok()
                .and_then(|sim| sim.pet_actions.get(index).map(|slot| slot.has_action))
        })
        .unwrap_or(false);
    state.push(Val::Bool(usable));
    Ok(1)
}

/// Apply `mutate` to the pet slot at the 1-based Lua `index` argument and
/// fire `PET_BAR_UPDATE` on success. `mutate` returns `true` to publish the
/// event, `false` to no-op (slot empty / unsupported / passive).
fn mutate_slot_and_fire<F>(state: &mut LuaState, mutate: F) -> LuaResult<u32>
where
    F: FnOnce(&mut PetActionSlot) -> bool,
{
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    match slot_index_to_zero_based(index) {
        Some(zero_based) => mutate_action_and_fire(state, zero_based, mutate),
        None => Ok(0),
    }
}

fn mutate_action_and_fire<F>(state: &mut LuaState, zero_based: usize, mutate: F) -> LuaResult<u32>
where
    F: FnOnce(&mut PetActionSlot) -> bool,
{
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(slot) = sim.pet_actions.get_mut(zero_based) else {
            return Ok(0);
        };
        mutate(slot)
    };
    if changed {
        fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    }
    Ok(0)
}

/// `CastPetAction(index, target?)` — an order or stance slot gives its command; another slot
/// toggles `is_active` and fires `PET_BAR_UPDATE`. Out-of-range / empty / passive slots are
/// silent no-ops.
fn cast_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 1).and_then(slot_index_to_zero_based);
    let command = {
        let sim = borrow_state(state)?;
        slot.and_then(|index| sim.pet_actions.get(index))
            .filter(|action| action.has_action && action.is_token && !action.passive)
            .and_then(|action| action.name.clone())
    };
    let Some(token) = command else {
        return mutate_slot_and_fire(state, activate_action);
    };
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    commands::run_bar_command(state, &token, &unit)
}

/// `CastPetAction` for a zero-based slot.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn use_pet_action(state: &mut LuaState, zero_based: usize) -> LuaResult<u32> {
    mutate_action_and_fire(state, zero_based, activate_action)
}

fn activate_action(slot: &mut PetActionSlot) -> bool {
    if !slot.has_action || slot.passive {
        return false;
    }
    slot.is_active = !slot.is_active;
    true
}

/// `TogglePetAutocast(index)` — flips `auto_cast_enabled` if the slot
/// supports auto-cast. Fires `PET_BAR_UPDATE` on change.
fn toggle_pet_autocast(state: &mut LuaState) -> LuaResult<u32> {
    mutate_slot_and_fire(state, |slot| {
        if !slot.has_action || !slot.auto_cast_allowed {
            return false;
        }
        slot.auto_cast_enabled = !slot.auto_cast_enabled;
        true
    })
}

/// `CancelPetPossess()` — clears the active flag on every slot. The
/// possession-state model is not part of the simulator (no vehicle/charm
/// driver), so this only resets the visual checked state on the bar.
fn cancel_pet_possess(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        for slot in sim.pet_actions.iter_mut() {
            slot.is_active = false;
        }
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    Ok(0)
}

/// `PetHasActionBar()` — true when any slot has a bound action.
fn pet_has_action_bar(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    // VERIFIED R88h191 (Retail 70688): without a first pet identity,
    // both action-bar and spellbook queries return false even with cached slots.
    let has_pet = !crate::client_profile::ACTIVE.uses_retail_model() || sim.pet.icon.is_some();
    let any = has_pet && sim.pet_actions.iter().any(|slot| slot.has_action);
    drop(sim);
    state.push(Val::Bool(any));
    Ok(1)
}

/// `GetPetIcon()` — current summoned pet portrait texture, or nil when no pet
/// is summoned.
fn get_pet_icon(state: &mut LuaState) -> LuaResult<u32> {
    let icon = borrow_state(state)?.pet.icon.clone();
    push_optional_string(state, icon.as_deref());
    Ok(1)
}

/// `HasPetUI()` — `(hasPetUI, isHunterPet)`. The first return controls
/// CharacterFrame's pet tab visibility; the second controls the experience of the
/// pet window and the happiness of `PetFrame`. VERIFIED on Mists and Retail (clean-room answer 161):
/// two booleans, and the second one tests the class of the owner. INFERRED: true for a pet without
/// actions.
fn has_pet_ui(state: &mut LuaState) -> LuaResult<u32> {
    let (has_pet_ui, can_gain_xp) = {
        let sim = borrow_state(state)?;
        let has_pet_ui = sim.pet.is_present() || sim.pet_actions.iter().any(|slot| slot.has_action);
        (has_pet_ui, has_pet_ui && sim.player_is_hunter())
    };
    state.push(Val::Bool(has_pet_ui));
    state.push(Val::Bool(can_gain_xp));
    Ok(2)
}

fn pet_move_to(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        crate::c_api::pet_orders::begin_move_to(state)?;
        return Ok(0);
    }
    commands::move_to(state)
}

fn camera_or_select_or_move_start(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::pet_orders::begin_screen_click(state)?;
    Ok(0)
}

fn camera_or_select_or_move_stop(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::pet_orders::confirm_screen_click(state)?;
    super::super::combat_verbs::targeting_cursor::click_world(state)?;
    Ok(0)
}

/// Whether the slot holds the attack order, not whether the pet attacks. It needs a pet.
fn is_pet_attack_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 1).and_then(slot_index_to_zero_based);
    let attack = {
        let sim = borrow_state(state)?;
        slot.and_then(|i| sim.pet_actions.get(i))
            .is_some_and(|a| sim.pet.is_present() && a.has_action && a.is_attack)
    };
    state.push(Val::Bool(attack));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetPetActionInfo", get_pet_action_info)?;
    LuaApiMut::register_function(lua, "GetPetActionCooldown", get_pet_action_cooldown)?;
    LuaApiMut::register_function(lua, "GetPetActionSlotUsable", get_pet_action_slot_usable)?;
    LuaApiMut::register_function(lua, "CastPetAction", cast_pet_action)?;
    LuaApiMut::register_function(lua, "TogglePetAutocast", toggle_pet_autocast)?;
    LuaApiMut::register_function(lua, "CancelPetPossess", cancel_pet_possess)?;
    LuaApiMut::register_function(lua, "PetHasActionBar", pet_has_action_bar)?;
    LuaApiMut::register_function(lua, "GetPetIcon", get_pet_icon)?;
    LuaApiMut::register_function(lua, "HasPetUI", has_pet_ui)?;
    LuaApiMut::register_function(lua, "IsPetAttackAction", is_pet_attack_action)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        commands::register(lua)?;
    }
    if crate::client_profile::ACTIVE.is_classic() {
        commands::register_classic(lua)?;
    }
    register_move_to(lua)?;
    register_world_click(lua)
}

fn register_move_to(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // The vendor files of Wrath do not call it.
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "PetMoveTo", pet_move_to)?;
    }
    Ok(())
}

/// The stock binding `CAMERAORSELECTORMOVE` of every client calls them.
fn register_world_click(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "CameraOrSelectOrMoveStart",
        camera_or_select_or_move_start,
    )?;
    LuaApiMut::register_function(
        lua,
        "CameraOrSelectOrMoveStop",
        camera_or_select_or_move_stop,
    )?;
    Ok(())
}
