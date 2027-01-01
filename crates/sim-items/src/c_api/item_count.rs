use crate::c_api::item_spell::item_charges::last_charge_destroys;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::item_count::CountScope;
use sim_base::c_api::item_count::carried_charges;
use sim_base::c_api::item_count::count_items;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_base::c_api::item_count::is_carried_container;
pub(crate) use sim_base::c_api::item_count::stacks;
use sim_base::c_api::item_count::use_spell_casts;

/// `includeUses`. VERIFIED on Retail and Mists (clean room answer 308, B): the pieces of an item that
/// stacks. For the others, the charges replace the count of an item that its last charge destroys, and
/// a number of casts above 0 replaces both. The charge scan replaces a count above zero.
fn count_with_uses(sim: &SimState, item_id: u32, count: i64) -> i64 {
    if stacks(sim, item_id) {
        return count;
    }
    let casts = use_spell_casts(sim, item_id).filter(|&casts| casts > 0);
    casts.unwrap_or_else(|| {
        if count > 0 && last_charge_destroys(item_id) {
            carried_charges(sim, item_id)
        } else {
            count
        }
    })
}

pub(crate) fn get_item_count(state: &mut LuaState) -> LuaResult<u32> {
    let item_id =
        super::item_spell::parse_item_id_key(state, stack_val(state, 1)).unwrap_or_default();
    let scope = CountScope::from_arguments(state);
    let count = {
        let sim = borrow_state(state)?;
        let count = count_items(&sim, item_id, &scope);
        if scope.uses {
            count_with_uses(&sim, item_id, count)
        } else {
            count
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}
