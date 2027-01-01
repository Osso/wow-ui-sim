use super::super::TOOLTIP_TYPE_ITEM;
use super::builders::OwnedPresentation;
use super::builders::RetailSellPriceRequest;
use super::builders::empty_tooltip;
use super::builders::item_row;
use super::builders::tooltip_for_item_id;
use super::builders::tooltip_for_linked_item;
use super::builders::tooltip_for_owned_item_id;
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::bag_tooltip_repair_quote;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::inbox_attachment_item_id;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::inventory_slot_item_id;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::item_link_level_resolution_enabled;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::merchant_item_id;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::parse_item_source_id;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::parse_spell_source;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::recipe_output_item;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::resolve_item_link_info;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::stamp_bag_item_guid;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::stamp_repair_cost;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::stamp_worn_item_guid;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::table_i32_field;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::tooltip_for_currency;
use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::trade_offer_presentation;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::trade_skill_item_id;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::sources::trade_slot_item_id;

pub(super) fn tooltip_for_item_source(state: &mut LuaState, value: Val) -> Val {
    match value {
        Val::Table(location) => tooltip_for_item_location(state, Val::Table(location)),
        other => {
            let item_id = parse_item_source_id(state, other);
            tooltip_for_optional_item_id(state, item_id)
        }
    }
}

pub(super) fn tooltip_for_item_link(
    state: &mut LuaState,
    parsed: &ParsedItemLink,
    hide_vendor_price: bool,
) -> LuaResult<Option<Val>> {
    let descriptor = &parsed.descriptor;
    if !item_link_level_resolution_enabled() {
        return Ok(Some(tooltip_for_catalog_link(state, parsed)));
    }
    // VERIFIED (R88h270, 70688): an initial lookup miss returns no values
    // from the hyperlink branch (unlike GetItemByID's empty table).
    let Some(item) = resolve_item_link_info(state, descriptor)? else {
        return Ok(None);
    };
    Ok(Some(tooltip_for_linked_item(
        state,
        descriptor.item_id,
        &item,
        Some(RetailSellPriceRequest::without_instance(hide_vendor_price)),
        parsed,
    )))
}

/// The clients that do not read the level of a link.
fn tooltip_for_catalog_link(state: &mut LuaState, parsed: &ParsedItemLink) -> Val {
    let item_id = parsed.descriptor.item_id;
    match item_row(state, item_id) {
        Some(item) => tooltip_for_linked_item(state, item_id, item, None, parsed),
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

fn tooltip_for_item_location(state: &mut LuaState, location: Val) -> Val {
    if let Some(slot) = table_i32_field(state, location, "equipmentSlotIndex") {
        return match inventory_slot_item_id(state, slot) {
            Some(item_id) => tooltip_for_equipped_item(state, slot, item_id),
            None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
        };
    }

    let bag = table_i32_field(state, location, "bagID");
    let slot = table_i32_field(state, location, "slotIndex");
    match (bag, slot) {
        (Some(bag), Some(slot)) => compose_bag_item(state, bag, slot),
        _ => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

fn tooltip_for_optional_item_id(state: &mut LuaState, item_id: Option<u32>) -> Val {
    item_id
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM))
}

pub(super) fn tooltip_for_bag_item(state: &mut LuaState, bag: i32, slot: i32) -> Val {
    #[cfg(feature = "retail-12-1-5")]
    if let Some(tooltip) =
        crate::c_api::c_tooltip_info_battle_pet::tooltip_for_bag_item(state, bag, slot)
    {
        return tooltip;
    }
    let request = Some(RetailSellPriceRequest::bag_item(bag, slot));
    let tooltip = compose_bag_item_with_request(state, bag, slot, request, None);
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        let cost = bag_tooltip_repair_quote(state, bag, slot);
        stamp_repair_cost(state, tooltip, cost);
    }
    stamp_bag_item_guid(state, tooltip, bag, slot);
    tooltip
}

fn compose_bag_item(state: &mut LuaState, bag: i32, slot: i32) -> Val {
    compose_bag_item_with_request(state, bag, slot, None, None)
}

pub(super) fn tooltip_for_upgrade_bag_item(
    state: &mut LuaState,
    bag: i32,
    slot: i32,
    level: Option<u32>,
) -> Val {
    let tooltip = compose_bag_item_with_request(state, bag, slot, None, level);
    stamp_bag_item_guid(state, tooltip, bag, slot);
    tooltip
}

fn compose_bag_item_with_request(
    state: &mut LuaState,
    bag: i32,
    slot: i32,
    request: Option<RetailSellPriceRequest>,
    selected_level: Option<u32>,
) -> Val {
    let instance = borrow_state(state).ok().and_then(|sim| {
        let item = sim.bag_items.get(&(bag, slot))?;
        let mut owned = OwnedPresentation::of_bag_item(&sim, item);
        owned.level = selected_level.or(owned.level);
        Some((item.item_id, owned))
    });
    match instance {
        Some((id, owned)) => tooltip_for_owned_item_id(state, id, request, &owned),
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

pub(super) fn tooltip_for_send_mail_item(state: &mut LuaState, index: Option<i32>) -> Val {
    let instance = borrow_state(state).ok().and_then(|sim| {
        let index = usize::try_from(index.unwrap_or(1).saturating_sub(1)).ok()?;
        let draft = sim.player.send_mail_items.get(index)?.as_ref()?;
        Some((
            draft.item.item_id,
            OwnedPresentation::of_bag_item(&sim, &draft.item),
        ))
    });
    match instance {
        Some((id, owned)) => tooltip_for_owned_item_id(state, id, None, &owned),
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

pub(super) fn tooltip_for_equipped_item(state: &mut LuaState, slot: i32, id: u32) -> Val {
    use crate::c_api::item_location::ItemSlot;
    let owned = borrow_state(state)
        .ok()
        .map(|sim| OwnedPresentation::at(&sim, id, ItemSlot::Equipment(slot)));
    let tooltip = match owned {
        Some(owned) => tooltip_for_owned_item_id(state, id, None, &owned),
        None => tooltip_for_item_id(state, id),
    };
    stamp_worn_item_guid(state, tooltip, slot);
    tooltip
}

// INFERRED (R88h247): the player's offer uses the owned copy's presentation.
pub(super) fn tooltip_for_trade_player_item(state: &mut LuaState, slot: i32) -> Val {
    let Some(item_id) = trade_slot_item_id(state, slot, true) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    match trade_offer_presentation(state, slot) {
        Some(owned) => tooltip_for_owned_item_id(state, item_id, None, &owned),
        None => tooltip_for_item_id(state, item_id),
    }
}
