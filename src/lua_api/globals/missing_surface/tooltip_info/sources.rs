use super::super::{LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_CURRENCY, TOOLTIP_TYPE_ITEM};
use super::builders::{
    OwnedPresentation, RetailSellPriceRequest, empty_tooltip, item_quality_color, name_by_guid,
    push_tooltip_line, stamp_data_instance, tooltip_for_item_id, tooltip_for_linked_item,
    tooltip_for_owned_item_id,
};
use crate::c_api::item_spell::{item_guid_at, item_link_for_parsed};
use crate::lua_api::globals::missing_surface::item_spell::parse_prefixed_id;
use crate::lua_api::globals::{currency_data, profession_data};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, table_get, table_set, val_to_string,
};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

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
    parsed: &crate::c_api::item_descriptor::ParsedItemLink,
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
        &item_link_for_parsed(&item, parsed),
    )))
}

fn tooltip_for_catalog_link(
    state: &mut LuaState,
    parsed: &crate::c_api::item_descriptor::ParsedItemLink,
) -> Val {
    let item_id = parsed.descriptor.item_id;
    let item = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_info(item_id));
    match item {
        Some(item) => {
            let link = item_link_for_parsed(item, parsed);
            tooltip_for_linked_item(state, item_id, item, None, &link)
        }
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

fn item_link_level_resolution_enabled() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    )
}

fn resolve_item_link_info(
    state: &mut LuaState,
    descriptor: &crate::c_api::item_descriptor::ItemDescriptor,
) -> LuaResult<Option<crate::items::ItemInfo>> {
    let player_level = item_link_player_level(state)?;
    descriptor
        .resolve(&*borrow_state(state)?, player_level)
        .map_err(|error| rilua::runtime_error(format!("C_TooltipInfo.GetHyperlink: {error}")))
}

fn item_link_player_level(state: &mut LuaState) -> LuaResult<i32> {
    let model = borrow_state(state)?;
    let player = &model.player;
    Ok(if player.effective_level != 0 {
        player.effective_level
    } else {
        player.level
    })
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

fn table_i32_field(state: &mut LuaState, table: Val, field: &str) -> Option<i32> {
    match table_get(state, table, field) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}

fn tooltip_for_optional_item_id(state: &mut LuaState, item_id: Option<u32>) -> Val {
    item_id
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM))
}

fn parse_item_source_id(state: &mut LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Num(value) if value > 0.0 => Some(value as u32),
        Val::Str(_) => val_to_string(state, value).and_then(|text| parse_item_id_text(&text)),
        _ => None,
    }
}

fn parse_item_id_text(text: &str) -> Option<u32> {
    parse_prefixed_id(text, "item")
        .or_else(|| text.strip_prefix("item:")?.split(':').next()?.parse().ok())
        .or_else(|| text.parse().ok())
}

pub(super) fn parse_spell_source(state: &mut LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Num(value) if value > 0.0 => Some(value as u32),
        Val::Str(_) => val_to_string(state, value).and_then(|text| {
            parse_prefixed_id(&text, "spell")
                .or_else(|| text.strip_prefix("spell:")?.split(':').next()?.parse().ok())
                .or_else(|| text.parse().ok())
        }),
        _ => None,
    }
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

/// The data of a bag item has its GUID (VERIFIED, clean room answer 392), which
/// `TooltipUtil.GetDisplayedItem` (Blizzard_SharedXMLGame/Tooltip/TooltipUtil.lua:9-19)
/// resolves through `C_Item.GetItemLinkByGUID`.
fn stamp_bag_item_guid(state: &mut LuaState, tooltip: Val, bag: i32, slot: i32) {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.shares_retail_12_api() {
        return;
    }
    let item_id = borrow_state(state).ok().and_then(|sim| {
        sim.inventory()
            .get_bag_item(bag, slot)
            .map(|(item_id, _)| item_id)
    });
    let Some(item_id) = item_id.filter(|item_id| *item_id > 0) else {
        return;
    };
    let guid = crate::c_api::item_spell::item_guid_for_bag_slot(bag, slot, item_id);
    name_by_guid(state, tooltip, &guid);
}

// VERIFIED R88n.4b: a positive queried Retail cost is a top-level integer.
// INFERRED Forever: the identical original item postcall reads that field.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn stamp_repair_cost(state: &mut LuaState, tooltip: Val, cost: Option<i64>) {
    let Some(cost) = cost.filter(|cost| *cost > 0) else {
        return;
    };
    let saved_top = state.top;
    state.push(tooltip);
    table_set(state, tooltip, "repairCost", Val::Num(cost as f64));
    state.top = saved_top;
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn bag_tooltip_repair_quote(state: &LuaState, bag: i32, slot: i32) -> Option<i64> {
    let sim = borrow_state(state).ok()?;
    sim.inventory().get_bag_item(bag, slot)?;
    if let Some(cost) = sim.bag_item_repair_costs.get(&(bag, slot)) {
        return Some(i64::from(*cost));
    }
    crate::c_api::merchant_repair::bag_repair_quote(&sim, (bag, slot))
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
        let mut owned = OwnedPresentation::of_item(&sim, item.item_id, item.owned_identity);
        owned.level = selected_level.or(owned.level);
        Some((item.item_id, owned))
    });
    match instance {
        Some((id, owned)) => tooltip_for_owned_item_id(state, id, request, &owned),
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

pub(super) fn inventory_slot_item_id(state: &LuaState, slot: i32) -> Option<u32> {
    borrow_state(state)
        .ok()
        .and_then(|st| st.player.equipped_items.get(&slot).map(|item| item.item_id))
}

pub(crate) fn tooltip_for_currency(
    state: &mut LuaState,
    currency: &currency_data::CurrencyEntry,
    amount_override: Option<i32>,
) -> Val {
    tooltip_for_currency_title(
        state,
        currency.currency_id,
        currency.name,
        currency.quality,
        amount_override.unwrap_or(currency.quantity),
    )
}

pub(super) fn tooltip_for_currency_title(
    state: &mut LuaState,
    currency_id: i32,
    name: &str,
    quality: i32,
    quantity: i32,
) -> Val {
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_CURRENCY);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_SPELL_NAME,
        name,
        Some(item_quality_color(quality as u8)),
        false,
    );
    // WM97 DQ6: quantity is composition data, not a separate wrapper amount line.
    #[cfg(feature = "client-wowforever")]
    append_forever_account_label(state, lines, currency_id);
    table_set(state, tooltip, "id", Val::Num(currency_id as f64));
    table_set(state, tooltip, "quantity", Val::Num(quantity as f64));
    state.top = saved_top;
    tooltip
}

#[cfg(feature = "client-wowforever")]
fn append_forever_account_label(state: &mut LuaState, lines: Val, currency_id: i32) {
    // VERIFIED gates (70688 R84 via R88h253), INFERRED for Forever 70707:
    // account-wide is Flags_0 bit 24 OR Flags_1 bit 3 in Forever rows.
    let Some((flags_0, flags_1)) = currency_data::forever_currency_flags(currency_id) else {
        return;
    };
    if flags_0 & (1 << 24) == 0 && flags_1 & (1 << 3) == 0 {
        return;
    }
    let Some(text) = super::global_text(state, "ACCOUNT_LEVEL_CURRENCY") else {
        return;
    };
    let color = super::named_color(state, "ACCOUNT_WIDE_FONT_COLOR");
    // Plain line (type 0), matching the Retail account label producer.
    // Scoped locally: this helper exists only on Forever, so no other
    // profile carries an unused import or constant.
    const LINE_TYPE_PLAIN_TEXT: f64 = 0.0;
    push_tooltip_line(state, lines, 2, LINE_TYPE_PLAIN_TEXT, &text, color, false);
}

pub(super) fn inbox_attachment_item_id(
    state: &mut LuaState,
    message_index: i32,
    attachment_index: Option<i32>,
) -> Option<u32> {
    let zero_based_message = usize::try_from(message_index.saturating_sub(1)).ok()?;
    let zero_based_attachment =
        usize::try_from(attachment_index.unwrap_or(1).saturating_sub(1)).ok()?;
    let st = borrow_state(state).ok()?;
    st.player
        .inbox
        .get(zero_based_message)?
        .items
        .get(zero_based_attachment)
        .map(|item| item.item_id)
}

pub(super) fn tooltip_for_send_mail_item(state: &mut LuaState, index: Option<i32>) -> Val {
    let instance = borrow_state(state).ok().and_then(|sim| {
        let index = usize::try_from(index.unwrap_or(1).saturating_sub(1)).ok()?;
        let draft = sim.player.send_mail_items.get(index)?.as_ref()?;
        Some((
            draft.item.item_id,
            OwnedPresentation::of_item(&sim, draft.item.item_id, draft.item.owned_identity),
        ))
    });
    match instance {
        Some((id, owned)) => tooltip_for_owned_item_id(state, id, None, &owned),
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    }
}

pub(super) fn tooltip_for_equipped_item(state: &mut LuaState, slot: i32, id: u32) -> Val {
    use crate::c_api::item_location::ItemSlot;
    use crate::c_api::item_spell::item_equip::identity_at;
    let owned = borrow_state(state).ok().map(|sim| {
        let identity = identity_at(&sim, ItemSlot::Equipment(slot));
        OwnedPresentation::of_item(&sim, id, identity)
    });
    let tooltip = match owned {
        Some(owned) => tooltip_for_owned_item_id(state, id, None, &owned),
        None => tooltip_for_item_id(state, id),
    };
    stamp_worn_item_guid(state, tooltip, slot);
    tooltip
}

/// The data of a worn item has its GUID (VERIFIED, clean room answer 392).
fn stamp_worn_item_guid(state: &mut LuaState, tooltip: Val, slot: i32) {
    use crate::c_api::item_location::ItemSlot;
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return;
    }
    let guid = borrow_state_mut(state)
        .ok()
        .and_then(|mut sim| item_guid_at(&mut sim, ItemSlot::Equipment(slot)));
    if let Some(guid) = guid {
        name_by_guid(state, tooltip, &guid);
    }
}

pub(super) fn merchant_item_id(state: &LuaState, slot: i32) -> Option<u32> {
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    let sim = borrow_state(state).ok()?;
    // Retail/Forever map the hover through the filtered visible row,
    // matching `GetMerchantItemID`, affordability, and the merchant-cost
    // tooltip (INFERRED R88h212 for Forever; same visible-row contract
    // on Retail). Other profiles keep the raw index.
    let item_id = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        crate::lua_api::globals::real::merchant_filter::visible_merchant_item(&sim, index)
            .map(|(_, item_id)| item_id)?
    } else {
        *sim.merchant_items.get(index)?
    };
    (item_id != 0).then_some(item_id)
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

fn trade_offer_presentation(state: &LuaState, slot: i32) -> Option<OwnedPresentation> {
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    let sim = borrow_state(state).ok()?;
    let item = &sim
        .active_trade
        .as_ref()?
        .bag_offers
        .get(index)?
        .as_ref()?
        .item;
    Some(OwnedPresentation::of_item(
        &sim,
        item.item_id,
        item.owned_identity,
    ))
}

pub(super) fn trade_slot_item_id(
    state: &mut LuaState,
    slot: i32,
    player_side: bool,
) -> Option<u32> {
    let zero_based = usize::try_from(slot.saturating_sub(1)).ok()?;
    let st = borrow_state(state).ok()?;
    let trade = st.active_trade.as_ref()?;
    let item_id = if player_side {
        *trade.player_slots.get(zero_based)?
    } else {
        *trade.target_slots.get(zero_based)?
    };
    (item_id != 0).then_some(item_id)
}

pub(super) fn recipe_output_item(recipe_id: i32) -> Option<u32> {
    profession_data::get_recipe(recipe_id)
        .and_then(|recipe| (recipe.output_item_id != 0).then_some(recipe.output_item_id))
}

pub(super) fn trade_skill_item_id(recipe_id: i32, reagent_index: Option<i32>) -> Option<u32> {
    let recipe = profession_data::get_recipe(recipe_id)?;
    let reagent_index = reagent_index.unwrap_or(0);
    if reagent_index <= 0 {
        return (recipe.output_item_id != 0).then_some(recipe.output_item_id);
    }
    let zero_based = usize::try_from(reagent_index.saturating_sub(1)).ok()?;
    recipe
        .reagents
        .get(zero_based)
        .map(|reagent| reagent.item_id)
}
