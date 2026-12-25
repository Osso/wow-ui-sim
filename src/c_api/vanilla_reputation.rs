//! `C_Reputation` members of the Era and Anniversary clients, over `SimState.factions`.
//!
//! VERIFIED (wowless `wow_classic_era` and `wow_anniversary`): the clients have these four
//! members besides the paragon and major faction queries; the list is in the legacy
//! globals (`lua_api/globals/real/legacy_reputation.rs`), not in the namespace.

use crate::c_api::c_reputation::is_account_wide_reputation;
use crate::c_api::reputation_model::{ReputationFaction, publish_row, request_reward};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::{FactionEntry, SimState};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val};

const METHODS: &[(&str, RustFn)] = &[
    ("GetGuildFactionData", get_guild_faction_data),
    ("GetWatchedFactionData", get_watched_faction_data),
    ("IsAccountWideReputation", is_account_wide_reputation),
    ("RequestFactionParagonPreloadRewardData", request_reward),
];

/// The faction record of guild reputation.
const GUILD_FACTION_ID: i32 = 1168;

pub(crate) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for &(name, method) in METHODS {
        table_set_rust_fn_static(state, table, name, method)?;
    }
    Ok(())
}

fn published_row(sim: &SimState, row: &FactionEntry) -> ReputationFaction {
    ReputationFaction {
        faction_id: row.faction_id as i32,
        name: Some(row.name.clone()),
        description: Some(row.description.clone()),
        reaction: row.standing,
        bottom: row.bottom as i32,
        top: row.top as i32,
        standing: row.earned as i32,
        at_war: row.at_war,
        can_toggle_at_war: row.can_toggle_at_war,
        is_child: row.is_child,
        is_header: row.is_header,
        is_header_with_rep: row.is_header && row.has_rep,
        is_collapsed: row.is_collapsed,
        has_bonus_rep_gain: row.has_bonus_rep_gain,
        can_set_inactive: !row.is_header,
        is_inactive: sim.wrath_legacy.inactive_factions.contains(&row.faction_id),
        ..Default::default()
    }
}

fn push_optional_row(
    state: &mut LuaState,
    row: Option<ReputationFaction>,
    watched: Option<i32>,
) -> LuaResult<u32> {
    let output = row.map_or(Val::Nil, |row| publish_row(state, row, watched));
    state.push(output);
    Ok(1)
}

/// Nil while no faction is watched: the watch bar is then hidden.
fn get_watched_faction_data(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        sim.factions
            .iter()
            .find(|row| row.is_watched)
            .map(|row| published_row(&sim, row))
    };
    let watched = row.as_ref().map(|row| row.faction_id);
    push_optional_row(state, row, watched)
}

/// INFERRED: nil outside a guild; in a guild the values of `GetGuildFactionInfo`.
fn get_guild_faction_data(state: &mut LuaState) -> LuaResult<u32> {
    let row = borrow_state(state)?
        .world
        .guild_name
        .clone()
        .map(|name| ReputationFaction {
            faction_id: GUILD_FACTION_ID,
            name: Some(name),
            description: Some("Guild".into()),
            reaction: 8,
            top: 1000,
            standing: 1000,
            ..Default::default()
        });
    push_optional_row(state, row, None)
}
