use crate::loader::LoadError;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use std::collections::{HashMap, HashSet};
use std::io;

pub fn index_load_with_declarations(
    declarations: Vec<(String, Vec<String>)>,
) -> HashMap<String, Vec<String>> {
    let mut followers = HashMap::<String, Vec<String>>::new();
    for (follower, targets) in declarations {
        for target in targets {
            followers.entry(target).or_default().push(follower.clone());
        }
    }
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Ptr => {
            for names in followers.values_mut() {
                deduplicate_followers(names);
            }
        }
        crate::client_profile::ClientProfile::Retail
        | crate::client_profile::ClientProfile::WowForever => {}
        _ => {
            for names in followers.values_mut() {
                names.sort();
                names.dedup();
            }
        }
    }
    followers
}

fn deduplicate_followers(names: &mut Vec<String>) {
    let mut seen = HashSet::new();
    names.retain(|name| seen.insert(name.clone()));
}

pub fn is_addon_loaded_by_name(state: &LuaState, addon_name: &str) -> bool {
    borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.addons
                .iter()
                .find(|addon| addon.folder_name == addon_name)
                .map(|addon| addon.is_loaded_in_environment(addon.use_secure_env))
        })
        .unwrap_or(false)
}

pub fn is_addon_loading_by_name(state: &LuaState, addon_name: &str) -> bool {
    borrow_state(state)
        .map(|sim| sim.is_addon_loading(addon_name))
        .unwrap_or(false)
}

pub fn missing_runtime_addon_error(addon_name: &str) -> LoadError {
    if crate::loader::uses_verified_load_with_semantics() {
        return LoadError::Missing;
    }
    LoadError::Io(io::Error::new(
        io::ErrorKind::NotFound,
        format!("runtime addon not found: {addon_name}"),
    ))
}

pub fn disabled_dep_error(dependency: &str) -> LoadError {
    LoadError::DepDisabled(dependency.to_string())
}
