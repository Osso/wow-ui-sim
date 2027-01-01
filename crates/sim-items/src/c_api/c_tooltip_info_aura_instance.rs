use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
#[cfg(ptr_forever_api)]
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
#[cfg(ptr_forever_api)]
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// Give PTR and Forever a secure `C_TooltipInfo` of its own. Each getter that registers after this call
/// reaches both tables; `GetUnitPrivateAura` is only in the secure one (VERIFIED: answers 368 and 630).
/// Remove this, and its exception in `secure_env_global_snapshot`, when these clients have the
/// full secure publication of Retail.
#[cfg(ptr_forever_api)]
pub fn link_secure_table(state: &mut LuaState, ordinary: GcRef<Table>) -> LuaResult<()> {
    let secure = super::ensure_secure_namespace(state, "C_TooltipInfo")?;
    crate::lua_bridge::set_namespace_peer(state, ordinary, secure)
}

pub fn authenticate_arguments(state: &LuaState, api_name: &str) -> LuaResult<[Val; 3]> {
    let mut arguments = [Val::Nil; 3];
    for (offset, argument) in arguments.iter_mut().enumerate() {
        let position = offset as i32 + 1;
        *argument = unwrap_secret(state, stack_val(state, position)).map_err(|error| {
            rilua::runtime_error(format!("{api_name}: argument {position}: {error}"))
        })?;
    }
    Ok(arguments)
}
