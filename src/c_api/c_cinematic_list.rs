//! Retail Glue cinematic menu catalog.

use crate::c_api::{ensure_namespace, helpers::set_table_array};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaResult, Val, vm::state::LuaState};

/// One host-supplied entry from the UI cinematic catalog.
#[derive(Clone, Debug)]
pub struct UiCinematic {
    pub expansion: i32,
    pub movie_ids: Vec<i32>,
    pub button_up_atlas: String,
    pub button_down_atlas: String,
    pub title: Option<String>,
    pub disable_auto_play: bool,
    pub order_id: i32,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // VERIFIED: CinematicListDocumentation.lua:11–20, 30–41.
    let namespace = ensure_namespace(state, "C_CinematicList")?;
    table_set_rust_fn_static(state, namespace, "GetUICinematicList", project_catalog)
}

fn project_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let entries = borrow_state(state)?.ui_cinematics.clone();
    let catalog = create_table(state);
    for (index, entry) in entries.iter().enumerate() {
        let row = project_cinematic(state, entry);
        set_table_array(state, catalog, index as i64 + 1, row);
    }
    state.push(catalog);
    Ok(1)
}

fn project_cinematic(state: &mut LuaState, entry: &UiCinematic) -> Val {
    let row = create_table(state);
    table_set(
        state,
        row,
        "expansion",
        Val::Num(f64::from(entry.expansion)),
    );
    table_set(state, row, "orderID", Val::Num(f64::from(entry.order_id)));
    table_set(
        state,
        row,
        "disableAutoPlay",
        Val::Bool(entry.disable_auto_play),
    );
    let up = create_string(state, &entry.button_up_atlas);
    let down = create_string(state, &entry.button_down_atlas);
    table_set(state, row, "buttonUpAtlas", up);
    table_set(state, row, "buttonDownAtlas", down);
    if let Some(title) = &entry.title {
        let title = create_string(state, title);
        table_set(state, row, "title", title);
    }
    let ids = create_table(state);
    for (index, id) in entry.movie_ids.iter().enumerate() {
        set_table_array(state, ids, index as i64 + 1, Val::Num(f64::from(*id)));
    }
    table_set(state, row, "movieIDs", ids);
    row
}
