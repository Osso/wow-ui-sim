//! The theme sets, wallpapers and dyes that the player used last, evidence: clean-room answer 574.
//!
//! VERIFIED: three separate lists, each with at most four IDs and the newest at the end. INFERRED:
//! an ID enters its list when the request goes out. UNKNOWN: whether a list survives a logout.
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const LIMIT: usize = 4;

/// Puts the ID at the newest end. The oldest IDs leave a full list.
pub(super) fn remember<T: PartialEq>(list: &mut Vec<T>, id: T) {
    list.retain(|known| *known != id);
    list.push(id);
    let excess = list.len().saturating_sub(LIMIT);
    list.drain(..excess);
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, RustFn); 3] = [
        ("GetRecentlyUsedDyes", dyes),
        ("GetRecentlyUsedThemeSets", theme_sets),
        ("GetRecentlyUsedWallpapers", wallpapers),
    ];
    let namespace = ensure_namespace(state, "C_HousingCustomizeMode")?;
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn dyes(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .housing
        .editor_observations
        .recent_dyes
        .clone();
    push_ids(state, &ids)
}

fn theme_sets(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .housing
        .room_customization
        .recent_themes
        .clone();
    push_ids(state, &ids)
}

fn wallpapers(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .housing
        .room_customization
        .recent_wallpapers
        .clone();
    push_ids(state, &ids)
}

fn push_ids<T: Copy + Into<f64>>(state: &mut LuaState, ids: &[T]) -> LuaResult<u32> {
    let result = create_table(state);
    state.push(result);
    for (index, &id) in ids.iter().enumerate() {
        set_table_array(state, result, (index + 1) as i64, Val::Num(id.into()));
    }
    Ok(1)
}
