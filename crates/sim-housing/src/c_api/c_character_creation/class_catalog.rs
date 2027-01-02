//! ChrClasses fields consumed by the original Glue character creation screens.

use std::collections::HashMap;
use std::sync::OnceLock;

use rilua::{LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_fields, table_set_num,
    table_set_static,
};
use crate::lua_bridge::FromStack;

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
    const DATA: &str = include_str!(
        "../../../../../data/blizzard/character-creation/retail-12.1.5.70688-classes.json"
    );
    #[cfg(feature = "client-ptr")]
    const DATA: &str = include_str!(
        "../../../../../data/blizzard/character-creation/ptr-12.1.7.70493-classes.json"
    );
    #[cfg(feature = "client-wowforever")]
    const DATA: &str = include_str!(
        "../../../../../data/blizzard/character-creation/wowforever-1.60.1.71619-classes.json"
    );
    &CATALOG
        .get_or_init(|| serde_json::from_str(DATA).expect("valid character creation class catalog"))
        .classes
}

/// INFERRED: the offline account can create every class.
const OFFERED_CLASS_IDS: std::ops::RangeInclusive<i64> = 1..=13;

fn offered_classes() -> impl Iterator<Item = (i64, &'static ClassInfo)> {
    OFFERED_CLASS_IDS.filter_map(|id| Some((id, catalog().get(&id)?)))
}

/// The offered class that `SetSelectedClass` takes for `requested`.
pub(super) fn selectable_class(requested: Val) -> Option<i64> {
    offered_classes()
        .map(|(id, _)| id)
        .find(|id| requested == Val::Num(*id as f64))
}

pub(super) fn publish_available_classes(state: &mut LuaState) -> LuaResult<u32> {
    let sex = borrow_state(state)?.character_create_selected_sex;
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        unreachable!()
    };
    for (index, (id, data)) in offered_classes().enumerate() {
        let row = publish_class_button(state, id, data, sex);
        table_set_num(state, list_ref, (index + 1) as f64, row);
    }
    state.push(list);
    Ok(1)
}

/// The ID of the class with this file name, 0 without one. INFERRED from `GetRaceIDFromName`: the
/// case of ASCII letters does not count.
pub(super) fn publish_class_id_from_name(state: &mut LuaState) -> LuaResult<u32> {
    let wanted = String::from_stack(state, 1)?;
    let classes = catalog().iter();
    let found = classes
        .filter(|(_, class)| class.file_name.eq_ignore_ascii_case(&wanted))
        .map(|(&id, _)| id)
        .min();
    state.push(Val::Num(found.unwrap_or(0) as f64));
    Ok(1)
}

fn publish_class_button(state: &mut LuaState, id: i64, data: &ClassInfo, sex: i64) -> Val {
    let row = create_table(state);
    table_set_static(state, row, "classID", Val::Num(id as f64));
    table_set_static(state, row, "enabled", Val::Bool(true));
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
