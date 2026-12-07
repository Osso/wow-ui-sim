//! INFERRED placed-decor list transitions; native server timing is unknown.
use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};
use serde_json::{Value, json};

// PlayerHousingConstantsDocumentation.lua:20–32; HousingExpertModeUIDocumentation.lua:246–257.
const EXPERT_MODE: i32 = 2;
const TARGET_NONE: f64 = 0.0;
const TARGET_DECOR: f64 = 1.0;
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
        // Preserve the existing simulator scenario; these are not native catalog records.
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
    fn find(&self, guid: &str) -> Option<&PlacedDecor> {
        self.records.iter().find(|record| record.guid == guid)
    }
}

// Retail HousingDecorUIDocumentation.lua:56–65,141–155,173–181,203–230,
// 262–271,301–310,335–345,362–386.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingDecor")?;
    for (name, function) in [
        ("GetAllPlacedDecor", placed_list as rilua::RustFn),
        ("GetDecorInstanceInfoForGUID", instance_info),
        ("GetHoveredDecorInfo", hovered_info),
        ("GetNumDecorPlaced", placed_count),
        ("GetSelectedDecorInfo", selected_info),
        ("IsDecorSelected", is_selected),
        ("IsHoveringDecor", is_hovered),
        ("SetPlacedDecorEntrySelected", select_entry),
        ("SetPlacedDecorEntryHovered", hover_entry),
        ("RemovePlacedDecorEntry", remove_entry),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    super::preview::register(state, ns)
}

fn placed_list(state: &mut LuaState) -> LuaResult<u32> {
    let rows: Vec<Value> = borrow_state(state)?
        .housing
        .placed_decor
        .records
        .iter()
        .map(|record| json!({"decorGUID":record.guid, "name":record.name}))
        .collect();
    let value = allocate_lua_value_from_json(state, &Value::Array(rows));
    state.push(value);
    Ok(1)
}

fn placed_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.housing.placed_decor.records.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn push_info(state: &mut LuaState, guid: Option<String>) -> LuaResult<u32> {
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

fn instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    push_info(state, Some(guid))
}

fn selected_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.housing.placed_decor.selected.clone();
    push_info(state, guid)
}

fn hovered_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.housing.placed_decor.hovered.clone();
    push_info(state, guid)
}

fn is_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.housing.placed_decor.selected.is_some();
    state.push(Val::Bool(selected));
    Ok(1)
}

fn is_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?.housing.placed_decor.hovered.is_some();
    state.push(Val::Bool(hovered));
    Ok(1)
}

#[derive(Clone, Copy)]
enum Target {
    Selected,
    Hovered,
}

impl Target {
    fn slot(self, model: &mut PlacedDecorState) -> &mut Option<String> {
        match self {
            Self::Selected => &mut model.selected,
            Self::Hovered => &mut model.hovered,
        }
    }

    fn event(self) -> &'static str {
        match self {
            Self::Selected => "HOUSING_EXPERT_MODE_SELECTED_TARGET_CHANGED",
            Self::Hovered => "HOUSING_EXPERT_MODE_HOVERED_TARGET_CHANGED",
        }
    }
}

fn select_entry(state: &mut LuaState) -> LuaResult<u32> {
    update_target(state, Target::Selected)
}

fn hover_entry(state: &mut LuaState) -> LuaResult<u32> {
    update_target(state, Target::Hovered)
}

fn update_target(state: &mut LuaState, target: Target) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let model = &mut sim.housing.placed_decor;
        if enabled && model.find(&guid).is_none() {
            return Ok(0);
        }
        set_target(target.slot(model), guid, enabled)
    };
    if changed {
        publish_target(state, target, enabled)?;
    }
    Ok(0)
}

fn set_target(slot: &mut Option<String>, guid: String, enabled: bool) -> bool {
    if slot.as_ref() == Some(&guid) {
        if enabled {
            return false;
        }
        *slot = None;
        return true;
    }
    if enabled {
        *slot = Some(guid);
        return true;
    }
    false
}

fn publish_target(state: &mut LuaState, target: Target, enabled: bool) -> LuaResult<()> {
    if borrow_state(state)?.housing.active_house_editor_mode != EXPERT_MODE {
        return Ok(());
    }
    let target_type = if enabled { TARGET_DECOR } else { TARGET_NONE };
    dispatch_event_now(
        state,
        target.event(),
        &[Val::Bool(enabled), Val::Num(target_type)],
    )
}

fn remove_entry(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let Some((selected, hovered)) = remove_record(state, &guid)? else {
        return Ok(0);
    };
    if selected {
        publish_target(state, Target::Selected, false)?;
    }
    if hovered {
        publish_target(state, Target::Hovered, false)?;
    }
    let guid = create_string(state, &guid);
    dispatch_event_now(state, "HOUSING_DECOR_REMOVED", &[guid])?;
    Ok(0)
}

fn remove_record(state: &mut LuaState, guid: &str) -> LuaResult<Option<(bool, bool)>> {
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.housing.placed_decor;
    let removable = model
        .find(guid)
        .is_some_and(|record| record.can_be_removed && !record.is_locked);
    if !removable {
        return Ok(None);
    }
    model.records.retain(|record| record.guid != guid);
    let selected = set_target(&mut model.selected, guid.to_owned(), false);
    let hovered = set_target(&mut model.hovered, guid.to_owned(), false);
    Ok(Some((selected, hovered)))
}
