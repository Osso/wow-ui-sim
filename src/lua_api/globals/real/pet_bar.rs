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

use sim_combat::lua_api::globals::real::pet_bar::cancel_pet_possess;
use sim_combat::lua_api::globals::real::pet_bar::cast_pet_action;
use sim_combat::lua_api::globals::real::pet_bar::get_pet_action_cooldown;
use sim_combat::lua_api::globals::real::pet_bar::get_pet_action_info;
use sim_combat::lua_api::globals::real::pet_bar::get_pet_action_slot_usable;
use sim_combat::lua_api::globals::real::pet_bar::get_pet_icon;
use sim_combat::lua_api::globals::real::pet_bar::has_pet_ui;
use sim_combat::lua_api::globals::real::pet_bar::is_pet_attack_action;
use sim_combat::lua_api::globals::real::pet_bar::pet_has_action_bar;
use sim_combat::lua_api::globals::real::pet_bar::register_move_to;
use sim_combat::lua_api::globals::real::pet_bar::toggle_pet_autocast;
pub(crate) mod change;
mod commands;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

fn camera_or_select_or_move_start(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::pet_orders::begin_screen_click(state)?;
    Ok(0)
}

fn camera_or_select_or_move_stop(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::pet_orders::confirm_screen_click(state)?;
    super::super::combat_verbs::targeting_cursor::click_world(state)?;
    Ok(0)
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
