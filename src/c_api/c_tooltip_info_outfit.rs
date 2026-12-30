//! Outfit-name tooltip; no fabricated slot summaries.
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

// TooltipInfoSharedDocumentation: Enum.TooltipDataType.Outfit.
const OUTFIT_TOOLTIP_TYPE: f64 = 27.0;
const USAGE: &str = "Usage: local data = C_TooltipInfo.GetOutfit(outfitID)";

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetOutfit", outfit)
}
/// INFERRED (R88h184 pending): a placed saved outfit uses its catalog identity.
pub(crate) fn push_action_outfit(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let id = borrow_state(state)?.action_outfits.get(&slot).copied();
    let Some(id) = id.filter(|id| *id > 0) else {
        return Ok(false);
    };
    let Some(name) = read_outfit_name(state, id as f64)? else {
        return Ok(false);
    };
    publish_title(state, id as f64, &name);
    Ok(true)
}

fn outfit(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_outfit_id(state)?;
    if id == 0.0 {
        return Ok(0);
    }
    let name = read_outfit_name(state, id)?;
    let Some(name) = name else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    publish_title(state, id, &name);
    Ok(1)
}

/// The id is a uint32: VERIFIED on Forever (R88n.8), INFERRED on Retail and PTR.
fn read_outfit_id(state: &LuaState) -> LuaResult<f64> {
    read_usage_number(state, 1, NumberKind::Uint32, USAGE).map(f64::trunc)
}

#[cfg(feature = "client-wowforever")]
fn read_outfit_name(state: &LuaState, id: f64) -> LuaResult<Option<String>> {
    let name = borrow_state(state)?
        .transmog_outfit_catalog
        .entries
        .iter()
        .find(|entry| entry.outfit_id as f64 == id)
        .map(|entry| entry.name.clone())
        .unwrap_or_default();
    Ok(Some(name))
}

#[cfg(feature = "retail-12-0-5")]
fn read_outfit_name(state: &LuaState, id: f64) -> LuaResult<Option<String>> {
    let name = borrow_state(state)?
        .transmog_outfit_catalog
        .entries
        .iter()
        .find(|entry| entry.outfit_id as f64 == id)
        .map(|entry| entry.name.clone());
    Ok(name)
}
fn publish_title(state: &mut LuaState, id: f64, name: &str) {
    // INFERRED bounded title-only payload. Native line layout/appearance descriptions
    // are not known; the catalog name/identity and declared TooltipData shape are modeled.
    let result = create_table(state);
    state.push(result);
    table_set(state, result, "type", Val::Num(OUTFIT_TOOLTIP_TYPE));
    table_set(state, result, "id", Val::Num(id));
    let lines = create_table(state);
    table_set(state, result, "lines", lines);
    let title = create_table(state);
    crate::c_api::helpers::set_table_array(state, lines, 1, title);
    table_set(state, title, "type", Val::Num(0.0));
    let text = create_string(state, name);
    table_set(state, title, "leftText", text);
}
