use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::real::totems::remaining_milliseconds;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
pub(crate) use sim_base::c_api::c_tooltip_info_totem::format_remaining_time;

/// Round 6a/b: the producer keeps a fixed table of eight totem slot records.
const TOTEM_SLOT_COUNT: usize = 8;
const USAGE: &str = "Usage: local data = C_TooltipInfo.GetTotem(slot)";

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetTotem", get_totem)
}

fn get_totem(state: &mut LuaState) -> LuaResult<u32> {
    let slot = one_based_index(state, 1, USAGE)?.filter(|slot| *slot < TOTEM_SLOT_COUNT);
    let (totem, now_ms) = {
        let sim = borrow_state(state)?;
        let totem = slot
            .and_then(|slot| sim.totem_slots.get(slot))
            .and_then(Option::as_ref)
            // VERIFIED R88h227: Forever does not build text without the primary totem ID.
            .filter(|totem| !cfg!(feature = "client-wowforever") || totem.spell_id != 0)
            .cloned();
        (totem, sim.cached_clock_ms())
    };
    let Some(totem) = totem else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let remaining_ms = remaining_milliseconds(&totem, now_ms)?;
    let remaining = format_remaining_time(state, remaining_ms)?;
    let data = crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_totem_text(
        state,
        &totem.name,
        &remaining,
    )?;
    state.push(data);
    Ok(1)
}
