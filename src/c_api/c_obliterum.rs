//! R88h129: the original Obliterum UI's pending item is supplied by the host.
//! Native eligibility, cursor transfer and destruction rules remain UNKNOWN.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_TradeSkillUI")?;
    // Undeclared in pinned API export; original Blizzard_ObliterumUI.lua:55–57,81–98,106–109.
    table_set_rust_fn_static(state, ns, "GetPendingObliterateItemID", pending_id)?;
    table_set_rust_fn_static(state, ns, "GetPendingObliterateItemLink", pending_link)?;
    table_set_rust_fn_static(state, ns, "ClearPendingObliterateItem", clear_pending)?;
    table_set_rust_fn_static(state, ns, "CloseObliterumForge", close_forge)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPendingObliterateItem", supply_pending)
}

fn supply_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    let link = Option::<String>::from_stack(state, 2)?;
    let pending = match (id, link) {
        (Some(id), Some(link)) if id > 0 && !link.is_empty() => Some((id, link)),
        (None, None) => None,
        _ => {
            return Err(rilua::runtime_error(
                "Expected obliterate item ID and link, or nil",
            ));
        }
    };
    set_pending(state, pending)
}

fn close_forge(state: &mut LuaState) -> LuaResult<u32> {
    // PlayerInteractionManagerConstantsDocumentation.lua:52, ObliterumForge=39.
    set_pending(state, None)?;
    super::c_player_interaction_manager::clear_interaction_type(state, 39)?;
    Ok(0)
}

fn clear_pending(state: &mut LuaState) -> LuaResult<u32> {
    set_pending(state, None)
}

fn set_pending(state: &mut LuaState, item: Option<(u32, String)>) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        if sim.pending_obliterate_item == item {
            false
        } else {
            sim.pending_obliterate_item = item;
            true
        }
    };
    if changed {
        fire_named_event_state(state, "OBLITERUM_FORGE_PENDING_ITEM_CHANGED", &[]);
    }
    Ok(0)
}

fn pending_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .pending_obliterate_item
        .as_ref()
        .map(|item| item.0);
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn pending_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = borrow_state(state)?
        .pending_obliterate_item
        .as_ref()
        .map(|item| item.1.clone());
    let value = link
        .as_deref()
        .map_or(Val::Nil, |link| create_string(state, link));
    state.push(value);
    Ok(1)
}
