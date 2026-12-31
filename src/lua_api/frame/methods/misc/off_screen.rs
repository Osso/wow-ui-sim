//! `OffScreenFrame` (`SimpleOffScreenFrameAPIDocumentation.lua`).
//!
//! The simulator draws no frame into a texture of its own, so each snapshot fails. VERIFIED
//! (clean-room answer 651m): a failed snapshot gives 0, and add-ons are refused.
use crate::lua_api::globals::real::protected_globals::refuse_tainted_secure_call;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{FromStack, IntoStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};

/// The value of a new frame in the wowless data.
const DEFAULT_MAX_SNAPSHOTS: f64 = 1.0;

const METHODS: &[(&str, RustFn)] = &[
    ("GetMaxSnapshots", |state| {
        let id = frame_id_from_stack(state, 1)?;
        let stored = borrow_state(state)?
            .off_screen_max_snapshots
            .get(&id)
            .copied();
        stored.unwrap_or(DEFAULT_MAX_SNAPSHOTS).into_stack(state)
    }),
    ("SetMaxSnapshots", |state| {
        let id = frame_id_from_stack(state, 1)?;
        let count = f64::from_stack(state, 2)?;
        borrow_state_mut(state)?
            .off_screen_max_snapshots
            .insert(id, count);
        Ok(0)
    }),
    ("TakeSnapshot", |state| {
        for_secure_caller(state, Val::Num(0.0))
    }),
    ("UsesNPOT", |state| {
        for_secure_caller(state, Val::Bool(true))
    }),
    ("ApplySnapshot", refused),
    ("IsSnapshotValid", refused),
    ("TestPrintToFile", refused),
    ("Flush", |state| {
        frame_id_from_stack(state, 1)?;
        Ok(0)
    }),
];

/// `result`, or nil for a refused add-on.
fn for_secure_caller(state: &mut LuaState, result: Val) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    let refused = refuse_tainted_secure_call(state)?;
    state.push(if refused { Val::Nil } else { result });
    Ok(1)
}

fn refused(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    false.into_stack(state)
}

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in METHODS {
        table_set_rust_fn_static(state, table, name, *function)?;
    }
    Ok(())
}
