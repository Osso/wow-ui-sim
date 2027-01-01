use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::spell_description_resolver::has_aura;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::c_api::talent_clear::COST;
pub(crate) use sim_base::c_api::talent_clear::get_glyph_clear_info;
use sim_base::c_api::talent_clear::pay;
pub(crate) use sim_base::c_api::talent_clear::pay_for_glyph;
pub(crate) use sim_base::c_api::talent_clear::publish;
use sim_base::c_api::talent_clear::push_clear_info;
use std::collections::BTreeSet;

/// Arena Preparation: a talent clears without a reagent.
const FREE_TALENT_AURA: u32 = 32727;

fn talent_cost(sim: &SimState) -> u32 {
    if has_aura(sim, FREE_TALENT_AURA) {
        0
    } else {
        COST
    }
}

pub(crate) fn get_talent_clear_info(state: &mut LuaState) -> LuaResult<u32> {
    let cost = talent_cost(&*borrow_state(state)?);
    push_clear_info(state, cost)
}

pub(crate) fn pay_for_talent(sim: &mut SimState) -> Option<BTreeSet<i32>> {
    let cost = talent_cost(sim);
    pay(sim, cost)
}
