//! ChrClasses fields consumed by the original Glue character creation screens.

use std::collections::HashMap;
use std::sync::OnceLock;

use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_fields, table_get, table_set_num,
    table_set_static,
};

use super::catalog_row;

#[derive(Deserialize)]
struct ClassCatalog {
    classes: HashMap<i64, ClassInfo>,
}

#[derive(Deserialize)]
struct ClassInfo {
    name: String,
    male_name: String,
    female_name: String,
    file_name: String,
    description: String,
    role_info: String,
    disabled_string: String,
    main_kit: Option<i32>,
    ground_kit: Option<i32>,
    loop_wait_ms: u32,
}

impl ClassInfo {
    fn name(&self, sex: i64) -> &str {
        let (preferred, other) = match sex {
            0 => (&self.male_name, &self.female_name),
            1 => (&self.female_name, &self.male_name),
            _ => return &self.name,
        };
        [preferred, other, &self.name]
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or(&self.name)
    }
}

fn catalog() -> &'static HashMap<i64, ClassInfo> {
    static CATALOG: OnceLock<ClassCatalog> = OnceLock::new();
    #[cfg(feature = "client-retail")]
    const DATA: &str =
        include_str!("../../../data/character-creation/retail-12.1.5.70688-classes.json");
    #[cfg(feature = "client-ptr")]
    const DATA: &str =
        include_str!("../../../data/character-creation/ptr-12.1.7.70493-classes.json");
    #[cfg(feature = "client-wowforever")]
    const DATA: &str =
        include_str!("../../../data/character-creation/wowforever-1.60.1.70707-classes.json");
    &CATALOG
        .get_or_init(|| serde_json::from_str(DATA).expect("valid character creation class catalog"))
        .classes
}

pub(super) fn publish_available_classes(state: &mut LuaState) -> LuaResult<u32> {
    let sex = borrow_state(state)?.character_create_selected_sex;
    let roster = LuaApiMut::get_global_val(state, "__wow_character_create_classes");
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        unreachable!()
    };
    let mut index = 1;
    for source_index in 1.. {
        let fixture = catalog_row(state, roster, source_index);
        if fixture == Val::Nil {
            break;
        }
        let id = super::creation_catalog_id(state, fixture, "classID")?;
        if let Some(data) = catalog().get(&id) {
            let row = publish_class_button(state, fixture, data, sex);
            table_set_num(state, list_ref, f64::from(index), row);
            index += 1;
        }
    }
    state.push(list);
    Ok(1)
}

fn publish_class_button(state: &mut LuaState, fixture: Val, data: &ClassInfo, sex: i64) -> Val {
    let row = create_table(state);
    for key in ["classID", "enabled", "disabledReason", "earlyFactionChoice"] {
        let value = table_get(state, fixture, key);
        table_set_static(state, row, key, value);
    }
    for (key, text) in [
        ("name", data.name(sex)),
        ("fileName", &data.file_name),
        ("description", &data.description),
        ("roleInfo", &data.role_info),
        ("disabledString", &data.disabled_string),
    ] {
        let value = create_string(state, text);
        table_set_static(state, row, key, value);
    }
    row
}

pub(super) fn publish_selected_class(state: &mut LuaState) -> LuaResult<u32> {
    let (id, sex) = {
        let sim = borrow_state(state)?;
        (
            sim.character_create_selected_class_id,
            sim.character_create_selected_sex,
        )
    };
    // VERIFIED: a native miss publishes no class table. The Lua result count is unknown.
    let Some(data) = catalog().get(&id) else {
        return Ok(0);
    };
    let row = publish_class_selection(state, id, sex, data);
    state.push(row);
    Ok(1)
}

fn publish_class_selection(state: &mut LuaState, id: i64, sex: i64, data: &ClassInfo) -> Val {
    let name = create_string(state, data.name(sex));
    let file_name = create_string(state, &data.file_name);
    create_table_with_fields(
        state,
        &[
            ("classID", Val::Num(id as f64)),
            ("name", name),
            ("fileName", file_name),
            ("spellVisualKitID", optional_kit(data.main_kit)),
            ("groundSpellVisualKitID", optional_kit(data.ground_kit)),
            (
                "animLoopWaitTimeSeconds",
                Val::Num(f64::from(data.loop_wait_ms) / 1000.0),
            ),
        ],
    )
}

fn optional_kit(kit: Option<i32>) -> Val {
    kit.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}
