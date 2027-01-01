//! Retail CovenantSanctumDocumentation.lua:36–45; Forever:37–46.
//! INFERRED R88h123: host supplies the display limit independently of a currency cap.
use super::borrow_state;
use super::register_methods;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

#[derive(Debug)]
pub struct AnimaDisplay {
    pub currency_id: u32,
    pub max_displayable_value: u32,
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

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CovenantSanctumUI",
        &[("GetAnimaInfo", anima_info)],
    )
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
