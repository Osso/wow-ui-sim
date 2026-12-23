//! `GetFileIDFromPath`. Contract: `docs/specs/file-id-from-path.md`.

use super::stdlib_arguments::usage_error;
use crate::lua_api::methods::{borrow_state_mut, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;

const USAGE: &str = "Usage: local fileID = GetFileIDFromPath(filePath)";

/// Negative IDs that the client gives to paths outside its file catalog. An ID stays the same
/// for the life of the simulator.
#[derive(Debug, Default)]
pub struct TemporaryFileIds(HashMap<String, i32>);

impl TemporaryFileIds {
    /// INFERRED: IDs count down from -2, the value of one wiki example. Native values are UNKNOWN.
    fn id_for(&mut self, path: &str) -> i32 {
        let next = -2 - self.0.len() as i32;
        let key = path.replace('\\', "/").to_ascii_lowercase();
        *self.0.entry(key).or_insert(next)
    }
}

fn get_file_id_from_path(state: &mut LuaState) -> LuaResult<u32> {
    // SecretArguments = AllowedWhenUntainted: the VM refuses a secret from a tainted caller.
    let path = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let path = match path {
        Val::Num(number) => number.to_string(),
        value => val_to_string(state, value).ok_or_else(|| usage_error(state, 1, USAGE))?,
    };
    let file_id = match crate::limited_listfile::lookup_interface_path(&path) {
        Some(file_id) => f64::from(file_id),
        None => f64::from(borrow_state_mut(state)?.temporary_file_ids.id_for(&path)),
    };
    state.push(Val::Num(file_id));
    Ok(1)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    table_set_rust_fn_static(
        state,
        state.global,
        "GetFileIDFromPath",
        get_file_id_from_path,
    )
}
