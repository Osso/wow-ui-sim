//! Player movement/stance actions and the DEATH dialog's control predicates.
//! Retail/Forever PlayerScriptDocumentation and UnitDocumentation blocks are
//! byte-identical. Original consumers: Bindings_Standard.xml (TOGGLESHEATH,
//! FOLLOWTARGET, DISMOUNT), SlashCommands.lua (/follow, /dismount), ZoneText.lua
//! AutoFollowStatus, ModelSceneUtil.lua (GetSheathState) and GameDialogDefs.lua
//! (DEATH OnUpdate `IsOutOfBounds`, RESURRECT OnCancel `UnitIsControlling`).
//! Native follow matching, sheath events and controlled units are INFERRED (R9-7).

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::group_queries::{unit_exists_in_state, unit_name_for};
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

/// `GetSheathState` values: 1 = weapons sheathed, 2 = melee weapons drawn.
const SHEATHED: u8 = 1;
const MELEE_DRAWN: u8 = 2;

#[derive(Debug)]
pub struct PlayerActionState {
    pub sheath_state: u8,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub self_highlight: bool,
    pub allow_low_level_raid: bool,
    pub out_of_bounds: bool,
    pub controlling_unit: bool,
    pub following: Option<String>,
}

impl Default for PlayerActionState {
    fn default() -> Self {
        Self {
            sheath_state: SHEATHED,
            #[cfg(feature = "client-retail")]
            self_highlight: false,
            // R88h228: the 70707 image byte is 1; the in-game startup value is INFERRED.
            #[cfg(feature = "client-wowforever")]
            self_highlight: true,
            allow_low_level_raid: false,
            out_of_bounds: false,
            controlling_unit: false,
            following: None,
        }
    }
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_shared(lua)?;
    // Wrath FrameXML reads none of these.
    if ACTIVE != ClientProfile::Wrath {
        register_later_actions(lua)?;
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "ToggleSelfHighlight", toggle_self_highlight)?;
    Ok(())
}

fn register_shared(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "Dismount", dismount)?;
    LuaApiMut::register_function(lua, "ToggleSheath", toggle_sheath)?;
    LuaApiMut::register_function(lua, "FollowUnit", follow_unit)?;
    LuaApiMut::register_function(lua, "IsOutOfBounds", is_out_of_bounds)?;
    LuaApiMut::register_function(lua, "UnitIsControlling", unit_is_controlling)
}

fn register_later_actions(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetSheathState", get_sheath_state)?;
    LuaApiMut::register_function(lua, "GetAllowLowLevelRaid", get_allow_low_level_raid)?;
    LuaApiMut::register_function(lua, "SetAllowLowLevelRaid", set_allow_low_level_raid)
}

// Retail PlayerScriptDocumentation.lua:1606; Forever :1840.
// R88h232 VERIFIED (70688): flips a stored byte. INFERRED: return its new state.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn toggle_self_highlight(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = {
        let mut sim = borrow_state_mut(state)?;
        sim.player_actions.self_highlight = !sim.player_actions.self_highlight;
        sim.player_actions.self_highlight
    };
    state.push(Val::Bool(enabled));
    Ok(1)
}

/// `A_Admin.SetOutOfBounds(bool)`, `A_Admin.SetControllingUnit(bool)` and
/// `A_Admin.EndAutoFollow()` (movement breaks the follow; raises AUTOFOLLOW_END).
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetOutOfBounds", |state| {
            let value = fields::boolean_arg(state, 1, "A_Admin.SetOutOfBounds")?;
            borrow_state_mut(state)?.player_actions.out_of_bounds = value;
            Ok(0)
        })?
        .set_function("SetControllingUnit", |state| {
            let value = fields::boolean_arg(state, 1, "A_Admin.SetControllingUnit")?;
            borrow_state_mut(state)?.player_actions.controlling_unit = value;
            Ok(0)
        })?
        .set_function("EndAutoFollow", end_auto_follow)
}

fn push_bool(state: &mut LuaState, read: fn(&SimState) -> bool) -> LuaResult<u32> {
    let value = read(&*borrow_state(state)?);
    state.push(Val::Bool(value));
    Ok(1)
}

fn dismount(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::globals::font_strings_collection::mount_journal::mount_dismiss(state)
}

fn get_sheath_state(state: &mut LuaState) -> LuaResult<u32> {
    let sheath = borrow_state(state)?.player_actions.sheath_state;
    state.push(Val::Num(f64::from(sheath)));
    Ok(1)
}

fn toggle_sheath(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let actions = &mut sim.player_actions;
    actions.sheath_state = if actions.sheath_state == SHEATHED {
        MELEE_DRAWN
    } else {
        SHEATHED
    };
    Ok(0)
}

/// `FollowUnit(name, exactMatch)`: `name` is a unit token or a visible unit's name.
fn follow_unit(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let token = if name.is_empty() { "target" } else { &name };
    let exact = matches!(stack_val(state, 2), Val::Bool(true));
    let Some(leader) = resolve_follow_name(state, token, exact)? else {
        return Ok(0);
    };
    borrow_state_mut(state)?.player_actions.following = Some(leader.clone());
    let payload = create_string(state, &leader);
    dispatch_event_now(state, "AUTOFOLLOW_BEGIN", &[payload])?;
    Ok(0)
}

const FOLLOW_CANDIDATES: [&str; 6] = ["target", "focus", "party1", "party2", "party3", "party4"];

/// The player cannot follow themselves; unknown names follow nobody.
fn resolve_follow_name(state: &mut LuaState, name: &str, exact: bool) -> LuaResult<Option<String>> {
    let token = name.to_ascii_lowercase();
    let player = unit_name_for(state, "player")?;
    if token != "player" && unit_exists_in_state(&*borrow_state(state)?, &token) {
        let leader = unit_name_for(state, &token)?;
        return Ok((leader != player).then_some(leader));
    }
    for unit in FOLLOW_CANDIDATES {
        if !unit_exists_in_state(&*borrow_state(state)?, unit) {
            continue;
        }
        let candidate = unit_name_for(state, unit)?;
        let matched = if exact {
            candidate == name
        } else {
            candidate.eq_ignore_ascii_case(name)
        };
        if matched {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

fn end_auto_follow(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state_mut(state)?
        .player_actions
        .following
        .take()
        .is_some()
    {
        dispatch_event_now(state, "AUTOFOLLOW_END", &[])?;
    }
    Ok(0)
}

fn get_allow_low_level_raid(state: &mut LuaState) -> LuaResult<u32> {
    push_bool(state, |sim| sim.player_actions.allow_low_level_raid)
}

fn set_allow_low_level_raid(state: &mut LuaState) -> LuaResult<u32> {
    let allow = match stack_val(state, 1) {
        Val::Nil => false,
        Val::Bool(allow) => allow,
        _ => return Err(runtime_error("SetAllowLowLevelRaid requires a boolean")),
    };
    borrow_state_mut(state)?.player_actions.allow_low_level_raid = allow;
    Ok(0)
}

fn is_out_of_bounds(state: &mut LuaState) -> LuaResult<u32> {
    push_bool(state, |sim| sim.player_actions.out_of_bounds)
}

/// Only the player's control of another unit is modeled; other units report false.
fn unit_is_controlling(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?.to_ascii_lowercase();
    let controlling = unit == "player" && borrow_state(state)?.player_actions.controlling_unit;
    state.push(Val::Bool(controlling));
    Ok(1)
}
