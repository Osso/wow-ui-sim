//! WM97 DQ4 + WM104: viewed-artifact socket selection for `GetSocketedRelic`.
//!
//! Retail and PTR `TooltipInfoDocumentation.lua:1012` declare this getter.
//! Native evidence is Retail 12.1.5 (70688); catalog and relic data are 70391.

use crate::c_api::item_descriptor::{self, ItemDescriptor};
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const API_NAME: &str = "C_TooltipInfo.GetSocketedRelic";
pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetSocketedRelic(slotIndex)";
/// WM97 DQ4: the internal socket bound; the derived record supplies the rest.
const MAX_INTERNAL_SLOT: usize = 3;

/// WM97 DQ4: artifact predicate, socket-marker bound and derived socket count,
/// then the socket's stored descriptor. Empty or unresolvable sockets miss.
pub fn select_socket(state: &LuaState, slot: usize) -> LuaResult<Option<ItemDescriptor>> {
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

pub fn player_level(state: &LuaState) -> LuaResult<i32> {
    let model = borrow_state(state)?;
    let player = &model.player;
    Ok(if player.effective_level != 0 {
        player.effective_level
    } else {
        player.level
    })
}

/// EMULATED: WM63 leaves the native failure arity UNKNOWN.
pub fn emulated_missing_tooltip() -> LuaResult<u32> {
    Ok(0)
}
