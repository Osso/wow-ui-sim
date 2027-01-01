//! Race, class and sex selection. Each shape is the one its Classic consumer
//! reads (`CharacterCreate_Shared.lua` and the per-expansion `CharacterCreate.lua`).

use super::catalog::{self, CLASSES, RACES, RaceRow};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_set_num, table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(super) const MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("GetAvailableRaces", get_available_races),
    ("GetRaceDataByID", get_race_data_by_id),
    ("GetAvailableClasses", get_available_classes),
    ("GetSelectedRace", get_selected_race),
    ("SetSelectedRace", set_selected_race),
    ("GetSelectedClass", get_selected_class),
    ("SetSelectedClass", set_selected_class),
    ("GetSelectedSex", get_selected_sex),
    ("SetSelectedSex", set_selected_sex),
    ("GetFactionForRace", get_faction_for_race),
    ("GetNameForRace", get_name_for_race),
    ("GetRaceIDFromName", get_race_id_from_name),
    ("IsRaceClassValid", is_race_class_valid),
    ("ResetCharCustomize", reset_char_customize),
];

/// `(localized name, internal name)`; the vendor color tables key neutral races
/// as "Player".
fn faction_of(race: &RaceRow) -> (&'static str, &'static str) {
    match race.alliance {
        0 => ("Alliance", "Alliance"),
        1 => ("Horde", "Horde"),
        _ => ("Neutral", "Player"),
    }
}

fn set_string(state: &mut LuaState, table: GcRef<Table>, key: &'static str, text: &str) {
    let value = create_string(state, text);
    table_set_static(state, Val::Table(table), key, value);
}

fn push_list(state: &mut LuaState) -> GcRef<Table> {
    let list = state.gc.alloc_table(Table::new());
    state.push(Val::Table(list));
    list
}

fn append_entry(state: &mut LuaState, list: GcRef<Table>, index: usize) -> GcRef<Table> {
    let entry = state.gc.alloc_table(Table::new());
    table_set_num(state, list, (index + 1) as f64, Val::Table(entry));
    entry
}

fn race_entry(state: &mut LuaState, entry: GcRef<Table>, race: &RaceRow, female: bool) {
    let name = if female { race.name_female } else { race.name };
    set_string(state, entry, "name", name);
    set_string(state, entry, "fileName", race.file);
    set_string(state, entry, "factionInternalName", faction_of(race).1);
    let id = Val::Num(f64::from(race.id));
    table_set_static(state, Val::Table(entry), "raceID", id);
    table_set_static(state, Val::Table(entry), "enabled", Val::Bool(true));
    let neutral = Val::Bool(race.alliance > 1);
    table_set_static(state, Val::Table(entry), "isNeutralRace", neutral);
}

fn get_available_races(state: &mut LuaState) -> LuaResult<u32> {
    let female = borrow_state(state)?.classic_creation.female;
    let list = push_list(state);
    for (index, race) in RACES.iter().enumerate() {
        let entry = append_entry(state, list, index);
        race_entry(state, entry, race, female);
    }
    Ok(1)
}

/// The same fields as in the race list; no Classic race is an allied race.
fn get_race_data_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(race) = argument_race(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let female = borrow_state(state)?.classic_creation.female;
    let entry = push_list(state);
    race_entry(state, entry, race, female);
    Ok(1)
}

fn class_entry(state: &mut LuaState, entry: GcRef<Table>, class: &catalog::ClassRow) {
    let id = Val::Num(f64::from(class.id));
    table_set_static(state, Val::Table(entry), "classID", id);
    set_string(state, entry, "fileName", class.file);
    set_string(state, entry, "name", class.name);
}

/// Every class of the client, enabled when the selected race allows it.
fn get_available_classes(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.classic_creation.race_row().classes;
    let list = push_list(state);
    for (index, class) in CLASSES.iter().enumerate() {
        let entry = append_entry(state, list, index);
        class_entry(state, entry, class);
        let enabled = Val::Bool(allowed.contains(&class.id));
        table_set_static(state, Val::Table(entry), "enabled", enabled);
    }
    Ok(1)
}

fn get_selected_class(state: &mut LuaState) -> LuaResult<u32> {
    let class = borrow_state(state)?.classic_creation.class_row();
    let entry = push_list(state);
    class_entry(state, entry, class);
    Ok(1)
}

fn get_selected_race(state: &mut LuaState) -> LuaResult<u32> {
    let race = borrow_state(state)?.classic_creation.race;
    state.push(Val::Num(f64::from(race)));
    Ok(1)
}

fn set_selected_race(state: &mut LuaState) -> LuaResult<u32> {
    let race = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.classic_creation.select_race(race);
    Ok(0)
}

fn set_selected_class(state: &mut LuaState) -> LuaResult<u32> {
    let class = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .classic_creation
        .select_class(class);
    Ok(0)
}

/// `Enum.UnitSex`: 0 male, 1 female.
fn get_selected_sex(state: &mut LuaState) -> LuaResult<u32> {
    let female = borrow_state(state)?.classic_creation.female;
    state.push(Val::Num(f64::from(u8::from(female))));
    Ok(1)
}

fn set_selected_sex(state: &mut LuaState) -> LuaResult<u32> {
    let sex = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .classic_creation
        .select_sex(sex == 1);
    Ok(0)
}

fn argument_race(state: &mut LuaState) -> LuaResult<Option<&'static RaceRow>> {
    Ok(catalog::race(u32::from_stack(state, 1)?))
}

fn push_strings(state: &mut LuaState, first: &str, second: &str) -> u32 {
    let first = create_string(state, first);
    state.push(first);
    let second = create_string(state, second);
    state.push(second);
    2
}

fn get_faction_for_race(state: &mut LuaState) -> LuaResult<u32> {
    let Some(race) = argument_race(state)? else {
        return Ok(0);
    };
    let (localized, internal) = faction_of(race);
    Ok(push_strings(state, localized, internal))
}

fn get_name_for_race(state: &mut LuaState) -> LuaResult<u32> {
    let Some(race) = argument_race(state)? else {
        return Ok(0);
    };
    Ok(push_strings(state, race.name, race.file))
}

fn get_race_id_from_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let Some(race) = catalog::race_by_name(&name) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(race.id)));
    Ok(1)
}

fn is_race_class_valid(state: &mut LuaState) -> LuaResult<u32> {
    let class = stack_val(state, 2);
    let valid = argument_race(state)?.is_some_and(|race| {
        race.classes
            .iter()
            .any(|&id| class == Val::Num(f64::from(id)))
    });
    state.push(Val::Bool(valid));
    Ok(1)
}

fn reset_char_customize(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.classic_creation.reset();
    sim.character_create_viewing_altered_form = false;
    Ok(0)
}
