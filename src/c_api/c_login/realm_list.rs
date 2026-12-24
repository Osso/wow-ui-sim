//! `C_RealmList` of the Classic Glue clients, over the login state's realm-list
//! availability. The simulator has one realm.

use crate::c_api::c_character_creation::classic_glue::{self, EventArg};
use crate::c_api::c_login::character_roster::character_count;
use crate::c_api::ensure_namespace;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
    table_set_static,
};
use crate::lua_api::state_types::DEFAULT_REALM_NAME;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

const REALM_ADDRESS: f64 = 1.0;
const CATEGORY_ID: f64 = 1.0;
/// Shown only on a second category tab, which one realm never has.
const CATEGORY_NAME: &str = "Simulator";
/// INFERRED: the simulator has no population; the vendor list needs a state
/// other than `OFFLINE` to enable Okay, and shows this one for unknown values.
const POPULATION_STATE: &str = "MEDIUM";

const MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("RequestChangeRealmList", request_change_realm_list),
    ("ClearRealmList", clear_realm_list),
    ("ConnectToRealm", connect_to_realm),
    ("GetAvailableCategories", get_available_categories),
    ("GetCategoryInfo", get_category_info),
    ("GetRealmsInCategory", get_realms_in_category),
    ("GetRealmInfo", get_realm_info),
    ("IsRealmListComplete", is_realm_list_complete),
    ("IsSeasonHardcore", is_season_hardcore),
];

/// Publish the members on Glue and remove them in the world.
pub(super) fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    let namespace = match LuaApiMut::get_global_val(state, "C_RealmList") {
        Val::Table(namespace) => namespace,
        _ if is_glue => ensure_namespace(state, "C_RealmList")?,
        _ => return Ok(()),
    };
    for &(name, function) in MEMBERS {
        if is_glue {
            table_set_rust_fn_static(state, namespace, name, function)?;
        } else {
            table_set_static(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}

/// `LOGIN_STATE_CHANGED` moves GlueParent to or from the realm list screen.
fn publish_availability(state: &mut LuaState, available: bool) -> LuaResult<()> {
    borrow_state_mut(state)?.glue_login.realm_list_available = available;
    classic_glue::defer(state, "LOGIN_STATE_CHANGED", Vec::<EventArg>::new())
}

/// Asynchronous and without return values (INFERRED). Native sends
/// `LOGIN_STATE_CHANGED` when the list is ready and `REALM_LIST_UPDATED` on a
/// refresh (VERIFIED Mists); their order after this call is UNKNOWN.
fn request_change_realm_list(state: &mut LuaState) -> LuaResult<u32> {
    publish_availability(state, true)?;
    classic_glue::defer(state, "REALM_LIST_UPDATED", Vec::new())?;
    Ok(0)
}

fn clear_realm_list(state: &mut LuaState) -> LuaResult<u32> {
    publish_availability(state, false)?;
    Ok(0)
}

fn names_realm(state: &LuaState, index: usize, id: f64) -> bool {
    matches!(stack_val(state, index), Val::Num(value) if value == id)
}

fn connect_to_realm(state: &mut LuaState) -> LuaResult<u32> {
    if names_realm(state, 1, REALM_ADDRESS) {
        publish_availability(state, false)?;
    }
    Ok(0)
}

/// Push a new array that holds `value` when `present`.
fn push_list(state: &mut LuaState, present: bool, value: f64) {
    let list = state.gc.alloc_table(Table::new());
    state.push(Val::Table(list));
    if present {
        table_set_num(state, list, 1.0, Val::Num(value));
    }
}

fn get_available_categories(state: &mut LuaState) -> LuaResult<u32> {
    push_list(state, true, CATEGORY_ID);
    Ok(1)
}

fn get_realms_in_category(state: &mut LuaState) -> LuaResult<u32> {
    let known = names_realm(state, 1, CATEGORY_ID);
    push_list(state, known, REALM_ADDRESS);
    Ok(1)
}

/// Returns name, tournament and invalid-locale flags.
fn get_category_info(state: &mut LuaState) -> LuaResult<u32> {
    if !names_realm(state, 1, CATEGORY_ID) {
        return Ok(0);
    }
    let name = create_string(state, CATEGORY_NAME);
    state.push(name);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    Ok(3)
}

/// A normal realm without a season or a version of its own.
fn get_realm_info(state: &mut LuaState) -> LuaResult<u32> {
    if !names_realm(state, 1, REALM_ADDRESS) {
        return Ok(0);
    }
    let characters = character_count(&*borrow_state(state)?);
    let name = create_string(state, DEFAULT_REALM_NAME);
    let population = create_string(state, POPULATION_STATE);
    let info = create_table(state);
    for (key, value) in [
        ("name", name),
        ("isPvP", Val::Bool(false)),
        ("isRP", Val::Bool(false)),
        ("numCharacters", Val::Num(characters as f64)),
        ("populationState", population),
        ("versionMismatch", Val::Bool(false)),
    ] {
        table_set(state, info, key, value);
    }
    state.push(info);
    Ok(1)
}

/// The one-entry list is the whole list.
fn is_realm_list_complete(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// The realm has no season, so no season is a hardcore one here.
fn is_season_hardcore(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
