//! Decor chat links and names share the catalog identity used by the preview.

use super::HousingCatalogEntryID;
use super::input::read_public_integer;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// VERIFIED: Retail and Forever HousingCatalogConstantsDocumentation.lua:50.
pub(in crate::c_api::c_housing) const DECOR_ENTRY_TYPE: i32 = 1;

pub(in crate::c_api::c_housing) fn register(state: &mut LuaState) -> LuaResult<()> {
    let decor = ensure_namespace(state, "C_HousingDecor")?;
    table_set_rust_fn_static(state, decor, "GetDecorHyperlink", decor_hyperlink)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, decor, "GetDecorIcon", decor_icon)?;
    table_set_rust_fn_static(state, decor, "GetDecorName", decor_name)
}

fn decor_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_integer(Val::from_stack(state, 1)?, "decorID")?;
    let link = read_decor_name(state, id)?
        .map(|name| format!("|cff66bbff|Hhousingdecor:{id}|h[{name}]|h|r"));
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn decor_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_integer(Val::from_stack(state, 1)?, "decorID")?;
    let name = read_decor_name(state, id)?.unwrap_or_default();
    let value = create_string(state, &name);
    state.push(value);
    Ok(1)
}

fn read_decor_name(state: &LuaState, record_id: i32) -> LuaResult<Option<String>> {
    let id = HousingCatalogEntryID {
        record_id,
        entry_type: DECOR_ENTRY_TYPE,
    };
    let sim = borrow_state(state)?;
    if let Some(record) = sim.housing.catalog.entries.get(&id) {
        return Ok(Some(record.name.clone()));
    }
    Ok(seeded_decor_name(record_id).map(str::to_owned))
}

// Preserve the existing non-catalog placed/shop fixture identities from the
// temporary bootstrap. They are not entries in the empty-backed catalog.
fn seeded_decor_name(id: i32) -> Option<&'static str> {
    match id {
        1001 | 91001 => Some("Sunspire Chair"),
        1002 | 91002 => Some("Azure Upholstery"),
        2001 | 91003 => Some("Azure Reading Lamp"),
        _ => None,
    }
}

// VERIFIED: both pinned HousingDecorUIDocumentation.lua:125–139 allow no return.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn decor_icon(state: &mut LuaState) -> LuaResult<u32> {
    let record_id = read_public_integer(Val::from_stack(state, 1)?, "decorID")?;
    let id = HousingCatalogEntryID {
        record_id,
        entry_type: DECOR_ENTRY_TYPE,
    };
    let icon = borrow_state(state)?
        .housing
        .catalog
        .presentations
        .get(&id)
        .map(|row| row.icon_texture);
    if let Some(icon) = icon {
        state.push(Val::Num(f64::from(icon)));
        Ok(1)
    } else {
        Ok(0)
    }
}
