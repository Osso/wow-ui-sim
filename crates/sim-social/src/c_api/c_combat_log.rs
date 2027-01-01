//! Combat-log filter records, the object predicate and the restriction query.

pub(super) use sim_base::c_api::c_combat_log::flag_word;
pub(super) use sim_base::c_api::c_combat_log::object_matches_filter;
pub mod filter_records;

#[cfg(feature = "rest-policy-flags")]
pub fn register_restriction(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_CombatLog")?;
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "IsCombatLogRestricted", |s| {
        let restricted = crate::lua_api::methods::borrow_state(s)?.combat_log_restricted;
        s.push(rilua::Val::Bool(restricted));
        Ok(1)
    })
}
