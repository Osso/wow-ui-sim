//! Mists corpse coordinates from explicit observations and existing death state;
//! self-resurrect options from host inputs. Wrath reads them through `HasSoulstone`.
//!
//! `C_DeathInfo.GetSelfResurrectOptions` (DeathInfoDocumentation.lua:55 on
//! Retail and Forever, `MayReturnNothing`) returns the `SelfResurrectOption`
//! records supplied by `A_Admin.AddSelfResurrectOption(name, optionType, id,
//! canUse, isLimited, priority)` in supply order; `A_Admin.ClearSelfResurrectOptions()`
//! removes them. INFERRED R88g9 (native evidence pending): without a supplied
//! option the call returns nothing, which the DEATH dialog treats as no option.
//!
//! `C_DeathInfo.GetCorpseMapPosition(uiMapID)` (DeathInfoDocumentation.lua:10-22,
//! byte-identical on Retail and Forever) reads the corpse observations supplied by
//! `A_Admin.SetCorpseMapPosition(uiMapID, x, y)`; `A_Admin.ClearCorpse()` removes
//! the corpse. INFERRED R88g9 (native evidence pending): a supplied position also
//! marks the corpse as available, the same flag `RetrieveCorpse` clears.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod graveyards;

use crate::c_api::helpers::set_table_array;
use crate::c_api::{ensure_namespace, global_val};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};

/// One supplied `SelfResurrectOption` record.
#[derive(Clone, Debug, PartialEq)]
pub struct SelfResurrectOption {
    pub name: String,
    pub option_type: i32,
    pub id: i32,
    pub can_use: bool,
    pub is_limited: bool,
    pub priority: i32,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_self_resurrection(state)?;
    register_corpse_query(state)
}

fn register_corpse_query(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
    ) {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_DeathInfo")?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    graveyards::register(state, namespace)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetDeathReleasePosition",
        query_death_release_position,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCorpseMapPosition",
        query_corpse_position,
    )
}

/// DeathInfoDocumentation.lua:53,63 on Mists, Era and Anniversary. No documentation
/// declares `CannotBeResurrected`, but the death dialogs of all clients call it.
fn register_self_resurrection(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "CannotBeResurrected", cannot_resurrect)?;
    if ACTIVE == ClientProfile::Wrath {
        table_set_rust_fn_static(state, state.global, "HasSoulstone", has_soulstone)?;
        return table_set_rust_fn_static(state, state.global, "UseSoulstone", use_soulstone);
    }
    let namespace = ensure_namespace(state, "C_DeathInfo")?;
    table_set_rust_fn_static(state, namespace, "GetSelfResurrectOptions", query_options)?;
    table_set_rust_fn_static(state, namespace, "UseSelfResurrectOption", use_option)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = graveyards::register_admin(builder)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder.set_function("SetDeathReleasePosition", set_death_release_position)?;
    builder
        .set_function("AddSelfResurrectOption", add_option)?
        .set_function("ClearSelfResurrectOptions", |state| {
            borrow_state_mut(state)?.self_resurrect_options.clear();
            Ok(0)
        })?
        .set_function("SetResurrectionBlocked", set_resurrection_blocked)?
        .set_function("SetCorpseMapPosition", set_corpse_map_position)?
        .set_function("ClearCorpse", clear_corpse)
}

/// `A_Admin.SetCorpseMapPosition(uiMapID, x, y)`: a positive map ID and
/// normalized map coordinates in `[0, 1]`.
fn set_corpse_map_position(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    if map_id <= 0 || ![x, y].iter().all(|value| (0.0..=1.0).contains(value)) {
        return Err(rilua::runtime_error(
            "SetCorpseMapPosition: uiMapID must be positive and x, y within [0, 1]",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.corpse_map_positions.insert(map_id, (x, y));
    sim.corpse_available = true;
    Ok(0)
}

fn clear_corpse(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.corpse_map_positions.clear();
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    sim.death_release_positions.clear();
    sim.corpse_available = false;
    Ok(0)
}

fn add_option(state: &mut LuaState) -> LuaResult<u32> {
    let option = SelfResurrectOption {
        name: String::from_stack(state, 1)?,
        option_type: i32::from_stack(state, 2)?,
        id: i32::from_stack(state, 3)?,
        can_use: bool::from_stack(state, 4)?,
        is_limited: bool::from_stack(state, 5)?,
        priority: i32::from_stack(state, 6)?,
    };
    borrow_state_mut(state)?.self_resurrect_options.push(option);
    Ok(0)
}

fn set_resurrection_blocked(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.resurrection_blocked = bool::from_stack(state, 1)?;
    Ok(0)
}

fn cannot_resurrect(state: &mut LuaState) -> LuaResult<u32> {
    let blocked = borrow_state(state)?.resurrection_blocked;
    state.push(Val::Bool(blocked));
    Ok(1)
}

fn use_option(state: &mut LuaState) -> LuaResult<u32> {
    let kind = i32::from_stack(state, 1)?;
    let id = i32::from_stack(state, 2)?;
    apply_option(state, kind, id)
}

fn apply_option(state: &mut LuaState, kind: i32, id: i32) -> LuaResult<u32> {
    let revived = revive_with_option(&mut *borrow_state_mut(state)?, kind, id);
    if revived {
        crate::lua_api::frame::methods::widgets::update_health_bars(state, "player")?;
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "PLAYER_ALIVE",
            &[],
        )?;
    }
    Ok(0)
}

/// Wrath `HasSoulstone()`. INFERRED (`StaticPopup.lua:1131,1160,1174,1183`): the button
/// text of the first usable option, else nil.
fn has_soulstone(state: &mut LuaState) -> LuaResult<u32> {
    let name = first_usable_option(&*borrow_state(state)?).map(|option| option.name.clone());
    let text = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(text);
    Ok(1)
}

/// Wrath `UseSoulstone()`. INFERRED (`StaticPopup.lua:1161`): uses the option that
/// `HasSoulstone` names.
fn use_soulstone(state: &mut LuaState) -> LuaResult<u32> {
    let option = first_usable_option(&*borrow_state(state)?).map(|row| (row.option_type, row.id));
    match option {
        Some((kind, id)) => apply_option(state, kind, id),
        None => Ok(0),
    }
}

fn first_usable_option(sim: &crate::lua_api::SimState) -> Option<&SelfResurrectOption> {
    sim.self_resurrect_options
        .iter()
        .find(|option| option.can_use)
}

fn revive_with_option(sim: &mut crate::lua_api::SimState, kind: i32, id: i32) -> bool {
    if sim.player.health > 0 || sim.resurrection_blocked {
        return false;
    }
    let option = sim
        .self_resurrect_options
        .iter_mut()
        .find(|option| option.option_type == kind && option.id == id && option.can_use);
    let Some(option) = option else { return false };
    if option.is_limited {
        option.can_use = false;
    }
    sim.player.health = sim.player.health_max;
    sim.release_timer = None;
    true
}

fn query_options(state: &mut LuaState) -> LuaResult<u32> {
    let options = borrow_state(state)?.self_resurrect_options.clone();
    if options.is_empty() {
        return Ok(0);
    }
    let list = create_table(state);
    for (index, option) in options.iter().enumerate() {
        let row = push_option(state, option);
        set_table_array(state, list, index as i64 + 1, row);
    }
    state.push(list);
    Ok(1)
}

fn push_option(state: &mut LuaState, option: &SelfResurrectOption) -> Val {
    let row = create_table(state);
    let name = create_string(state, &option.name);
    table_set(state, row, "name", name);
    for (key, value) in [
        ("optionType", option.option_type),
        ("id", option.id),
        ("priority", option.priority),
    ] {
        table_set(state, row, key, Val::Num(f64::from(value)));
    }
    table_set(state, row, "canUse", Val::Bool(option.can_use));
    table_set(state, row, "isLimited", Val::Bool(option.is_limited));
    row
}

fn query_corpse_position(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let position = {
        let sim = borrow_state(state)?;
        let has_corpse = sim.player.health <= 0 && sim.corpse_available;
        has_corpse
            .then(|| sim.corpse_map_positions.get(&map_id).copied())
            .flatten()
    };
    let Some((x, y)) = position else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let factory = global_val(state, "CreateVector2D");
    let vector = call_function_state(state, factory, &[Val::Num(x), Val::Num(y)])?;
    state.push(vector);
    Ok(1)
}

// DeathInfoDocumentation.lua:26. The original provider's release-pin branch is disabled.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_death_release_position(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let position = {
        let sim = borrow_state(state)?;
        (sim.player.health <= 0 && sim.corpse_available)
            .then(|| sim.death_release_positions.get(&map).copied())
            .flatten()
    };
    let Some((x, y)) = position else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let factory = global_val(state, "CreateVector2D");
    let vector = call_function_state(state, factory, &[Val::Num(x), Val::Num(y)])?;
    state.push(vector);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_death_release_position(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    if map <= 0 || ![x, y].iter().all(|value| (0.0..=1.0).contains(value)) {
        return Err(rilua::runtime_error(
            "SetDeathReleasePosition: invalid map or coordinates",
        ));
    }
    borrow_state_mut(state)?
        .death_release_positions
        .insert(map, (x, y));
    Ok(0)
}
