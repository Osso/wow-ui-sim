//! `GetFileIDFromPath`. Contract: `docs/specs/file-id-from-path.md`.

use super::stdlib_arguments::usage_error;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const USAGE: &str = "Usage: local fileID = GetFileIDFromPath(filePath)";

fn get_file_id_from_path(state: &mut LuaState) -> LuaResult<u32> {
    // SecretArguments = AllowedWhenUntainted: the VM refuses a secret from a tainted caller.
    let path = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let file_id = match path {
        Val::Str(_) => val_to_string(state, path)
            .and_then(|path| crate::limited_listfile::lookup_as_blp(&path)),
        // A number is read as text, and no file has such a name.
        Val::Num(_) => None,
        _ => return Err(usage_error(state, 1, USAGE)),
    };
    state.push(file_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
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
