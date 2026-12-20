//! Shared placed-decor records and hovered-decor projection.

use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaResult, vm::state::LuaState};
use serde_json::{Value, json};

// HousingCatalogConstantsDocumentation.lua:26–39.
const SMALL: i32 = 66;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedDecor {
    #[serde(rename = "decorGUID")]
    pub guid: String,
    #[serde(rename = "decorID")]
    pub id: i32,
    pub name: String,
    pub is_locked: bool,
    pub can_be_customized: bool,
    pub can_be_removed: bool,
    pub is_allowed_outdoors: bool,
    pub is_allowed_indoors: bool,
    pub is_refundable: bool,
    pub dye_slots: Vec<Value>,
    #[serde(rename = "dataTagsByID")]
    pub data_tags: Value,
    pub size: i32,
}

#[derive(Clone, Debug)]
pub struct PlacedDecorState {
    pub records: Vec<PlacedDecor>,
    pub selected: Option<String>,
    pub hovered: Option<String>,
}

impl Default for PlacedDecorState {
    fn default() -> Self {
        // Retail and Forever already use these rows in the placed-decor list.
        Self {
            records: vec![
                fixture(1001, "Sunspire Chair"),
                fixture(2001, "Azure Reading Lamp"),
            ],
            selected: Some("Decor-Selection-2001".into()),
            hovered: None,
        }
    }
}

fn fixture(id: i32, name: &str) -> PlacedDecor {
    PlacedDecor {
        guid: format!("Decor-Selection-{id}"),
        id,
        name: name.into(),
        is_locked: false,
        can_be_customized: true,
        can_be_removed: true,
        is_allowed_outdoors: true,
        is_allowed_indoors: true,
        is_refundable: false,
        dye_slots: Vec::new(),
        data_tags: json!({}),
        size: SMALL,
    }
}

impl PlacedDecorState {
    pub(super) fn find(&self, guid: &str) -> Option<&PlacedDecor> {
        self.records.iter().find(|record| record.guid == guid)
    }
}

// Clean-room 2026-12-20 item 15: all five entries share the same producer.
pub(super) fn register_hover_queries(state: &mut LuaState) -> LuaResult<()> {
    for name in [
        "C_HousingDecor",
        "C_HousingBasicMode",
        "C_HousingExpertMode",
        "C_HousingCustomizeMode",
        "C_HousingCleanupMode",
    ] {
        let ns = ensure_namespace(state, name)?;
        table_set_rust_fn_static(state, ns, "GetHoveredDecorInfo", hovered_info)?;
    }
    #[cfg(feature = "client-wowforever")]
    register_forever_hover_input(state)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_hover_input(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingDecor")?;
    table_set_rust_fn_static(state, ns, "SetPlacedDecorEntryHovered", set_forever_hover)?;
    table_set_rust_fn_static(state, ns, "IsHoveringDecor", is_forever_hovering)
}

#[cfg(feature = "client-wowforever")]
fn set_forever_hover(state: &mut LuaState) -> LuaResult<u32> {
    use crate::{lua_api::methods::borrow_state_mut, lua_bridge::FromStack};
    let guid = String::from_stack(state, 1)?;
    let hovered = bool::from_stack(state, 2)?;
    // Preserve the existing Forever input while moving its observation into Rust.
    borrow_state_mut(state)?.housing.placed_decor.hovered = hovered.then_some(guid);
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn is_forever_hovering(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?.housing.placed_decor.hovered.is_some();
    state.push(rilua::Val::Bool(hovered));
    Ok(1)
}

fn hovered_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.housing.placed_decor.hovered.clone();
    push_info(state, guid)
}

pub(super) fn push_info(state: &mut LuaState, guid: Option<String>) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        let record = guid
            .as_deref()
            .and_then(|guid| sim.housing.placed_decor.find(guid));
        match record {
            Some(record) => {
                let mut value = serde_json::to_value(record)
                    .map_err(|err| rilua::runtime_error(format!("placed decor info: {err}")))?;
                value["canAttachPet"] =
                    json!(sim.housing.pet_attachable_decor_ids.contains(&record.id));
                value
            }
            None => Value::Null,
        }
    };
    let result = allocate_lua_value_from_json(state, &value);
    state.push(result);
    Ok(1)
}
