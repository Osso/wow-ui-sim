//! The Wrath parts of the companion lists: the critters, the rows and the cooldown, from explicit
//! host eligibility and creature metadata.
use crate::lua_api::globals::real::companions::{read_companion, read_kind, read_position};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

mod recovery;

/// One value for each collected species that the host marks as a critter.
pub(in crate::lua_api::globals::real) fn critter_spells(sim: &SimState) -> Vec<Option<u32>> {
    let owned_species: std::collections::BTreeSet<i32> = sim
        .world
        .pets
        .iter()
        .filter(|pet| pet.is_collected)
        .map(|pet| pet.species_id as i32)
        .filter(|species| sim.wrath_legacy.eligible_critters.contains(species))
        .collect();
    let spell_of = |species: &i32| sim.wrath_legacy.critter_spells.get(species).copied();
    let mut spells: Vec<_> = owned_species.iter().map(spell_of).collect();
    // Resolved creature-name ordering; species order breaks unresolved/equal names
    // deterministically as simulator policy, not a native tie rule.
    spells.sort_by_cached_key(|spell| {
        spell
            .and_then(|spell| sim.wrath_legacy.companion_metadata.get(&spell))
            .and_then(|row| row.name.as_ref())
            .map(|name| name.to_lowercase())
    });
    spells
}

/// `GetCompanionInfo`: creature ID, name, spell ID, icon, and 1 for the active companion.
pub(in crate::lua_api::globals::real) fn push_companion_info(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        let row = sim.wrath_legacy.companion_metadata.get(&spell_id);
        row.cloned().map(|mut row| {
            row.active |= is_active_mount(&sim, spell_id);
            row
        })
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let [name, icon] = [row.name, row.icon_path]
        .map(|text| text.map_or(Val::Nil, |text| create_string(state, &text)));
    state.push(Val::Num(f64::from(row.creature_id)));
    state.push(name);
    state.push(Val::Num(f64::from(spell_id)));
    state.push(icon);
    state.push(if row.active { Val::Num(1.0) } else { Val::Nil });
    Ok(5)
}

fn is_active_mount(sim: &SimState, spell_id: u32) -> bool {
    let mut mounts = sim.world.mounts.iter();
    let active = sim.world.active_mount_id;
    mounts.any(|mount| mount.spell_id == spell_id && active == Some(mount.mount_id))
}

// Request-11 Q5: this wrapper queries the companion spell, not creature metadata.
fn get_companion_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetCompanionCooldown(type, index)";
    let kind = read_kind(state, USAGE)?;
    let position = read_position(state, USAGE)?;
    let Some(spell_id) = read_companion(state, kind, position)? else {
        return Ok(0);
    };
    let (start, duration, enable) = {
        let sim = borrow_state(state)?;
        if sim.wrath_legacy.companion_player_absent {
            return Ok(0);
        }
        recovery::companion_cooldown_times(&sim, spell_id, sim.clock_elapsed().as_millis() as u32)
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(enable));
    Ok(3)
}

/// Makes the critter the active one, or none. Without a change it sends no event.
pub(in crate::lua_api::globals::real) fn set_active_critter(
    state: &mut LuaState,
    active: Option<u32>,
) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let legacy = &mut sim.wrath_legacy;
        let mut changed = false;
        for spell in legacy.critter_spells.values() {
            if let Some(row) = legacy.companion_metadata.get_mut(spell) {
                let is_active = Some(*spell) == active;
                changed |= row.active != is_active;
                row.active = is_active;
            }
        }
        changed
    };
    if changed {
        let kind = create_string(state, "CRITTER");
        dispatch_event_now(state, "COMPANION_UPDATE", &[kind])?;
    }
    Ok(0)
}

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetCompanionCooldown", get_companion_cooldown)?;
    Ok(())
}
