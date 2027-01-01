//! The full cooldown, the charges and the running cooldown in a spell tooltip. VERIFIED on Retail
//! and Mists (clean room answer 314). See `docs/specs/tooltip-spell-composition.md`.

use super::cooldown_text::total_time_text;
use crate::c_api::spell_tooltip_cooldown::TotalTime;
use crate::c_api::spell_tooltip_cooldown::total_time;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cooldown_lines::push_cooldown_rows;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cooldown_lines::push_last_row;

pub(super) fn total_cooldown_text(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<Option<String>> {
    let time = total_time(&*borrow_state(state)?, spell_id);
    match time {
        TotalTime::Cooldown(seconds) => total_time_text(state, "SPELL_RECAST_TIME", seconds),
        TotalTime::Recharge(seconds) => {
            total_time_text(state, "SPELL_RECAST_TIME_CHARGES", seconds)
        }
    }
}
