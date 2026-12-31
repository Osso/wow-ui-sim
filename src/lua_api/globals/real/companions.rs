//! The functions of the companion lists. The first five are VERIFIED on Retail and Mists (clean room answer 315,
//! D and E), INFERRED on the other clients. See `docs/specs/companion-functions.md`.
use crate::c_api::action_macros::{collected_mounts, is_mount_spell};
use crate::c_api::aura_cancellation::cancel_matching;
#[cfg(classic_client_api)]
use crate::lua_api::globals::action_bar_api::spell_cooldown_times;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::inventory_verbs::cancel_cursor_payload;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
#[cfg(feature = "client-wrath")]
use crate::lua_api::globals::real::wrath_legacy::companions as wrath;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CompanionKind {
    Critter,
    Mount,
}

/// The first argument, in upper or lower case. Another value is the usage error.
pub(super) fn read_kind(state: &LuaState, usage: &'static str) -> LuaResult<CompanionKind> {
    let text = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    match text.to_ascii_uppercase().as_str() {
        "MOUNT" => Ok(CompanionKind::Mount),
        "CRITTER" => Ok(CompanionKind::Critter),
        _ => Err(runtime_error(usage)),
    }
}

/// The place in the list of the second argument, without its fraction. A negative index has none;
/// 0 and a value that is not a number are the usage error.
pub(super) fn read_position(state: &LuaState, usage: &'static str) -> LuaResult<Option<usize>> {
    let value = stack_val(state, 2);
    let index = match value {
        Val::Num(index) => Some(index),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse().ok()),
        _ => None,
    };
    match index {
        Some(index) if index != 0.0 => Ok((index as usize).checked_sub(1)),
        _ => Err(runtime_error(usage)),
    }
}

/// The second argument of `CallCompanion` and `PickupCompanion`. UNKNOWN on Wrath: there 0 does
/// nothing, and only a number is an index.
fn read_action_position(state: &LuaState, usage: &'static str) -> LuaResult<Option<usize>> {
    if cfg!(feature = "client-wrath") {
        return Ok((f64::from_stack(state, 2)? as usize).checked_sub(1));
    }
    read_position(state, usage)
}

/// The spells of a list. `None` is a critter of the Wrath host input without a spell.
fn companion_spells(sim: &SimState, kind: CompanionKind) -> Vec<Option<u32>> {
    match kind {
        CompanionKind::Mount => mount_spells(sim).into_iter().map(Some).collect(),
        #[cfg(feature = "client-wrath")]
        CompanionKind::Critter => wrath::critter_spells(sim),
        // A pet of the journal is not in this list. Known gap: the simulator has no data of the
        // spells that summon a critter.
        #[cfg(not(feature = "client-wrath"))]
        CompanionKind::Critter => Vec::new(),
    }
}

/// The known mount spells, each one time, by name. VERIFIED (315, D): the client sorts by the name
/// of the creature. INFERRED: that name is the name of the mount, and its case does not count.
pub(crate) fn mount_spells(sim: &SimState) -> Vec<u32> {
    let mut mounts: Vec<_> = collected_mounts(sim).collect();
    mounts.sort_by_cached_key(|mount| mount.name.to_lowercase());
    let mut spells = Vec::with_capacity(mounts.len());
    for mount in mounts {
        if !spells.contains(&mount.spell_id) {
            spells.push(mount.spell_id);
        }
    }
    spells
}

/// The spell at a place in the list.
pub(super) fn read_companion(
    state: &LuaState,
    kind: CompanionKind,
    position: Option<usize>,
) -> LuaResult<Option<u32>> {
    let spells = companion_spells(&*borrow_state(state)?, kind);
    Ok(position.and_then(|position| spells.get(position).copied().flatten()))
}

/// What the cursor and an action tell about the spell of a companion: the type, and the index in
/// its list or 0. On Wrath they tell the spell (UNKNOWN).
pub(crate) fn companion_of_spell(sim: &SimState, spell_id: u32) -> Option<(&'static str, usize)> {
    if cfg!(feature = "client-wrath") || !is_mount_spell(sim, spell_id) {
        return None;
    }
    let position = mount_spells(sim)
        .iter()
        .position(|&spell| spell == spell_id);
    Some(("MOUNT", position.map_or(0, |index| index + 1)))
}

/// VERIFIED (315, D): the three events. `COMPANION_UPDATE` without a type is a changed list, with a
/// type a changed companion (notes of patch 3.0.2). INFERRED: the order.
pub(crate) fn publish_list_change(state: &mut LuaState, learned: bool) -> LuaResult<()> {
    let event = if learned {
        "COMPANION_LEARNED"
    } else {
        "COMPANION_UNLEARNED"
    };
    dispatch_event_now(state, event, &[])?;
    dispatch_event_now(state, "COMPANION_UPDATE", &[])
}

fn get_num_companions(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_kind(state, "Usage: GetNumCompanions(type)")?;
    let count = companion_spells(&*borrow_state(state)?, kind).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// VERIFIED (315, D): a spell of the mount journal has no values, and here the list has no other
/// spell. Wrath has no journal.
fn get_companion_info(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetCompanionInfo(type, index)";
    let kind = read_kind(state, USAGE)?;
    let position = read_position(state, USAGE)?;
    match read_companion(state, kind, position)? {
        #[cfg(feature = "client-wrath")]
        Some(spell) => wrath::push_companion_info(state, spell),
        _ => Ok(0),
    }
}

/// The cast of the spell, without the checks of the mount journal and without a dismount.
fn call_companion(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: CallCompanion(type, index)";
    let kind = read_kind(state, USAGE)?;
    let position = read_action_position(state, USAGE)?;
    let Some(spell) = read_companion(state, kind, position)? else {
        return Ok(0);
    };
    #[cfg(feature = "client-wrath")]
    if kind == CompanionKind::Critter {
        return wrath::set_active_critter(state, Some(spell));
    }
    execute_spell_on_optional_unit(state, spell, None)?;
    Ok(0)
}

/// Cancels the active auras of the list. Without one it does nothing and sends no event.
fn dismiss_companion(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_kind(state, "Usage: DismissCompanion(type)")?;
    #[cfg(feature = "client-wrath")]
    if kind == CompanionKind::Critter {
        return wrath::set_active_critter(state, None);
    }
    let spells = companion_spells(&*borrow_state(state)?, kind);
    for spell in spells.into_iter().flatten() {
        cancel_matching(state, |aura| aura.spell_id as u32 == spell)?;
    }
    Ok(0)
}

/// The spell goes on the cursor, also on the clients that have a mount cursor. A cursor that holds
/// a spell only becomes empty: the same spell is put down, another one is dropped.
fn pickup_companion(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: PickupCompanion(type, index)";
    if protected_call_refused(state, true)? {
        return Ok(0);
    }
    let kind = read_kind(state, USAGE)?;
    let position = read_action_position(state, USAGE)?;
    let Some(spell_id) = read_companion(state, kind, position)? else {
        return Ok(0);
    };
    if cursor_model::current_mode(state)? == cursor_model::MODE_SPELL {
        cancel_cursor_payload(state)?;
        return Ok(0);
    }
    cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    cursor_model::legacy_changed(state);
    Ok(0)
}

/// The start and the duration of the cooldown of the spell, and 1. INFERRED: the values are those of
/// the spell on Mists, Era and Anniversary; the usage text is VERIFIED on Mists (answer 425).
#[cfg(classic_client_api)]
fn get_companion_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetCompanionCooldown(type, index)";
    let kind = read_kind(state, USAGE)?;
    let position = read_position(state, USAGE)?;
    let Some(spell) = read_companion(state, kind, position)? else {
        return Ok(0);
    };
    let (start, duration) = {
        let sim = borrow_state(state)?;
        spell_cooldown_times(&sim, spell, sim.clock_elapsed().as_secs_f64())
    };
    for value in [start, duration, 1.0] {
        state.push(Val::Num(value));
    }
    Ok(3)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "GetCompanionCooldown", get_companion_cooldown)?;
    LuaApiMut::register_function(lua, "GetNumCompanions", get_num_companions)?;
    LuaApiMut::register_function(lua, "GetCompanionInfo", get_companion_info)?;
    LuaApiMut::register_function(lua, "CallCompanion", call_companion)?;
    LuaApiMut::register_function(lua, "DismissCompanion", dismiss_companion)?;
    LuaApiMut::register_function(lua, "PickupCompanion", pickup_companion)?;
    Ok(())
}
