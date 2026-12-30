//! WM97 DQ4 + WM104: viewed-artifact socket selection for `GetSocketedRelic`.
//!
//! Retail and PTR `TooltipInfoDocumentation.lua:1012` declare this getter.
//! Native evidence is Retail 12.1.5 (70688); catalog and relic data are 70391.

use crate::c_api::item_descriptor::{self, ItemDescriptor};
use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_socketed_relic_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

const API_NAME: &str = "C_TooltipInfo.GetSocketedRelic";
const USAGE: &str = "Usage: local data = C_TooltipInfo.GetSocketedRelic(slotIndex)";
/// WM97 DQ4: the internal socket bound; the derived record supplies the rest.
const MAX_INTERNAL_SLOT: usize = 3;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetSocketedRelic", get_socketed_relic)
}

fn get_socketed_relic(state: &mut LuaState) -> LuaResult<u32> {
    let slot = one_based_index(state, 1, USAGE)?;
    let Some(descriptor) = slot.map_or(Ok(None), |slot| select_socket(state, slot))? else {
        return emulated_missing_tooltip();
    };
    let player_level = player_level(state)?;
    let item = descriptor
        .resolve(&*borrow_state(state)?, player_level)
        .map_err(|error| rilua::runtime_error(format!("{API_NAME}: {error}")))?;
    let Some(item) = item else {
        return emulated_missing_tooltip();
    };
    let relic = item_descriptor::relic_metadata(item.gem_properties, i32::from(item.item_level))
        .map_err(|error| rilua::runtime_error(format!("{API_NAME}: {error}")))?;
    let tooltip = match relic {
        Some(relic) => {
            tooltip_for_socketed_relic_context(state, descriptor.item_id, &item, &relic)?
        }
        None => crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context(
            state,
            descriptor.item_id,
            Some(&item),
        ),
    };
    state.push(tooltip);
    Ok(1)
}

/// WM97 DQ4: artifact predicate, socket-marker bound and derived socket count,
/// then the socket's stored descriptor. Empty or unresolvable sockets miss.
fn select_socket(state: &LuaState, slot: usize) -> LuaResult<Option<ItemDescriptor>> {
    let model = borrow_state(state)?;
    let Some(info) = model.viewed_artifact.info.as_ref() else {
        return Ok(None);
    };
    let Ok(artifact_item_id) = u32::try_from(info.item_id) else {
        return Ok(None);
    };
    let Some(artifact) = model.item_info(artifact_item_id) else {
        return Ok(None);
    };
    if artifact.artifact_id == 0 {
        return Ok(None);
    }
    let markers = artifact
        .socket_types
        .iter()
        .filter(|socket_type| **socket_type != 0)
        .count() as u32;
    let socket_count = markers.wrapping_add(item_descriptor::instance_socket_extra(
        model.viewed_artifact.instance_flags,
        model.viewed_artifact.instance_enchantment_slot6,
    ));
    if slot >= MAX_INTERNAL_SLOT || slot as u32 >= markers || slot as u32 >= socket_count {
        return Ok(None);
    }
    let Some(relic_slot) = model.viewed_artifact.relic_slots.get(slot) else {
        return Ok(None);
    };
    Ok(relic_slot.socket.clone())
}

fn player_level(state: &LuaState) -> LuaResult<i32> {
    let model = borrow_state(state)?;
    let player = &model.player;
    Ok(if player.effective_level != 0 {
        player.effective_level
    } else {
        player.level
    })
}

/// EMULATED: WM63 leaves the native failure arity UNKNOWN.
fn emulated_missing_tooltip() -> LuaResult<u32> {
    Ok(0)
}
