//! Forever 70707 MajorFactionsDocumentation.lua:55–69,126–139,287–299.
//! INFERRED (R88h89): server progression data is absent until supplied.
use crate::lua_api::methods::{borrow_state, create_table_with_fields};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

use super::MajorFactionData;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMajorFactionProgressionInfo",
        get_progression,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetTotalReputationForRenownLevel",
        total_reputation,
    )
}

fn get_progression(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let row = borrow_state(state)?.major_factions.get(&id).cloned();
    let value = row
        .as_ref()
        .map_or(Val::Nil, |row| build_progression(state, row));
    state.push(value);
    Ok(1)
}

fn build_progression(state: &mut LuaState, row: &MajorFactionData) -> Val {
    let Some(caps) = &row.progression else {
        return Val::Nil;
    };
    let num = |n| Val::Num(f64::from(n));
    create_table_with_fields(
        state,
        &[
            ("renownLevel", num(row.renown_level)),
            ("renownReputationEarned", num(row.renown_reputation_earned)),
            ("renownLevelThreshold", num(row.renown_level_threshold)),
            ("maxLevel", num(row.max_level)),
            (
                "previousWeekProgressiveMaxLevel",
                num(caps.previous_week_max),
            ),
            ("currentWeekProgressiveMaxLevel", num(caps.current_week_max)),
            ("weekNumber", num(caps.week_number)),
        ],
    )
}

fn total_reputation(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    let total = borrow_state(state)?
        .major_factions
        .get(&id)
        .and_then(|row| row.progression.as_ref())
        .and_then(|caps| caps.total_reputation_by_level.get(&level))
        .copied()
        .unwrap_or(0);
    state.push(Val::Num(f64::from(total)));
    Ok(1)
}
