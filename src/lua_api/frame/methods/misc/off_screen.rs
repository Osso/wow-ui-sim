//! `OffScreenFrame` (`SimpleOffScreenFrameAPIDocumentation.lua`).
//!
//! The simulator draws no frame into a texture of its own. INFERRED: a snapshot that cannot be
//! taken has no ID, so no ID is valid and none can be applied.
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
    ("TakeSnapshot", unavailable),
    ("UsesNPOT", unavailable),
    ("ApplySnapshot", refused),
    ("IsSnapshotValid", refused),
    ("TestPrintToFile", refused),
    ("Flush", |state| {
        frame_id_from_stack(state, 1)?;
        Ok(0)
    }),
];

fn unavailable(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    Val::Nil.into_stack(state)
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
