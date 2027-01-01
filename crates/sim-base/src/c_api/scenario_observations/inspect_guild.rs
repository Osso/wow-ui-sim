//! Retail and Forever inspect replies. PaperDollInfoDocumentation.lua:95–110 (Retail), 104–119 (Forever).
use super::FromStack;
use super::borrow_state;
use super::create_string;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

#[derive(Clone, Debug, Default)]
pub struct InspectGuild {
    pub points: u32,
    pub members: u32,
    pub name: String,
    pub realm: String,
}

pub fn query(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    // INFERRED R88h133: the original consumer formats even without a guild.
    let info = borrow_state(state)?
        .scenario_observations
        .inspect_guilds
        .get(&unit)
        .cloned()
        .unwrap_or_default();
    let name = create_string(state, &info.name);
    let realm = create_string(state, &info.realm);
    for value in [
        Val::Num(info.points.into()),
        Val::Num(info.members.into()),
        name,
        realm,
    ] {
        state.push(value);
    }
    Ok(4)
}
