//! WM94 sections 3/9: stored totem name and native-duration-style time text.

use crate::c_api::helpers::global_val;
use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::real::totems::remaining_milliseconds;
use crate::lua_api::methods::{borrow_state, call_function_state, val_to_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

/// Round 6a/b: the producer keeps a fixed table of eight totem slot records.
const TOTEM_SLOT_COUNT: usize = 8;
const USAGE: &str = "Usage: local data = C_TooltipInfo.GetTotem(slot)";

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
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

fn select_remaining_unit(milliseconds: u32) -> (&'static str, u32) {
    let seconds = milliseconds.div_ceil(1000);
    match seconds {
        129601.. => ("SPELL_TIME_REMAINING_DAYS", seconds.div_ceil(86400)),
        5401.. => ("SPELL_TIME_REMAINING_HOURS", seconds.div_ceil(3600)),
        91.. => ("SPELL_TIME_REMAINING_MIN", seconds.div_ceil(60)),
        _ => ("SPELL_TIME_REMAINING_SEC", seconds),
    }
}

/// Localized duration text shared with the brawl tooltip's EMULATED ends-in
/// row; the unit selection and upward rounding are WM94 §9's Totem contract.
pub(crate) fn format_remaining_time(state: &mut LuaState, milliseconds: u32) -> LuaResult<String> {
    let (key, count) = select_remaining_unit(milliseconds);
    let template = global_val(state, key);
    let formatter = global_val(state, "format");
    let value = call_function_state(state, formatter, &[template, rilua::Val::Num(count.into())])?;
    val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("GetTotem: localized formatter did not return text"))
}
