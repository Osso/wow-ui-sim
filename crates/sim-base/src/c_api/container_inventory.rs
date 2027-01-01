use crate::c_api::item_spell::item_equip::merge_records;
use crate::lua_api::state::{EquippedItem, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_inventory::BagItem;

/// INFERRED: available space for matching fungible payloads within the catalog limit.
pub fn matching_stack_room(sim: &SimState, incoming: &BagItem, dest: &BagItem) -> Option<i32> {
    let limit = sim.item_info(incoming.item_id)?.stackable as i32;
    if limit <= 1 || !stack_payloads_match(sim, incoming, dest) {
        return None;
    }
    Some(limit.saturating_sub(dest.stack_count).max(0))
}

/// An identity alone keeps no stacks apart (INFERRED: each native item has a GUID and stacks
/// merge). The records of the identity do.
fn stack_payloads_match(sim: &SimState, a: &BagItem, b: &BagItem) -> bool {
    a.item_id == b.item_id
        && merge_records(sim, a.owned_identity) == merge_records(sim, b.owned_identity)
        && a.hyperlink == b.hyperlink
        && a.durability == b.durability
        && a.applied_transmog == b.applied_transmog
}

pub fn equip_payload(sim: &mut SimState, slot: i32, item: BagItem) {
    if let Some(durability) = item.durability {
        sim.equipped_item_durability.insert(slot, durability);
    }
    let equipped = crate::c_api::item_spell::equipped_from_bag_item(&item);
    sim.player.equipped_items.insert(slot, equipped);
}

/// INFERRED (R88h247): refresh the Retail alert after the inventory and cursor agree.
pub(super) fn publish_inventory_alerts(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
        dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    }
    Ok(())
}

pub fn equipped_cursor_payload(item: EquippedItem, durability: Option<(u32, u32)>) -> BagItem {
    BagItem {
        item_id: item.item_id,
        stack_count: 1,
        hyperlink: item.hyperlink,
        durability,
        applied_transmog: item.applied_transmog,
        owned_identity: item.owned_identity,
    }
}
