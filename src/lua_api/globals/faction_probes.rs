//! Faction / reputation probe + selection globals.
//!
//! - `GetFactionInfoByID(factionID)` → (classic clients only) 16-value shape from a
//!   matching `SimState.factions` entry, or nothing when unknown. Mists replaces it with
//!   `c_api::mists_reputation_list`, over its own state.
//! - `GetGuildFactionInfo()`         → (classic clients only) 6-value shape for the synthetic
//!   guild faction: name from `world.guild_name`, other fields fixed
//!   to Exalted / Friendly defaults until the sim models guild rep.
//! - `GetSelectedFaction()`          → (classic clients only) `SimState.selected_faction_index`.
//! - `SetSelectedFaction(index)`     → (classic clients only) write it back, or clear it outside
//!   the list; no event.
//! - `SetWatchedFaction(index)`      → (Wrath only) write
//!   `SimState.watched_faction_index` and flip the matching entry's
//!   `is_watched` flag; fires `UPDATE_FACTION`.
//! - `GetWatchedFactionInfo()`       → (Wrath only) legacy status-bar tuple for the
//!   currently watched faction, or nil when no faction is watched.

use crate::c_api::c_reputation;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::closure::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table as RiluaTable;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

/// `GetGuildFactionInfo()` — retail: `(name, description, standingID,
/// bottomValue, topValue, earnedValue)`. We synthesise a guild faction
/// from `WorldState.guild_name` at Exalted (8) standing; the sim
/// doesn't model guild reputation progression.
fn get_guild_faction_info(state: &mut LuaState) -> LuaResult<u32> {
    let guild_name = borrow_state(state)?.world.guild_name.clone();
    let Some(guild_name) = guild_name else {
        return Ok(0);
    };
    let name = create_string(state, &guild_name);
    let description = create_string(state, "Guild");
    state.push(name);
    state.push(description);
    state.push(Val::Num(8.0)); // standingID: Exalted
    state.push(Val::Num(0.0)); // bottomValue
    state.push(Val::Num(1000.0)); // topValue
    state.push(Val::Num(1000.0)); // earnedValue (capped)
    Ok(6)
}

/// `GetSelectedFaction()` — 1-based reputation-window index.
fn get_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let idx = borrow_state(state)?.selected_faction_index;
    state.push(Val::Num(idx as f64));
    Ok(1)
}

/// `SetSelectedFaction(index)` — select a reputation-window row.
/// An index outside the list clears the selection. No event fires. VERIFIED on Mists 5.5.4
/// (clean room request 104).
fn set_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    {
        let mut sim = borrow_state_mut(state)?;
        let in_list = (1..=sim.factions.len() as i32).contains(&index);
        sim.selected_faction_index = if in_list { index } else { 0 };
    }
    Ok(0)
}

/// Only the classic clients have this global. Mists replaces it with
/// `c_api::mists_reputation_list`, over its own state.
#[cfg(not(modern_retail_api))]
mod faction_info_by_id {
    use crate::lua_api::methods::{borrow_state, create_string};
    use crate::lua_bridge::stack_val;
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, LuaResult, Val};

    pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
        LuaApiMut::register_function(lua, "GetFactionInfoByID", get_faction_info_by_id)?;
        Ok(())
    }

    fn stack_u32(state: &LuaState, index: i32) -> Option<u32> {
        match stack_val(state, index) {
            Val::Num(n) if n >= 0.0 => Some(n as u32),
            _ => None,
        }
    }

    /// `GetFactionInfoByID(factionID)` — 16 values per row, or nothing when no row has the ID.
    fn get_faction_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
        let Some(faction_id) = stack_u32(state, 1) else {
            return Ok(0);
        };
        let Some(entry) = borrow_state(state)?
            .factions
            .iter()
            .find(|e| e.faction_id == faction_id)
            .cloned()
        else {
            return Ok(0);
        };
        push_faction_info(state, &entry);
        state.push(Val::Num(entry.faction_id as f64)); // 14: factionID
        state.push(Val::Bool(entry.has_bonus_rep_gain)); // 15: hasBonusRepGain
        state.push(Val::Bool(entry.can_be_lfg_bonus)); // 16: canBeLFGBonus
        Ok(16)
    }

    fn push_faction_info(state: &mut LuaState, entry: &crate::lua_api::state::FactionEntry) {
        let name = create_string(state, &entry.name);
        let description = create_string(state, &entry.description);
        state.push(name); // 1: name
        state.push(description); // 2: description
        state.push(Val::Num(entry.standing as f64)); // 3: standingID
        state.push(Val::Num(entry.bottom as f64)); // 4: bottomValue
        state.push(Val::Num(entry.top as f64)); // 5: topValue
        state.push(Val::Num(entry.earned as f64)); // 6: earnedValue
        state.push(Val::Bool(entry.at_war)); // 7: atWarWith
        state.push(Val::Bool(entry.can_toggle_at_war)); // 8: canToggleAtWar
        state.push(Val::Bool(entry.is_header)); // 9: isHeader
        state.push(Val::Bool(entry.is_collapsed)); // 10: isCollapsed
        state.push(Val::Bool(entry.has_rep)); // 11: hasRep
        state.push(Val::Bool(entry.is_watched)); // 12: isWatched
        state.push(Val::Bool(entry.is_child)); // 13: isChild
    }
}

/// Wrath only (vendor caller: `FrameXML/ReputationFrame.lua:324`). The other clients have
/// neither global (VERIFIED: wowless API dumps); they use `C_Reputation`.
#[cfg(feature = "client-wrath")]
mod watched_faction {
    use super::stack_i32;
    use crate::event::Event;
    use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, LuaResult, Val};

    pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
        LuaApiMut::register_function(lua, "SetWatchedFaction", set_watched_faction)?;
        LuaApiMut::register_function(lua, "GetWatchedFactionInfo", get_watched_faction_info)?;
        Ok(())
    }

    fn push_update_faction_event(state: &mut LuaState) -> LuaResult<()> {
        borrow_state_mut(state)?.events.push(Event {
            name: "UPDATE_FACTION".to_string(),
            args: Vec::new(),
        });
        Ok(())
    }

    /// `SetWatchedFaction(index)` — show the faction on the XP bar and
    /// clear the previous watch flag. `index == 0` stops watching.
    fn set_watched_faction(state: &mut LuaState) -> LuaResult<u32> {
        let index = stack_i32(state, 1).unwrap_or(0);
        {
            let mut sim = borrow_state_mut(state)?;
            let len = sim.factions.len() as i32;
            let clamped = index.clamp(0, len);
            for entry in sim.factions.iter_mut() {
                entry.is_watched = false;
            }
            if clamped > 0 {
                if let Some(entry) = sim.factions.get_mut((clamped - 1) as usize) {
                    entry.is_watched = true;
                }
            }
            sim.watched_faction_index = clamped;
        }
        push_update_faction_event(state)?;
        Ok(0)
    }

    fn get_watched_faction_info(state: &mut LuaState) -> LuaResult<u32> {
        let Some(entry) = watched_faction_entry(state)? else {
            return Ok(0);
        };

        let name = create_string(state, &entry.name);
        state.push(name);
        state.push(Val::Num(entry.standing as f64));
        state.push(Val::Num(entry.bottom as f64));
        state.push(Val::Num(entry.top as f64));
        state.push(Val::Num(entry.earned as f64));
        state.push(Val::Num(entry.faction_id as f64));
        Ok(6)
    }

    fn watched_faction_entry(
        state: &LuaState,
    ) -> LuaResult<Option<crate::lua_api::state::FactionEntry>> {
        let sim = borrow_state(state)?;
        let index = sim.watched_faction_index;
        if index <= 0 {
            return Ok(None);
        }

        let entry = sim.factions.get((index - 1) as usize).cloned();
        Ok(entry)
    }
}

const REPUTATION_METHODS: &[(&str, RustFn)] = &[
    ("IsFactionParagon", c_reputation::is_faction_paragon),
    (
        "IsFactionParagonForCurrentPlayer",
        c_reputation::is_faction_paragon_for_current_player,
    ),
    (
        "GetFactionParagonInfo",
        c_reputation::get_faction_paragon_info,
    ),
    ("IsMajorFaction", c_reputation::is_major_faction),
];

fn register_reputation_namespace(lua: &mut rilua::Lua) -> crate::Result<()> {
    let reputation = reuse_or_create_namespace_table(lua, "C_Reputation");
    let Val::Table(reputation_ref) = reputation else {
        unreachable!("namespace table must be a table");
    };
    install_static_methods(lua.state_mut(), reputation_ref, REPUTATION_METHODS)?;
    if crate::c_api::reputation_model::active() {
        crate::c_api::reputation_model::register(lua.state_mut(), reputation_ref)?;
    }
    #[cfg(vanilla_client_api)]
    crate::c_api::vanilla_reputation::register(lua.state_mut(), reputation_ref)?;
    #[cfg(feature = "client-mists")]
    crate::c_api::mists_reputation::register(lua.state_mut(), reputation_ref)?;
    LuaApiMut::set_global_val(lua, "C_Reputation", reputation)?;
    Ok(())
}

fn reuse_or_create_namespace_table(lua: &mut rilua::Lua, global_name: &str) -> Val {
    let existing = LuaApiMut::get_global_val(lua, global_name);
    match existing {
        Val::Table(table) => Val::Table(table),
        _ => create_table(lua.state_mut()),
    }
}

fn install_static_methods(
    state: &mut LuaState,
    table_ref: GcRef<RiluaTable>,
    methods: &[(&'static str, RustFn)],
) -> crate::Result<()> {
    for &(name, func) in methods {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(modern_retail_api))]
    faction_info_by_id::register(lua)?;
    if crate::client_profile::ACTIVE.is_classic() {
        LuaApiMut::register_function(lua, "GetGuildFactionInfo", get_guild_faction_info)?;
        LuaApiMut::register_function(lua, "GetSelectedFaction", get_selected_faction)?;
        LuaApiMut::register_function(lua, "SetSelectedFaction", set_selected_faction)?;
    }
    #[cfg(feature = "client-wrath")]
    watched_faction::register(lua)?;
    register_reputation_namespace(lua)?;
    Ok(())
}
