//! Social / character-sheet probe globals.
//!
//! - `GetNumTitles()`           → `SimState.titles.len()`
//! - `GetTitleName(index)`      → `SimState.titles[index-1]` (nil out
//!   of range).
//! - `IsTitleKnown(index)`      → `1 ≤ index ≤ SimState.titles.len()`.
//! - `GetCurrentTitle()`        → `SimState.current_title` (-1 = none).
//! - `SetCurrentTitle(index)`   → updates `SimState.current_title` and
//!   fires `UNIT_NAME_UPDATE("player")` so the title pane refreshes.
//! - Class enumeration and localized names use the selected C API catalog.

use crate::c_api::class_catalog;
use crate::c_api::helpers::parse_numeric_string;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(feature = "client-wowforever")]
use crate::lua_api::methods::val_to_string;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table, table_set,
};
#[cfg(feature = "client-wowforever")]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::stack_val;
#[cfg(feature = "client-wowforever")]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn get_num_titles(state: &mut LuaState) -> LuaResult<u32> {
    let n = borrow_state(state)?.titles.len() as f64;
    state.push(Val::Num(n));
    Ok(1)
}

fn get_title_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let name = {
        let sim = borrow_state(state)?;
        usize::try_from(index.saturating_sub(1))
            .ok()
            .and_then(|idx| sim.titles.get(idx))
            .filter(|name| !name.is_empty())
            .cloned()
    };
    match name {
        Some(name) => {
            let val = create_string(state, &name);
            state.push(val);
            if cfg!(feature = "client-wrath") {
                // PaperDollFrame.lua:2608 passes every return to strtrim, whose second
                // argument is the set of letters to remove.
                return Ok(1);
            }
            state.push(Val::Bool(true));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Nil);
        }
    }
    Ok(2)
}

fn title_known(sim: &crate::lua_api::SimState, index: i32) -> bool {
    usize::try_from(index.saturating_sub(1))
        .ok()
        .and_then(|idx| sim.titles.get(idx))
        .is_some_and(|name| !name.is_empty())
}

fn is_title_known(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let known = {
        let sim = borrow_state(state)?;
        title_known(&sim, index)
    };
    // Wrath PaperDollFrame.lua:2605 compares the result with 0.
    state.push(if cfg!(feature = "client-wrath") {
        Val::Num(f64::from(u8::from(known)))
    } else {
        Val::Bool(known)
    });
    Ok(1)
}

fn get_current_title(state: &mut LuaState) -> LuaResult<u32> {
    let current = borrow_state(state)?.current_title;
    state.push(Val::Num(current as f64));
    Ok(1)
}

fn set_current_title(state: &mut LuaState) -> LuaResult<u32> {
    let requested = stack_i32(state, 1).unwrap_or(-1);
    {
        let mut sim = borrow_state_mut(state)?;
        let resolved = if title_known(&sim, requested) {
            requested
        } else {
            -1
        };
        sim.current_title = resolved;
    }
    let unit = create_string_static(state, "player");
    dispatch_event_now(state, "UNIT_NAME_UPDATE", &[unit])?;
    Ok(0)
}

fn get_num_classes(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(class_catalog::selected_ids().len() as f64));
    Ok(1)
}

fn class_index(state: &LuaState) -> Option<i32> {
    match stack_val(state, 1) {
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text)?;
            parse_numeric_string(text.data()).map(|number| number as i32)
        }
        _ => stack_i32(state, 1),
    }
}

/// `GetClassInfo(index)`: three values, or none after the last class. A value that is no number
/// is a usage error on Retail, PTR, Forever and Mists (clean-room 413, VERIFIED).
fn get_class_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = match class_index(state) {
        Some(index) => index,
        None if ACTIVE.is_examined_client() => {
            return Err(rilua::runtime_error("Usage: GetClassInfo(Index)"));
        }
        None => 1,
    };
    let Some((class_name, class_file, class_id)) = class_catalog::by_enumeration(index) else {
        return Ok(0);
    };
    let class_name = create_string_static(state, class_name);
    let class_file = create_string_static(state, class_file);
    state.push(class_name);
    state.push(class_file);
    state.push(Val::Num(class_id as f64));
    Ok(3)
}

fn localized_class_list(state: &mut LuaState) -> LuaResult<u32> {
    let classes = create_table(state);
    fill_class_names(state, classes);
    state.push(classes);
    Ok(1)
}

/// `FillLocalizedClassList(classTable, isFemale)` writes class token -> name and returns the table
/// (wowless `wow_classic*` data). The simulator is English, where `ChrClasses` has no separate
/// female names, so `isFemale` changes nothing.
#[cfg(not(modern_retail_api))]
fn fill_localized_class_list(state: &mut LuaState) -> LuaResult<u32> {
    let classes = stack_val(state, 1);
    if !matches!(classes, Val::Table(_)) {
        return Err(rilua::runtime_error(
            "bad argument #1 to 'FillLocalizedClassList' (table expected)",
        ));
    }
    fill_class_names(state, classes);
    state.push(classes);
    Ok(1)
}

fn fill_class_names(state: &mut LuaState, classes: Val) {
    for &id in class_catalog::selected_ids() {
        let (class_name, class_file, _) = crate::lua_api::game_data::class_info_by_index(id);
        let value = create_string_static(state, class_name);
        table_set(state, classes, class_file, value);
    }
}

/// `A_Admin.SetPlayerTitles(names)` (Forever only) replaces the host-supplied
/// known-title names backing `GetNumTitles`/`GetTitleName`/`IsTitleKnown`.
/// Index `i` (1-based) is `names[i-1]`. Every name must be a non-empty
/// valid-UTF-8 string; an empty or invalid-UTF-8 name raises an error and
/// leaves the previous titles unchanged. `current_title` resets to -1 (none).
/// Fires `KNOWN_TITLES_UPDATE("player")` (UnitDocumentation.lua:3642-3649
/// declares a non-nil `unitTarget`) and `UNIT_NAME_UPDATE("player")`.
#[cfg(feature = "client-wowforever")]
pub(crate) fn register_titles_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPlayerTitles", set_player_titles)
}

#[cfg(feature = "client-wowforever")]
fn set_player_titles(state: &mut LuaState) -> LuaResult<u32> {
    let names = read_title_names(state, stack_val(state, 1))?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.titles = names;
        sim.current_title = -1;
    }
    let unit = crate::lua_api::methods::create_string_static(state, "player");
    dispatch_event_now(state, "KNOWN_TITLES_UPDATE", &[unit])?;
    dispatch_event_now(state, "UNIT_NAME_UPDATE", &[unit])?;
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn read_title_names(state: &mut LuaState, value: Val) -> LuaResult<Vec<String>> {
    let Val::Table(array) = value else {
        return Err(runtime_error(
            "A_Admin.SetPlayerTitles: expected an array of title names",
        ));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    let mut names = Vec::with_capacity(length);
    for index in 1..=length {
        let entry = state
            .gc
            .tables
            .get(array)
            .map_or(Val::Nil, |table| table.get_int(index as i64));
        match entry {
            Val::Str(_) => names.push(read_title_name(state, entry)?),
            _ => {
                return Err(runtime_error("A_Admin.SetPlayerTitles: invalid title name"));
            }
        }
    }
    Ok(names)
}

#[cfg(feature = "client-wowforever")]
fn read_title_name(state: &mut LuaState, entry: Val) -> LuaResult<String> {
    let Some(name) = val_to_string(state, entry) else {
        return Err(runtime_error(
            "A_Admin.SetPlayerTitles: invalid UTF-8 title name",
        ));
    };
    if name.is_empty() {
        return Err(runtime_error("A_Admin.SetPlayerTitles: empty title name"));
    }
    Ok(name)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumTitles", get_num_titles)?;
    LuaApiMut::register_function(lua, "GetTitleName", get_title_name)?;
    LuaApiMut::register_function(lua, "IsTitleKnown", is_title_known)?;
    LuaApiMut::register_function(lua, "GetCurrentTitle", get_current_title)?;
    LuaApiMut::register_function(lua, "SetCurrentTitle", set_current_title)?;
    LuaApiMut::register_function(lua, "GetNumClasses", get_num_classes)?;
    LuaApiMut::register_function(lua, "GetClassInfo", get_class_info)?;
    LuaApiMut::register_function(lua, "LocalizedClassList", localized_class_list)?;
    #[cfg(not(modern_retail_api))]
    LuaApiMut::register_function(lua, "FillLocalizedClassList", fill_localized_class_list)?;
    Ok(())
}
