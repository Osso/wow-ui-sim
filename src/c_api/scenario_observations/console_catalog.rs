//! Supplied console collection metadata. This catalog does not execute scripts.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, read_input, register_methods,
    set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ConsoleCatalog {
    collections: BTreeMap<u32, Collection>,
    scripts: BTreeMap<u32, Script>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Script {
    name: String,
    #[serde(default)]
    help: String,
    script: String,
    #[serde(default)]
    params: String,
    #[serde(default)]
    is_lua_script: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Collection {
    name: String,
    tag: Option<String>,
    elements: Vec<Element>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Element {
    collection_id: Option<u32>,
    console_script_id: Option<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog: ConsoleCatalog = read_input(state)?;
    let mut tags = BTreeSet::new();
    for row in catalog.collections.values() {
        if let Some(tag) = &row.tag {
            if !tags.insert(tag) {
                return Err(runtime_error("duplicate console collection tag"));
            }
        }
    }
    borrow_state_mut(state)?
        .scenario_observations
        .console_catalog = catalog;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ConsoleScriptCollectionDocumentation.lua:11,26,41.
    register_methods(
        state,
        "C_ConsoleScriptCollection",
        &[
            ("GetCollectionDataByID", collection_by_id),
            ("GetCollectionDataByTag", collection_by_tag),
            ("GetElements", collection_elements),
            ("GetScriptData", script_data),
        ],
    )
}

fn collection_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .get(&id)
        .map(|row| row.name.clone());
    push_collection(state, name.map(|name| (id, name)))
}

/// INFERRED: nil for an unknown script, as for an unknown collection.
fn script_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let script = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .scripts
        .get(&id)
        .cloned();
    let value = match script {
        Some(script) => {
            let fields = [
                ("ID", Val::Num(f64::from(id))),
                ("name", create_string(state, &script.name)),
                ("help", create_string(state, &script.help)),
                ("script", create_string(state, &script.script)),
                ("params", create_string(state, &script.params)),
                ("isLuaScript", Val::Bool(script.is_lua_script)),
            ];
            create_table_with_fields(state, &fields)
        }
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn collection_by_tag(state: &mut LuaState) -> LuaResult<u32> {
    let tag = String::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .iter()
        .find(|(_, row)| row.tag.as_deref() == Some(tag.as_str()))
        .map(|(&id, row)| (id, row.name.clone()));
    push_collection(state, row)
}

fn push_collection(state: &mut LuaState, row: Option<(u32, String)>) -> LuaResult<u32> {
    let value = match row {
        Some((id, name)) => {
            let name = create_string(state, &name);
            create_table_with_fields(state, &[("ID", Val::Num(f64::from(id))), ("name", name)])
        }
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn collection_elements(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .get(&id)
        .map(|row| row.elements.clone())
        .unwrap_or_default();
    let result = create_table(state);
    for (index, row) in rows.into_iter().enumerate() {
        let value = create_table_with_fields(
            state,
            &[
                ("collectionID", optional_id(row.collection_id)),
                ("consoleScriptID", optional_id(row.console_script_id)),
            ],
        );
        set_table_array(state, result, index as i64 + 1, value);
    }
    state.push(result);
    Ok(1)
}

fn optional_id(id: Option<u32>) -> Val {
    id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}

#[cfg(test)]
#[test]
fn console_collection_catalog_shares_tag_and_id_lookup() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetConsoleCollectionCatalog('{"collections":{"1":{"name":"First Collection","tag":"first","elements":[{"collectionId":2},{"consoleScriptId":13}]},"2":{"name":"Second Collection","tag":"second","elements":[{"consoleScriptId":17}]}}}')
        local one,two = C_ConsoleScriptCollection.GetCollectionDataByID(1), C_ConsoleScriptCollection.GetCollectionDataByID(2)
        assert(one.ID == 1 and one.name == 'First Collection' and two.ID == 2 and two.name == 'Second Collection')
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first').ID == 1)
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('second').name == 'Second Collection')
        local a,b = C_ConsoleScriptCollection.GetElements(1), C_ConsoleScriptCollection.GetElements(2)
        assert(#a == 2 and a[1].collectionID == 2 and a[1].consoleScriptID == nil and a[2].consoleScriptID == 13)
        assert(#b == 1 and b[1].consoleScriptID == 17 and b[1].collectionID == nil)
        one.name = 'Changed'; a[2].consoleScriptID = 999
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first').name == 'First Collection')
        assert(C_ConsoleScriptCollection.GetElements(1)[2].consoleScriptID == 13)
        A_Admin.SetConsoleCollectionCatalog('{}')
        assert(C_ConsoleScriptCollection.GetCollectionDataByID(1) == nil)
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first') == nil)
        assert(#C_ConsoleScriptCollection.GetElements(1) == 0)
    "#).unwrap();
}
