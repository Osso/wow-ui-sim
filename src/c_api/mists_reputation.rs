//! `C_Reputation` members of the Mists client besides the paragon and major faction queries.
//!
//! VERIFIED (clean room answers 148 and 174): the client has these four; the list is only in
//! the legacy globals (`mists_reputation_list.rs`), over the same state.

use crate::c_api::mists_faction_catalog as catalog;
use crate::c_api::reputation_model::{
    ReputationFaction, ReputationModel, publish_row, request_reward, required_id,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val};

const METHODS: &[(&str, RustFn)] = &[
    ("GetGuildFactionData", get_guild_faction_data),
    ("GetWatchedFactionData", get_watched_faction_data),
    ("IsAccountWideReputation", is_account_wide_reputation),
    // VERIFIED: no result, and no request without a paragon reference. No record of build
    // 5.5.4.70268 has one.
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

/// VERIFIED: one explicit nil without a row.
fn push_optional_row(
    state: &mut LuaState,
    row: Option<ReputationFaction>,
    watched: Option<i32>,
) -> LuaResult<u32> {
    let output = row.map_or(Val::Nil, |mut row| {
        row.is_account_wide = catalog::is_account_wide(row.faction_id);
        publish_row(state, row, watched)
    });
    state.push(output);
    Ok(1)
}

fn watched_row(model: &ReputationModel, slot: i16) -> Option<ReputationFaction> {
    let is_watched = |row: &&ReputationFaction| row.reputation_index == Some(i32::from(slot));
    model.factions.iter().find(is_watched).cloned()
}

fn get_watched_faction_data(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        sim.last_watched_reputation_slot_request
            .filter(|&slot| slot >= 0)
            .and_then(|slot| watched_row(&sim.reputation, slot))
    };
    let watched = row.as_ref().map(|row| row.faction_id);
    push_optional_row(state, row, watched)
}

/// VERIFIED: the record gives a row also without a guild, with the name of the record.
/// The standing in a guild is the sample of `GetGuildFactionInfo`.
fn guild_row(guild_name: Option<String>) -> Option<ReputationFaction> {
    let row = catalog::record(GUILD_FACTION_ID)?.neutral_row();
    let Some(name) = guild_name else {
        return Some(row);
    };
    Some(ReputationFaction {
        name: Some(name),
        reaction: 8,
        top: 1000,
        standing: 1000,
        ..row
    })
}

fn get_guild_faction_data(state: &mut LuaState) -> LuaResult<u32> {
    let guild_name = borrow_state(state)?.world.guild_name.clone();
    push_optional_row(state, guild_row(guild_name), None)
}

fn is_account_wide_reputation(state: &mut LuaState) -> LuaResult<u32> {
    let id = required_id(
        state,
        "Usage: local isAccountWide = C_Reputation.IsAccountWideReputation(factionID)",
    )?;
    state.push(Val::Bool(catalog::is_account_wide(id)));
    Ok(1)
}
