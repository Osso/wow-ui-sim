//! R88n.6 (Retail 70688): ordinary descriptor/object readers and result shape.
//! The original callback route is declared; native dispatch timing is inferred.

use sim_base::c_api::c_tooltip_comparison::ItemIdentity;
use sim_combat::c_api::c_tooltip_comparison::Api;
use sim_combat::c_api::c_tooltip_comparison::ComparisonItem;
use sim_combat::c_api::c_tooltip_comparison::compare_item;
use sim_combat::c_api::c_tooltip_comparison::publish_info;
use sim_combat::c_api::c_tooltip_comparison::read_item;
mod bag_partner;
mod change_rows;
mod model;
mod worn;

pub(crate) use change_rows::change_texts;
pub(crate) use worn::{WornComparison, link_stat_changes, worn_comparison};

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // Retail 70688 is verified; the matching PTR/Forever generated
    // declarations justify publication only, not native behavioral parity.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let ns = ensure_namespace(state, "C_TooltipComparison")?;
    table_set_rust_fn_static(state, ns, Api::Compare.name(), compare_item)?;
    table_set_rust_fn_static(state, ns, Api::Info.name(), comparison_info)?;
    table_set_rust_fn_static(state, ns, Api::Delta.name(), comparison_delta)
}

fn comparison_info(state: &mut LuaState) -> LuaResult<u32> {
    let source = read_item(state, 1, Api::Info)?;
    let Some(selection) = model::select(state, &source)? else {
        return Ok(0);
    };
    publish_info(state, selection);
    Ok(1)
}

fn comparison_delta(state: &mut LuaState) -> LuaResult<u32> {
    let source = read_item(state, 1, Api::Delta)?;
    let equipped = read_item(state, 2, Api::Delta)?;
    let paired = if stack_val(state, 3).is_nil() {
        None
    } else {
        Some(read_item(state, 3, Api::Delta)?)
    };
    let add_paired = Api::Delta
        .readable(state, stack_val(state, 4), 4)?
        .is_truthy();
    let changes = {
        let sim = borrow_state(state)?;
        model::stat_changes(&sim, &source, &equipped, paired.as_ref(), add_paired)
    };
    let Some(changes) = changes else {
        return Ok(0);
    };
    let lines = change_rows::change_texts(state, &changes)?;
    crate::c_api::tooltip_data::push_string_lines(state, &lines);
    Ok(1)
}
