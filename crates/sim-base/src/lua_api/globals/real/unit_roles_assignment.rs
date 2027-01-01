//! Role writes of every client but Wrath, with changed-only synchronous notification.

use super::unit_roles::represented_identity;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitRole {
    Tank,
    Healer,
    Damage,
}

impl UnitRole {
    pub fn number(self) -> f64 {
        match self {
            Self::Tank => 0.0,
            Self::Healer => 1.0,
            Self::Damage => 2.0,
        }
    }
}

pub fn role_name(role: Option<UnitRole>) -> &'static str {
    match role {
        Some(UnitRole::Tank) => "TANK",
        Some(UnitRole::Healer) => "HEALER",
        Some(UnitRole::Damage) => "DAMAGER",
        None => "NONE",
    }
}

pub fn read_role(state: &LuaState, unit: &str) -> LuaResult<(&'static str, f64)> {
    let sim = borrow_state(state)?;
    let role = represented_identity(&sim, unit)
        .and_then(|(guid, _)| sim.unit_roles.get(&guid).copied().flatten());
    Ok((role_name(role), role.map_or(-1.0, UnitRole::number)))
}
