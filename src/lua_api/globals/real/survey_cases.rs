//! The survey cases that the server gave the client (clean-room 548).

use super::stdlib_arguments::usage_integer;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

#[derive(Debug, Default)]
pub struct SurveyCases {
    /// Case ids in list order, supplied by the host.
    pub open: Vec<u32>,
    /// Case ids that the client confirmed to the server, in call order.
    pub acknowledged: Vec<u32>,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "AcknowledgeSurvey", acknowledge_survey)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSurveyCases", supply_cases)
}

fn supply_cases(state: &mut LuaState) -> LuaResult<u32> {
    let count = state.top - state.base;
    let cases = (1..=count as i32)
        .map(|index| u32::from_stack(state, index))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?.survey_cases.open = cases;
    Ok(0)
}

/// The index starts at zero. An index without a case sends nothing.
fn acknowledge_survey(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_integer(state, "Usage: AcknowledgeSurvey(caseIndex)")?;
    let cases = &mut borrow_state_mut(state)?.survey_cases;
    let case = usize::try_from(index)
        .ok()
        .and_then(|index| cases.open.get(index).copied());
    cases.acknowledged.extend(case);
    Ok(0)
}
