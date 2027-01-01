//! Seeded quest/runtime surface restored for the rilua global registrar.
//!
//! Master used `c_quest_api.rs` for this. The rilua branch removed that file
//! without replacing the quest/watch/objective surface, which leaves the
//! objective tracker with no watched quests to render.

pub mod data;
pub mod handlers;
#[cfg(feature = "client-wrath")]
pub(crate) use handlers::push_required_item;
#[cfg(any(modern_retail_api, classic_client_api))]
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use handlers::push_reward_row;
#[cfg(feature = "client-wrath")]
pub(crate) use handlers::select_log_row;
#[cfg(classic_client_api)]
mod classic_quest_watch;
pub mod legacy_globals;
#[cfg(modern_retail_api)]
pub mod old_quest_queries;
pub mod register;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    feature = "client-wowforever"
))]
pub mod reward_factions;
pub mod task_quest;
#[cfg(feature = "client-wrath")]
mod wrath_gossip;
#[cfg(feature = "client-wrath")]
mod wrath_objectives;
#[cfg(feature = "client-wrath")]
mod wrath_quest_log;
#[cfg(feature = "client-wrath")]
mod wrath_quest_watch;

use crate::lua_api::methods::create_table;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub(crate) use handlers::has_quest_data;
pub(super) use handlers::is_world_quest;

pub type SurfaceFn = fn(&mut LuaState) -> rilua::LuaResult<u32>;

/// Look up or create a global table by name, returning a GcRef to it.
pub(super) fn ensure_global_table(state: &mut LuaState, name: &'static str) -> GcRef<Table> {
    let key = state.gc.intern_string_static(name.as_bytes());
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|table| table.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(table_ref)) = existing {
        return table_ref;
    }
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), table, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    table_ref
}
