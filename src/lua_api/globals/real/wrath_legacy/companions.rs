//! Legacy companion projection from explicit host eligibility and creature metadata.
use crate::c_api::mount_summon;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::font_strings_collection::mount_journal;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::wrath_legacy_state::CompanionMetadata;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{CursorInfo, MountData};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

mod recovery;

#[derive(Clone, Copy)]
enum CompanionKind {
    Critter,
    Mount,
}

fn read_companion_kind(state: &LuaState) -> LuaResult<CompanionKind> {
    match String::from_stack(state, 1)?.to_ascii_uppercase().as_str() {
        "MOUNT" => Ok(CompanionKind::Mount),
        "CRITTER" => Ok(CompanionKind::Critter),
        _ => Err(runtime_error("companion type must be CRITTER or MOUNT")),
    }
}

fn selected_mounts(sim: &SimState) -> Vec<&MountData> {
    let mut mounts: Vec<_> = sim
        .world
        .mounts
        .iter()
        .filter(|mount| mount.is_collected)
        .filter(|mount| {
            sim.wrath_legacy
                .eligible_mounts
                .contains(&(mount.mount_id as i32))
        })
        .collect();
    // Only resolved names have an evidenced ordering. Missing-name order is unspecified.
    mounts.sort_by_cached_key(|mount| {
        sim.wrath_legacy
            .companion_metadata
            .get(&mount.spell_id)
            .and_then(|row| row.name.as_ref())
            .map(|name| name.to_lowercase())
    });
    mounts
}

fn selected_critters(sim: &SimState) -> Vec<i32> {
    let owned_species: std::collections::BTreeSet<i32> = sim
        .world
        .pets
        .iter()
        .filter(|pet| pet.is_collected)
        .map(|pet| pet.species_id as i32)
        .filter(|species| sim.wrath_legacy.eligible_critters.contains(species))
        .collect();
    let mut species: Vec<_> = owned_species.into_iter().collect();
    // Resolved creature-name ordering; species order breaks unresolved/equal names
    // deterministically as simulator policy, not a native tie rule.
    species.sort_by_cached_key(|id| {
        sim.wrath_legacy
            .critter_spells
            .get(id)
            .and_then(|spell| sim.wrath_legacy.companion_metadata.get(spell))
            .and_then(|row| row.name.as_ref())
            .map(|name| name.to_lowercase())
    });
    species
}

fn selected_companion_spell(sim: &SimState, kind: CompanionKind, index: usize) -> Option<u32> {
    match kind {
        CompanionKind::Mount => selected_mounts(sim).get(index).map(|mount| mount.spell_id),
        CompanionKind::Critter => selected_critters(sim)
            .get(index)
            .and_then(|species| sim.wrath_legacy.critter_spells.get(species))
            .copied(),
    }
}

fn get_num_companions(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_companion_kind(state)?;
    let count = {
        let sim = borrow_state(state)?;
        match kind {
            CompanionKind::Mount => selected_mounts(&sim).len(),
            CompanionKind::Critter => selected_critters(&sim).len(),
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn read_companion_info(
    sim: &SimState,
    kind: CompanionKind,
    index: usize,
) -> Option<(u32, CompanionMetadata)> {
    let spell_id = selected_companion_spell(sim, kind, index)?;
    let mut metadata = sim.wrath_legacy.companion_metadata.get(&spell_id)?.clone();
    if let CompanionKind::Mount = kind {
        let mount_id = selected_mounts(sim).get(index)?.mount_id;
        metadata.active |= sim.world.active_mount_id == Some(mount_id);
    }
    Some((spell_id, metadata))
}

fn get_companion_info(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_companion_kind(state)?;
    let index = f64::from_stack(state, 2)?;
    if index == 0.0 {
        return Err(runtime_error("Usage: GetCompanionInfo(type, index)"));
    }
    let row = {
        let sim = borrow_state(state)?;
        if index >= 1.0 {
            read_companion_info(&sim, kind, index as usize - 1)
        } else {
            None
        }
    };
    let Some((spell_id, metadata)) = row else {
        return Ok(0);
    };
    push_companion_info(state, spell_id, &metadata);
    Ok(5)
}

fn push_companion_info(state: &mut LuaState, spell_id: u32, row: &CompanionMetadata) {
    let name = row
        .name
        .as_ref()
        .map_or(Val::Nil, |name| create_string(state, name));
    let icon = row
        .icon_path
        .as_ref()
        .map_or(Val::Nil, |path| create_string(state, path));
    state.push(Val::Num(f64::from(row.creature_id)));
    state.push(name);
    state.push(Val::Num(f64::from(spell_id)));
    state.push(icon);
    state.push(if row.active { Val::Num(1.0) } else { Val::Nil });
}

// Request-11 Q5: this wrapper queries the companion spell, not creature metadata.
fn read_cooldown_index(state: &LuaState) -> LuaResult<f64> {
    let value = stack_val(state, 2);
    let index = match value {
        Val::Num(index) => Some(index),
        Val::Str(_) => val_to_string(state, value).and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    };
    match index {
        Some(index) if index != 0.0 => Ok(index),
        _ => Err(runtime_error("Usage: GetCompanionCooldown(type, index)")),
    }
}

fn get_companion_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_companion_kind(state)
        .map_err(|_| runtime_error("Usage: GetCompanionCooldown(type, index)"))?;
    let index = read_cooldown_index(state)?;
    let (start, duration, enable) = {
        let sim = borrow_state(state)?;
        if sim.wrath_legacy.companion_player_absent || index < 1.0 {
            return Ok(0);
        }
        let Some(spell_id) = selected_companion_spell(&sim, kind, index as usize - 1) else {
            return Ok(0);
        };
        recovery::companion_cooldown_times(&sim, spell_id, sim.clock_elapsed().as_millis() as u32)
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(enable));
    Ok(3)
}

fn companion_index_argument(state: &LuaState) -> LuaResult<Option<usize>> {
    let index = f64::from_stack(state, 2)?;
    Ok((index as usize).checked_sub(1))
}

/// `CallCompanion(type, index)`. A mount uses the shared mount model. INFERRED: the
/// summon has no cast time here.
fn call_companion(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_companion_kind(state)?;
    let Some(index) = companion_index_argument(state)? else {
        return Ok(0);
    };
    match kind {
        CompanionKind::Mount => {
            let mount_id = {
                let sim = borrow_state(state)?;
                selected_mounts(&sim).get(index).map(|mount| mount.mount_id)
            };
            if let Some(mount_id) = mount_id {
                mount_journal::summon_mount_by_id(state, mount_id)?;
            }
        }
        CompanionKind::Critter => {
            let spell = selected_companion_spell(&*borrow_state(state)?, kind, index);
            set_active_critter(state, spell)?;
        }
    }
    notify_companion_update(state)
}

fn dismiss_companion(state: &mut LuaState) -> LuaResult<u32> {
    match read_companion_kind(state)? {
        CompanionKind::Mount => return mount_summon::dismiss(state),
        CompanionKind::Critter => set_active_critter(state, None)?,
    }
    notify_companion_update(state)
}

fn set_active_critter(state: &mut LuaState, active: Option<u32>) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let legacy = &mut sim.wrath_legacy;
    for spell in legacy.critter_spells.values() {
        if let Some(row) = legacy.companion_metadata.get_mut(spell) {
            row.active = Some(*spell) == active;
        }
    }
    Ok(())
}

fn notify_companion_update(state: &mut LuaState) -> LuaResult<u32> {
    let kind = stack_val(state, 1);
    dispatch_event_now(state, "COMPANION_UPDATE", &[kind])?;
    Ok(0)
}

/// The companion spell goes on the cursor. UNKNOWN: `GetCursorInfo` gives "companion" in
/// the client; here it gives "spell".
fn pickup_companion(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_companion_kind(state)?;
    let Some(index) = companion_index_argument(state)? else {
        return Ok(0);
    };
    let spell = selected_companion_spell(&*borrow_state(state)?, kind, index);
    if let Some(spell_id) = spell {
        cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    }
    Ok(0)
}

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    if ACTIVE != ClientProfile::Wrath {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "GetNumCompanions", get_num_companions)?;
    LuaApiMut::register_function(lua, "CallCompanion", call_companion)?;
    LuaApiMut::register_function(lua, "DismissCompanion", dismiss_companion)?;
    LuaApiMut::register_function(lua, "PickupCompanion", pickup_companion)?;
    LuaApiMut::register_function(lua, "GetCompanionInfo", get_companion_info)?;
    LuaApiMut::register_function(lua, "GetCompanionCooldown", get_companion_cooldown)?;
    Ok(())
}
