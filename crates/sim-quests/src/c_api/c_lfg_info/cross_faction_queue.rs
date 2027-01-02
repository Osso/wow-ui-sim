//! Cross-faction queue decisions from pinned dungeon flags and a supplied launch count.
use crate::lua_api::globals::group_queries::active_party_count;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const BLOCK_CROSS_FACTION: i32 = 1 << 18;
const EXEMPT_FROM_FULL_PREMADE: i32 = 1 << 13;

pub fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    // Retail LFGInfoDocumentation.lua:11,90,105; R88h139 verifies bit tests on 70688.
    // INFERRED on Forever: the same declarations; every queue flag of its table is zero.
    for (name, query) in [
        (
            "AreCrossFactionGroupQueuesAllowed",
            allows_cross_faction as rilua::RustFn,
        ),
        (
            "DoesCrossFactionQueueRequireFullPremade",
            requires_full_premade,
        ),
        (
            "DoesActivePartyMeetPremadeLaunchCount",
            meets_premade_launch_count,
        ),
    ] {
        table_set_rust_fn_static(state, table, name, query)?;
    }
    Ok(())
}

fn allows_cross_faction(state: &mut LuaState) -> LuaResult<u32> {
    push_flag_clear(state, BLOCK_CROSS_FACTION)
}

fn requires_full_premade(state: &mut LuaState) -> LuaResult<u32> {
    push_flag_clear(state, EXEMPT_FROM_FULL_PREMADE)
}

fn push_flag_clear(state: &mut LuaState, flag: i32) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let clear = dungeon_flags()
        .get(&id)
        .is_some_and(|bits| bits & flag == 0);
    state.push(Val::Bool(clear));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
const QUEUE_FLAGS_TSV: &str = include_str!(
    "../../../../../data/blizzard/db2/wowforever-1.60.1.71619/LFGDungeons-queue-flags.tsv"
);
#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
const QUEUE_FLAGS_TSV: &str = include_str!(
    "../../../../../data/blizzard/db2/retail-12.1.5.70783/LFGDungeons-queue-flags.tsv"
);
#[cfg(feature = "client-ptr")]
const QUEUE_FLAGS_TSV: &str =
    include_str!("../../../../../data/blizzard/db2/ptr-12.1.7.70493/LFGDungeons-queue-flags.tsv");

fn dungeon_flags() -> &'static BTreeMap<i32, i32> {
    static FLAGS: OnceLock<BTreeMap<i32, i32>> = OnceLock::new();
    FLAGS.get_or_init(|| QUEUE_FLAGS_TSV.lines().map(parse_flags).collect())
}

fn parse_flags(row: &str) -> (i32, i32) {
    let (id, bits) = row
        .split_once('\t')
        .expect("pinned LFGDungeons ID and Flags_0");
    (
        id.parse().expect("pinned LFGDungeons ID"),
        bits.parse().expect("pinned LFGDungeons Flags_0"),
    )
}

fn meets_premade_launch_count(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let count = active_party_count(state)?;
    let sim = borrow_state(state)?;
    let supplied = sim.lfg_queue_entries.iter().find_map(|row| {
        if row.entry_id != id {
            return None;
        }
        row.premade_launch_count
    });
    let meets = sim.player.present && supplied.is_some_and(|minimum| count + 1 >= minimum);
    drop(sim);
    state.push(Val::Bool(meets));
    Ok(1)
}
