//! Namespace members (and whole namespaces) the Patch 4.0.1 / 5.1.0 / 6.0.2 / 7.0.3 / 8.1.0 / 8.1.5 / 8.2.0 / 8.2.5 / 8.3.0 / 9.0.1 / 9.0.2 / 9.0.5 / 9.1.0 / 9.1.5 / 9.2.0 / 9.2.5 / 10.0.2 / 10.0.5 / 10.0.7 / 10.1.0 / 10.1.5 / 10.2.0 / 10.2.6 / 11.0.0 / 11.0.2 / 11.0.5 / 11.0.7 / 11.1.0 / 11.1.5 / 11.1.7 / 11.2.0 / 11.2.7 / 12.0.0 / 12.0.1 / 12.0.5 / 12.0.7
//! consolidated API tables list as removed that no other module retires.
//! Marking keeps the namespace `__index` autostub from fabricating them on
//! ordinary lookup.
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Retail 12.1.5 generated documentation and the WM35-G census omit this member.
#[cfg(feature = "retail-12-1-5")]
pub fn mark_retail_table_util_retirement(state: &mut LuaState) -> LuaResult<()> {
    mark_members(state, &[("C_TableUtil", &["FindIndexedMismatch"])])
}

pub fn mark_members(state: &mut LuaState, retired: &[(&'static str, &[&str])]) -> LuaResult<()> {
    for (namespace, members) in retired {
        let table = super::ensure_namespace(state, namespace)?;
        super::mark_namespace_keys_removed(state, table, members);
    }
    Ok(())
}
