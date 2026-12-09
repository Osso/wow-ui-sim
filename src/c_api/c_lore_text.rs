//! Host-supplied lore rows for campaign overviews.

#[cfg(feature = "client-retail")]
use crate::c_api::{ensure_namespace, helpers::set_table_array};
#[cfg(feature = "client-retail")]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(feature = "client-retail")]
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
#[cfg(feature = "client-retail")]
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
#[cfg(feature = "client-retail")]
use rilua::vm::state::LuaState;
#[cfg(feature = "client-retail")]
use rilua::{LuaResult, Val};

/// An entry in the campaign lore response.
#[derive(Clone, Debug)]
pub struct LoreTextEntry {
    pub text: String,
    pub is_header: bool,
}

#[cfg(feature = "client-retail")]
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail LoreTextDocumentation.lua:11,27,40.
    let namespace = ensure_namespace(state, "C_LoreText")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "RequestLoreTextForCampaignID",
        request_lore,
    )
}

#[cfg(feature = "client-retail")]
fn request_lore(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let entries = borrow_state(state)?.campaign_lore.get(&id).cloned();
    let Some(entries) = entries else {
        return Ok(0);
    };
    let rows = build_lore_rows(state, entries);
    dispatch_event_now(
        state,
        "LORE_TEXT_UPDATED_CAMPAIGN",
        &[Val::Num(id.into()), rows],
    )?;
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn build_lore_rows(state: &mut LuaState, entries: Vec<LoreTextEntry>) -> Val {
    let rows = create_table(state);
    for (index, entry) in entries.into_iter().enumerate() {
        let row = create_table(state);
        let text = create_string(state, &entry.text);
        table_set(state, row, "text", text);
        table_set(state, row, "isHeader", Val::Bool(entry.is_header));
        set_table_array(state, rows, index as i64 + 1, row);
    }
    rows
}
