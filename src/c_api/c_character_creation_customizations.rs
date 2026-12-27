//! R79 publisher for host-supplied or DB2-backed customization records.
pub(crate) mod barber;
mod catalog;
mod creation;
mod memory;
mod rules;
mod selection;
mod validation;

pub use memory::ChoiceMemory;
pub use rules::Selection;
use rules::{Character, Rules};

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string_bytes, create_table, table_set, table_set_static,
};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

/// Already-published host values. Their native conversions/shapes are UNKNOWN.
#[derive(Clone, Debug)]
pub enum PublishedValue {
    Nil,
    Number(f64),
    Text(Vec<u8>),
    Boolean(bool),
    Object(Vec<(String, PublishedValue)>),
    Array(Vec<PublishedValue>),
}
#[derive(Clone, Debug, Default)]
pub struct Icon {
    pub id: u32,
    pub resolved: Option<Vec<u8>>,
}
#[derive(Clone, Debug)]
pub struct Category {
    /// Host-supplied stored finalizer key, not the published sequential position.
    pub stored_order_key: i64,
    pub fields: Vec<(String, PublishedValue)>,
    pub icon: Icon,
    pub selected_icon: Icon,
    /// R83d: every published category carries an explicit signed32 numeric zoom.
    pub camera_zoom_level: i32,
    pub camera_distance_offset: Option<f64>,
    pub options: Vec<OptionRecord>,
}
impl Category {
    /// INFERRED host convenience (#690/#701), not a native no-data claim.
    /// No collector or default test selects this zero fallback implicitly.
    pub fn with_inferred_zero_zoom() -> Self {
        Self::new(0)
    }

    /// Construct a host record with an explicitly supplied camera zoom.
    pub fn new(camera_zoom_level: i32) -> Self {
        Self {
            stored_order_key: 0,
            fields: Vec::new(),
            icon: Icon::default(),
            selected_icon: Icon::default(),
            camera_zoom_level,
            camera_distance_offset: None,
            options: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct OptionRecord {
    /// Host-supplied stored finalizer key, not the published sequential position.
    pub stored_order_key: i64,
    pub fields: Vec<(String, PublishedValue)>,
    pub choices: Vec<Choice>,
}
#[derive(Clone, Debug, Default)]
pub struct Choice {
    pub fields: Vec<(String, PublishedValue)>,
}

impl Choice {
    fn id(&self) -> Option<i32> {
        id_field(&self.fields)
    }

    fn is_new(&self) -> bool {
        let is_new = |(key, value): &(String, PublishedValue)| {
            key == "isNew" && matches!(value, PublishedValue::Boolean(true))
        };
        self.fields.iter().any(is_new)
    }
}

fn id_field(fields: &[(String, PublishedValue)]) -> Option<i32> {
    fields.iter().find_map(|(key, value)| match value {
        PublishedValue::Number(id) if key == "id" => Some(*id as i32),
        _ => None,
    })
}

pub(crate) fn install(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let namespace = super::ensure_namespace(state, "C_CharacterCreation")?;
    table_set_rust_fn_static(state, namespace, "GetAvailableCustomizations", publish)?;
    for &(name, function) in creation::MEMBERS {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

// VERIFIED publication order (#275). Lua hash iteration order is not asserted.
const CATEGORY_FIELDS: &[&str] = &[
    "id",
    "orderIndex",
    "name",
    "icon",
    "selectedIcon",
    "undressModel",
    "subcategory",
    "cameraZoomLevel",
    "cameraDistanceOffset",
    "spellShapeshiftFormID",
    "chrModelID",
    "options",
    "hasNewChoices",
    "needsNativeFormCategory",
];
const OPTION_FIELDS: &[&str] = &[
    "id",
    "name",
    "orderIndex",
    "optionType",
    "choices",
    "currentChoiceIndex",
    "hasNewChoices",
    "isSound",
];
const CHOICE_FIELDS: &[&str] = &[
    "id",
    "name",
    "ineligibleChoice",
    "isNew",
    "swatchColor1",
    "swatchColor2",
    "soundKit",
    "isLocked",
    "lockedText",
];

fn publish(state: &mut LuaState) -> LuaResult<u32> {
    let records = select_customization_records(state)?;
    push_categories(state, records)
}

fn push_categories(state: &mut LuaState, mut records: Vec<Category>) -> LuaResult<u32> {
    finalize(&mut records);
    push_sequence(state, &records, push_category);
    Ok(1)
}

/// Marks the matching choices that are new now. They stay new until `SaveSeenChoices`.
fn mark_seen(state: &mut LuaState, matches: impl Fn(i32, i32) -> bool) -> LuaResult<u32> {
    let supplied = borrow_state(state)?.character_customizations.clone();
    let new = match supplied {
        Some(records) => new_supplied_choices(&without_seen_novelty(state, records)?),
        None => catalog::new_choices(&*borrow_state(state)?),
    };
    let marked = new
        .into_iter()
        .filter(|&(option, choice)| matches(option, choice));
    let choices = marked.map(|(_, choice)| choice);
    let mut sim = borrow_state_mut(state)?;
    sim.barber_shop.marked_choices.extend(choices);
    Ok(0)
}

fn new_supplied_choices(records: &[Category]) -> Vec<(i32, i32)> {
    let options = records.iter().flat_map(|category| &category.options);
    let mut new = Vec::new();
    for option in options {
        let offered = option.choices.iter().filter(|choice| choice.is_new());
        let option = id_field(&option.fields).unwrap_or_default();
        new.extend(offered.filter_map(|choice| Some((option, choice.id()?))));
    }
    new
}

fn choices_of(records: &mut [Category]) -> impl Iterator<Item = &mut Choice> {
    let options = records
        .iter_mut()
        .flat_map(|category| &mut category.options);
    options.flat_map(|option| &mut option.choices)
}

fn select_customization_records(state: &mut LuaState) -> LuaResult<Vec<Category>> {
    let supplied = borrow_state(state)?.character_customizations.clone();
    match supplied {
        Some(records) => without_seen_novelty(state, records),
        None => client_catalog(state),
    }
}

fn without_seen_novelty(state: &LuaState, mut records: Vec<Category>) -> LuaResult<Vec<Category>> {
    let sim = borrow_state(state)?;
    let seen = &sim.barber_shop.seen_choices;
    for choice in choices_of(&mut records) {
        if choice.id().is_some_and(|id| seen.contains(&id)) {
            choice.fields.retain(|(key, _)| key != "isNew");
            choice
                .fields
                .push(("isNew".into(), PublishedValue::Boolean(false)));
        }
    }
    Ok(records)
}

fn client_catalog(state: &mut LuaState) -> LuaResult<Vec<Category>> {
    let Some(character) = creation_character(state)? else {
        return Ok(Vec::new());
    };
    let selection = selection::stored(state, character)?;
    catalog_records(state, character, &selection)
}

fn creation_character(state: &mut LuaState) -> LuaResult<Option<Character>> {
    let race = super::c_character_creation::read_creation_race_id(state)?;
    let sim = borrow_state(state)?;
    Ok(race.map(|race| Character {
        race,
        sex: sim.character_create_selected_sex,
        class: sim.character_create_selected_class_id,
    }))
}

fn catalog_records(
    state: &LuaState,
    character: Character,
    selection: &Selection,
) -> LuaResult<Vec<Category>> {
    let sim = borrow_state(state)?;
    Ok(catalog::categories(&Rules {
        sim: &sim,
        character,
        selection,
    }))
}

// VERIFIED R79b/R79c (#305/#314/#319): sort stored keys, then assign 1-based
// positions independently per list. Choice order and collector rules are unknown.
fn finalize(records: &mut [Category]) {
    sort_stored_keys(records, |record| record.stored_order_key);
    for (index, category) in records.iter_mut().enumerate() {
        set_position(&mut category.fields, index + 1);
        sort_stored_keys(&mut category.options, |record| record.stored_order_key);
        for (index, option) in category.options.iter_mut().enumerate() {
            set_position(&mut option.fields, index + 1);
        }
    }
}

fn sort_stored_keys<T>(records: &mut [T], key: impl Fn(&T) -> i64) {
    if records.len() <= 32 {
        records.sort_by_key(key);
    } else {
        // No secondary key or native tie-order/depth-limit algorithm claim.
        records.sort_unstable_by_key(key);
    }
}

fn set_position(fields: &mut Vec<(String, PublishedValue)>, position: usize) {
    fields.retain(|(key, _)| key != "orderIndex");
    fields.push(("orderIndex".into(), PublishedValue::Number(position as f64)));
}

// All builders leave exactly one rooted value on the stack. Parents stay rooted
// while children and string keys allocate; children are popped only after attach.
fn push_table(state: &mut LuaState) -> Val {
    let table = create_table(state);
    state.push(table);
    table
}

fn push_sequence<T>(state: &mut LuaState, rows: &[T], push: fn(&mut LuaState, &T) -> Val) -> Val {
    let table = push_table(state);
    for (index, row) in rows.iter().enumerate() {
        let child = push(state, row);
        set_table_array(state, table, (index + 1) as i64, child);
        state.pop();
    }
    table
}

fn push_value(state: &mut LuaState, input: &PublishedValue) -> Val {
    let value = match input {
        PublishedValue::Nil => Val::Nil,
        PublishedValue::Number(number) => Val::Num(*number),
        PublishedValue::Boolean(value) => Val::Bool(*value),
        PublishedValue::Text(bytes) => create_string_bytes(state, bytes),
        PublishedValue::Array(values) => return push_sequence(state, values, push_value),
        PublishedValue::Object(fields) => {
            let table = push_table(state);
            for (key, value) in fields {
                let value = push_value(state, value);
                table_set(state, table, key, value);
                state.pop();
            }
            return table;
        }
    };
    state.push(value);
    value
}

fn push_field(state: &mut LuaState, fields: &[(String, PublishedValue)], key: &str) -> Val {
    let value = fields
        .iter()
        .find(|(field, _)| field == key)
        .map(|(_, value)| value);
    push_value(state, value.unwrap_or(&PublishedValue::Nil))
}

fn push_icon(state: &mut LuaState, icon: &Icon) -> Val {
    let value = if icon.id == 0 {
        Val::Nil
    } else {
        create_string_bytes(state, icon.resolved.as_deref().unwrap_or(b""))
    };
    state.push(value);
    value
}

fn push_category(state: &mut LuaState, record: &Category) -> Val {
    let table = push_table(state);
    for &key in CATEGORY_FIELDS {
        let value = match key {
            "icon" => push_icon(state, &record.icon),
            "selectedIcon" => push_icon(state, &record.selected_icon),
            "cameraZoomLevel" => {
                let value = Val::Num(f64::from(record.camera_zoom_level));
                state.push(value);
                value
            }
            "cameraDistanceOffset" => {
                let value = record.camera_distance_offset.map_or(Val::Nil, Val::Num);
                state.push(value);
                value
            }
            "options" => push_sequence(state, &record.options, push_option),
            _ => push_field(state, &record.fields, key),
        };
        table_set_static(state, table, key, value);
        state.pop();
    }
    table
}

fn push_option(state: &mut LuaState, record: &OptionRecord) -> Val {
    let table = push_table(state);
    for &key in OPTION_FIELDS {
        let value = if key == "choices" {
            push_sequence(state, &record.choices, push_choice)
        } else {
            push_field(state, &record.fields, key)
        };
        table_set_static(state, table, key, value);
        state.pop();
    }
    table
}

fn push_choice(state: &mut LuaState, record: &Choice) -> Val {
    let table = push_table(state);
    for &key in CHOICE_FIELDS {
        let value = push_field(state, &record.fields, key);
        table_set_static(state, table, key, value);
        state.pop();
    }
    table
}
