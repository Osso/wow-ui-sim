//! `Enum` of the clients with generated tables (Mists, Era, Anniversary).
//!
//! `tools/gen_classic_enums.py` writes the tables. They replace the shared tables
//! of the other clients.

use super::{ensure_global_table, ensure_table_field};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_data_profile::EnumTable;
use sim_data_profile::client_enums::{ENUMS, STRING_ENUMS};

const SEAL_LUA: &[u8] = br#"
    local generated = ...
    for name in pairs(Enum) do
        if generated[name] == nil then
            Enum[name] = nil
        end
    end
    for name, members in pairs(generated) do
        Enum[name] = members
    end
"#;

pub(super) fn active() -> bool {
    !ENUMS.is_empty()
}

/// Set the generated members in `Enum`. Other enums and members stay, so a call
/// after client Lua keeps the definitions of the client.
pub(super) fn publish(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let enum_table = ensure_global_table(state, "Enum");
    set_tables(state, enum_table)?;
    Ok(())
}

/// Make `Enum` exactly the generated tables. Call once, after the registrations of
/// the simulator and before client Lua, while the collector is stopped.
pub(crate) fn seal(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !active() {
        return Ok(());
    }
    let chunk = lua.load_bytes(SEAL_LUA, "@generated-enum-seal")?;
    let state = lua.state_mut();
    let generated = crate::lua_api::methods::create_table(state);
    set_tables(state, generated)?;
    lua.call_function(&chunk, &[generated])?;
    Ok(())
}

fn set_tables(state: &mut LuaState, parent: Val) -> LuaResult<()> {
    for &table in ENUMS {
        set_members(state, parent, table, |_, value| Val::Num(value as f64))?;
    }
    for &table in STRING_ENUMS {
        set_members(state, parent, table, |state, text| {
            Val::Str(state.gc.intern_string(text.as_bytes()))
        })?;
    }
    Ok(())
}

pub(super) fn set_members<Value: Copy + 'static>(
    state: &mut LuaState,
    parent: Val,
    (name, members): EnumTable<Value>,
    to_lua: impl Fn(&mut LuaState, Value) -> Val,
) -> LuaResult<()> {
    let table = ensure_table_field(state, parent, name);
    for &(member, value) in members {
        let value = to_lua(state, value);
        crate::c_api::set_namespace_member(state, table, member, value)?;
    }
    Ok(())
}
