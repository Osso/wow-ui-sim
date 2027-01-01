//! Retail CovenantSanctumDocumentation.lua:36–45; Forever:37–46.
//! INFERRED R88h123: host supplies the display limit independently of a currency cap.
use super::FromStack;
use super::TableBuilder;
use super::borrow_state_mut;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub(super) use sim_base::c_api::scenario_observations::anima_display::AnimaDisplay;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetAnimaInfo", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = u32::from_stack(state, 1)?;
    let max_displayable_value = u32::from_stack(state, 2)?;
    if currency_id == 0 {
        return Err(runtime_error("SetAnimaInfo: expected positive currency ID"));
    }
    borrow_state_mut(state)?.scenario_observations.anima_display = AnimaDisplay {
        currency_id,
        max_displayable_value,
    };
    Ok(0)
}
