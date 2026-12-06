//! Retail CovenantSanctumDocumentation.lua:36–45; Forever:37–46.
//! INFERRED R88h123: host supplies the display limit independently of a currency cap.
use super::{FromStack, TableBuilder, borrow_state, borrow_state_mut, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug)]
pub(super) struct AnimaDisplay {
    currency_id: u32,
    max_displayable_value: u32,
}

impl Default for AnimaDisplay {
    fn default() -> Self {
        // VERIFIED R44-Q6: Retail has no local anima currency record.
        // Preserve the existing zero-ID Forever empty scenario (native UNKNOWN).
        Self {
            currency_id: if cfg!(feature = "client-wowforever") {
                0
            } else {
                1813
            },
            max_displayable_value: 0,
        }
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CovenantSanctumUI",
        &[("GetAnimaInfo", anima_info)],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetAnimaInfo", supply)
}

fn anima_info(state: &mut LuaState) -> LuaResult<u32> {
    let (id, limit) = {
        let sim = borrow_state(state)?;
        let display = &sim.scenario_observations.anima_display;
        (display.currency_id, display.max_displayable_value)
    };
    state.push(Val::Num(id.into()));
    state.push(Val::Num(limit.into()));
    Ok(2)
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
