//! Merchant extended costs, purchases and buybacks. Offer costs and balances are stored
//! amounts; only the result of `GetMerchantItemCostItem` is a shown amount.
//!
//! Consumer: `Blizzard_UIPanels_Game/Mainline/MerchantFrame.lua`
//! (`MerchantFrame_UpdateAltCurrency` reads `GetMerchantItemCostInfo` /
//! `GetMerchantItemCostItem`, the split-stack path reads
//! `GetMerchantItemMaxStack`, item buttons call `BuyMerchantItem` and
//! `BuybackItem`). Offers are the visible `merchant_items` rows; their price and
//! extended cost come from `A_Admin.SetMerchantOfferCost`. Cost ordinals follow
//! `C_TooltipInfo.GetMerchantCostItem`: item costs, then currency costs.
//! INFERRED (R-ag10-13): an empty cost ordinal returns `nil, 0` (the confirm
//! path multiplies every ordinal's count). An unaffordable purchase or a
//! purchase that cannot fit changes nothing. A purchase fires `PLAYER_MONEY`,
//! `BAG_UPDATE(bag)` and `MERCHANT_UPDATE`.

use super::cursor_model;
use super::merchant_filter::visible_merchant_item;
use crate::c_api::container_inventory::matching_stack_room;
use crate::c_api::item_count::is_carried_container;
use crate::c_api::item_spell::cursor_slot_compatibility::empty_slot_accepts;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{MerchantCostRecord, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_inventory::{BagItem, CARRIED_BAG_IDS};
use std::ops::RangeInclusive;

const GENERAL_BAGS: RangeInclusive<i32> = 0..=4;

/// One selectable extended cost: an item stack or a currency amount.
#[derive(Clone, Copy)]
pub(crate) enum Cost {
    Item(u32, u32),
    Currency(u32, u32),
}

pub(crate) fn costs(record: &MerchantCostRecord) -> Vec<Cost> {
    let items = record.item_costs.iter().zip(record.item_cost_counts);
    let currencies = record
        .currency_costs
        .iter()
        .zip(record.currency_cost_amounts);
    let items = items
        .filter(|(id, _)| **id != 0)
        .map(|(id, n)| Cost::Item(*id, n));
    let currencies = currencies
        .filter(|(id, _)| **id != 0)
        .map(|(id, n)| Cost::Currency(*id, n));
    if currencies_first() {
        currencies.chain(items).collect()
    } else {
        items.chain(currencies).collect()
    }
}

/// Mists 5.5.4 lists the currencies of a cost before its items (clean room answer 195, on
/// `SetMerchantCostItem`). INFERRED: `GetMerchantItemCostItem` has the same index, because
/// the stock button passes one index to both; Era and Anniversary were not examined. The
/// Wrath getters index the items only.
fn currencies_first() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    )
}

/// The merchant row's offer slot, item and cost record.
pub(crate) fn offer(sim: &SimState, index: i64) -> Option<(u32, u32, MerchantCostRecord)> {
    let row = usize::try_from(index.checked_sub(1)?).ok()?;
    let (slot, item_id) = visible_merchant_item(sim, row)?;
    let slot = u32::try_from(slot).ok()?;
    let record = sim
        .merchant_offer_costs
        .get(&slot)
        .copied()
        .unwrap_or_default();
    Some((slot, item_id, record))
}

fn get_merchant_item_cost_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let count =
        offer(&*borrow_state(state)?, index).map_or(0, |(_, _, record)| costs(&record).len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// VERIFIED for Mists (clean room answer 116): the count of a currency with the record flag
/// `Currency_100_Scaler` is the stored price divided by 100 as an integer. The other clients
/// have no evidence and return the stored price.
fn shown_cost(currency_id: u32, stored: u32) -> u32 {
    #[cfg(feature = "client-mists")]
    let stored = crate::lua_api::globals::currency_data::mists::shown_amount(
        currency_id as i32,
        stored as i32,
    ) as u32;
    #[cfg(not(feature = "client-mists"))]
    let _ = currency_id;
    stored
}

fn push_cost(state: &mut LuaState, cost: Cost) -> LuaResult<u32> {
    let (icon, value, link, currency_name) = match cost {
        Cost::Item(item_id, count) => {
            let sim = borrow_state(state)?;
            let icon = sim.item_icon(item_id).unwrap_or(0);
            let link = crate::c_api::item_spell::item_link_for_id(&sim, item_id);
            (icon, count, link, None)
        }
        Cost::Currency(currency_id, amount) => {
            let record = borrow_state(state)?
                .currency_info
                .get(&(currency_id as i32))
                .cloned();
            let link = crate::c_api::item_spell::build_currency_link(
                state,
                currency_id as i32,
                amount as i32,
            )?;
            let name = record.as_ref().map(|record| record.name.clone());
            (
                record.map_or(0, |record| record.icon_file_id),
                shown_cost(currency_id, amount),
                Some(link),
                name,
            )
        }
    };
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(f64::from(value)));
    push_optional_string(state, link);
    push_optional_string(state, currency_name);
    Ok(4)
}

fn push_optional_string(state: &mut LuaState, text: Option<String>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(value);
}

fn get_merchant_item_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let ordinal = usize::try_from(i64::from_stack(state, 2)? - 1).ok();
    let cost = offer(&*borrow_state(state)?, index).and_then(|(_, _, record)| {
        ordinal.and_then(|ordinal| costs(&record).get(ordinal).copied())
    });
    let Some(cost) = cost else {
        // The original consumer multiplies the count of every ordinal up to
        // MAX_ITEM_COST, so an empty ordinal reads as no texture and zero count.
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        return Ok(2);
    };
    push_cost(state, cost)
}

fn get_merchant_item_max_stack(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let stack = offer(&sim, index)
        .and_then(|(_, item_id, _)| sim.item_info(item_id))
        .map_or(0, |item| item.stackable.max(1));
    drop(sim);
    state.push(Val::Num(f64::from(stack)));
    Ok(1)
}

/// Items that can pay an offer: those that the character carries.
pub(super) fn bag_item_count(sim: &SimState, item_id: u32) -> u64 {
    let stacks = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| item.item_id == item_id && is_carried_container(*bag));
    stacks.map(|(_, item)| item.stack_count.max(0) as u64).sum()
}

fn currency_amount(sim: &SimState, currency_id: u32) -> u64 {
    let record = sim.currency_info.get(&(currency_id as i32));
    record.map_or(0, |record| record.quantity.max(0) as u64)
}

pub(crate) fn affordable(sim: &SimState, price: u64, costs: &[Cost], quantity: u64) -> bool {
    let money = u64::try_from(sim.player.money).unwrap_or(0) >= price * quantity;
    money
        && costs.iter().all(|cost| match *cost {
            Cost::Item(id, n) => bag_item_count(sim, id) >= u64::from(n) * quantity,
            Cost::Currency(id, n) => currency_amount(sim, id) >= u64::from(n) * quantity,
        })
}

fn find_purchase_slot(
    sim: &SimState,
    bags: RangeInclusive<i32>,
    incoming: &BagItem,
) -> Option<(i32, i32)> {
    let locations =
        bags.flat_map(|bag| (1..=sim.inventory().bag_num_slots(bag)).map(move |slot| (bag, slot)));
    let mut partial = None;
    for location in locations {
        let Some(dest) = sim.bag_items.get(&location) else {
            return Some(location);
        };
        // INFERRED: with no empty slot, admit a compatible stack that fits the full purchase.
        if partial.is_none()
            && matching_stack_room(sim, incoming, dest)
                .is_some_and(|room| room >= incoming.stack_count)
        {
            partial = Some(location);
        }
    }
    partial
}

fn take_bag_items(sim: &mut SimState, item_id: u32, mut needed: i32) {
    let mut locations: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| item.item_id == item_id && is_carried_container(*bag))
        .map(|(location, _)| *location)
        .collect();
    locations.sort();
    for location in locations {
        let Some(item) = sim.bag_items.get_mut(&location) else {
            continue;
        };
        let taken = needed.min(item.stack_count);
        item.stack_count -= taken;
        needed -= taken;
        if item.stack_count <= 0 {
            sim.inventory_mut().remove_bag_item(location);
        }
    }
}

fn pay_costs(sim: &mut SimState, costs: &[Cost], quantity: u32) {
    for cost in costs {
        match *cost {
            Cost::Item(id, n) => take_bag_items(sim, id, (n * quantity) as i32),
            Cost::Currency(id, n) => {
                if let Some(record) = sim.currency_info.get_mut(&(id as i32)) {
                    record.quantity -= (n * quantity) as i32;
                }
            }
        }
    }
}

/// Where a purchase goes. A target that does not take the item buys nothing.
#[derive(Clone, Copy)]
pub(crate) enum Destination {
    AnyBag,
    Bag(i32),
    BagSlot(i32, i32),
    Equipment(i32),
}

/// The place that a purchase or a sale changed.
#[derive(Clone, Copy)]
enum Changed {
    Bag(i32),
    Equipment { slot: i32, occupied: bool },
}

fn store_purchase(
    sim: &mut SimState,
    destination: Destination,
    incoming: BagItem,
) -> Option<Changed> {
    let location = match destination {
        Destination::Equipment(slot) => {
            let item = crate::c_api::item_spell::equipped_from_bag_item(&incoming);
            sim.player.equipped_items.insert(slot, item);
            return Some(Changed::Equipment {
                slot,
                occupied: true,
            });
        }
        Destination::AnyBag => find_purchase_slot(sim, GENERAL_BAGS, &incoming),
        Destination::Bag(bag) if GENERAL_BAGS.contains(&bag) => {
            find_purchase_slot(sim, bag..=bag, &incoming)
        }
        Destination::Bag(_) => None,
        Destination::BagSlot(bag, slot) => empty_purchase_slot(sim, (bag, slot)),
    }?;
    if let Some(dest) = sim.bag_items.get_mut(&location) {
        dest.stack_count += incoming.stack_count;
    } else {
        sim.inventory_mut().insert_new_bag_item(location, incoming);
    }
    Some(Changed::Bag(location.0))
}

fn fire_purchase(state: &mut LuaState, changed: Changed, currency: bool) -> LuaResult<()> {
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    if currency {
        dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    }
    match changed {
        Changed::Bag(bag) => {
            dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(bag))])?;
        }
        Changed::Equipment { slot, occupied } => dispatch_event_now(
            state,
            "PLAYER_EQUIPMENT_CHANGED",
            &[Val::Num(f64::from(slot)), Val::Bool(occupied)],
        )?,
    }
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])
}

/// Pays for and stores `quantity` of the offer; returns the changed place and whether a
/// currency was spent.
fn purchase(
    sim: &mut SimState,
    index: i64,
    quantity: u32,
    destination: Destination,
) -> Option<(Changed, bool)> {
    let (_, item_id, record) = offer(sim, index)?;
    let costs = costs(&record);
    if quantity == 0 || !affordable(sim, record.price, &costs, u64::from(quantity)) {
        return None;
    }
    let incoming = BagItem {
        item_id,
        stack_count: i32::try_from(quantity).ok()?,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    // Without room for the item, nothing is paid.
    let changed = store_purchase(sim, destination, incoming)?;
    sim.player.money -= (record.price * u64::from(quantity)) as i64;
    pay_costs(sim, &costs, quantity);
    let currency = costs.iter().any(|cost| matches!(cost, Cost::Currency(..)));
    Some((changed, currency))
}

fn empty_purchase_slot(sim: &SimState, (bag, slot): (i32, i32)) -> Option<(i32, i32)> {
    if !GENERAL_BAGS.contains(&bag) || !(1..=sim.inventory().bag_num_slots(bag)).contains(&slot) {
        return None;
    }
    (!sim.bag_items.contains_key(&(bag, slot))).then_some((bag, slot))
}

fn buy_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    #[cfg(feature = "retail-12-1-5")]
    if !cancel_cursor_for_generic_checkout(state)? {
        return Ok(0);
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    discard_held_offer(state)?;
    let quantity = Option::<u32>::from_stack(state, 2)?.unwrap_or(1);
    let bought = purchase(
        &mut *borrow_state_mut(state)?,
        index,
        quantity,
        Destination::AnyBag,
    );
    if let Some((changed, currency)) = bought {
        fire_purchase(state, changed, currency)?;
    }
    Ok(0)
}

// VERIFIED (R88h234/R88h235): discard the armed offer or cancel an owned
// pickup before resolving the requested offer, even if that offer is absent.
#[cfg(feature = "retail-12-1-5")]
fn cancel_cursor_for_generic_checkout(state: &mut LuaState) -> LuaResult<bool> {
    match cursor_model::current_mode(state)? {
        cursor_model::MODE_ITEM => {
            crate::lua_api::globals::inventory_verbs::cancel_cursor_payload(state)
        }
        cursor_model::MODE_MERCHANT => {
            cursor_model::clear(state)?;
            Ok(true)
        }
        _ => Ok(true),
    }
}

/// INFERRED from Retail (R88h234): a purchase also ends the pickup of an offer, so the
/// next click does not buy it again.
#[cfg(not(feature = "retail-12-1-5"))]
fn discard_held_offer(state: &mut LuaState) -> LuaResult<()> {
    if cursor_model::current_mode(state)? == cursor_model::MODE_MERCHANT {
        cursor_model::clear(state)?;
    }
    Ok(())
}

/// The index and the item of the offer on the cursor.
pub(super) fn held_offer(sim: &SimState) -> Option<(u32, u32)> {
    use crate::lua_api::state::{CursorInfo, CursorItemOrigin};
    match sim.cursor_item {
        Some(CursorInfo::Item {
            item_id,
            origin: CursorItemOrigin::Merchant { index },
            ..
        }) => Some((index, item_id)),
        _ => None,
    }
}

/// Buys the held offer; returns whether the cursor held one. A closed merchant sells nothing.
/// VERIFIED (R88h234, answer 130): the purchase names the target and clears the cursor.
/// INFERRED: the purchase settles locally; an item bought into an equipment slot is worn.
pub(crate) fn checkout_held_offer(
    state: &mut LuaState,
    destination: Destination,
) -> LuaResult<bool> {
    let Some((index, item_id)) = held_offer(&*borrow_state(state)?) else {
        return Ok(false);
    };
    let accepted = match destination {
        Destination::Equipment(slot) => empty_slot_accepts(state, slot, item_id)?,
        _ => true,
    };
    let bought = if accepted && borrow_state(state)?.merchant_frame_open {
        purchase(
            &mut *borrow_state_mut(state)?,
            i64::from(index),
            1,
            destination,
        )
    } else {
        None
    };
    cursor_model::clear(state)?;
    if let Some((changed, currency)) = bought {
        fire_purchase(state, changed, currency)?;
    }
    Ok(true)
}

pub(crate) fn sell_player_bag_slot(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.merchant_frame_open || !CARRIED_BAG_IDS.contains(&slot.0) {
        return Ok(false);
    }
    let sold = sell_stack(&mut sim, slot).is_some();
    drop(sim);
    if sold {
        fire_purchase(state, Changed::Bag(slot.0), false)?;
    }
    Ok(true)
}

pub(crate) fn sell_stack(sim: &mut SimState, slot: (i32, i32)) -> Option<()> {
    let item = sim.bag_items.get(&slot)?;
    let (quantity, price) = sale_value(sim, item)?;
    let balance = sim.player.money.checked_add(i64::try_from(price).ok()?)?;
    let item = sim.inventory_mut().remove_bag_item(slot)?;
    record_sale(sim, item, quantity, price, balance);
    Some(())
}

fn sale_value(sim: &SimState, item: &BagItem) -> Option<(u32, u64)> {
    let info = sim.item_info(item.item_id)?;
    let quantity = u32::try_from(item.stack_count)
        .ok()
        .filter(|&count| count > 0)?;
    let price = u64::from(info.sell_price).checked_mul(u64::from(quantity))?;
    (price > 0).then_some((quantity, price))
}

fn record_sale(sim: &mut SimState, item: BagItem, quantity: u32, price: u64, balance: i64) {
    use super::merchant_buyback::BuybackItem;
    sim.player.money = balance;
    append_sale(
        sim,
        BuybackItem {
            item_id: item.item_id,
            quantity,
            price,
            num_available: -1,
            is_usable: true,
            is_bound: false,
            owned_item: Some(item),
        },
    );
}

/// Retail and Forever `GameCursorDocumentation.lua:102`, and `PickupMerchantItem`. An item
/// that cannot be sold stays on the cursor.
pub(crate) fn sell_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let sold = sell_held_stack(&mut *borrow_state_mut(state)?);
    if let Some(changed) = sold {
        crate::lua_api::globals::inventory_verbs::clear_cursor_payload(state)?;
        fire_purchase(state, changed, false)?;
    }
    Ok(0)
}

fn sell_held_stack(sim: &mut SimState) -> Option<Changed> {
    use crate::lua_api::state_types::{CursorInfo, CursorItemOrigin};
    if !sim.merchant_frame_open {
        return None;
    }
    let CursorInfo::Item { origin, .. } = *sim.cursor_item.as_ref()? else {
        return None;
    };
    let item = crate::c_api::container_inventory::read_cursor_bag_item(sim)?;
    let changed = match origin {
        CursorItemOrigin::Bag { bag, slot }
            if CARRIED_BAG_IDS.contains(&bag) && !is_partial_split(sim, (bag, slot), &item) =>
        {
            Changed::Bag(bag)
        }
        CursorItemOrigin::Equipped { slot } => Changed::Equipment {
            slot,
            occupied: sim.player.equipped_items.contains_key(&slot),
        },
        _ => return None,
    };
    let (quantity, price) = sale_value(sim, &item)?;
    let balance = sim.player.money.checked_add(i64::try_from(price).ok()?)?;
    record_sale(sim, item, quantity, price, balance);
    Some(changed)
}

/// VERIFIED (answer 130): a merchant refuses a part of a stack. The rest of a split stack is
/// still in the source slot. A full stack there is an exchanged one, and not a rest.
fn is_partial_split(sim: &SimState, source: (i32, i32), held: &BagItem) -> bool {
    let is_rest = sim
        .bag_items
        .get(&source)
        .is_some_and(|rest| rest.item_id == held.item_id);
    let full_stack = sim
        .item_info(held.item_id)
        .map_or(1, |item| i64::from(item.stackable.max(1)));
    is_rest && i64::from(held.stack_count) < full_stack
}

fn append_sale(sim: &mut SimState, entry: super::merchant_buyback::BuybackItem) {
    // MerchantFrame.lua displays 12 buyback positions.
    const BUYBACK_SLOTS: usize = 12;
    if sim.merchant_buyback_items.len() >= BUYBACK_SLOTS {
        sim.merchant_buyback_items.remove(0);
    }
    sim.merchant_buyback_items.push(entry);
}

fn buy_back(sim: &mut SimState, index: i64) -> Option<i32> {
    let slot = usize::try_from(index.checked_sub(1)?).ok()?;
    let entry = sim.merchant_buyback_items.get(slot)?.clone();
    let money = u64::try_from(sim.player.money).unwrap_or(0);
    if money < entry.price {
        return None;
    }
    let item = entry.owned_item.unwrap_or(BagItem {
        item_id: entry.item_id,
        stack_count: entry.quantity as i32,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    });
    let bag = sim.inventory_mut().receive_bag_item(item)?;
    sim.player.money -= entry.price as i64;
    sim.merchant_buyback_items.remove(slot);
    Some(bag)
}

fn buyback_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let bag = buy_back(&mut *borrow_state_mut(state)?, index);
    if let Some(bag) = bag {
        fire_purchase(state, Changed::Bag(bag), false)?;
    }
    Ok(0)
}

/// Opens the merchant interaction the original `MerchantFrame` registers with
/// the player-interaction manager (`Enum.PlayerInteractionType.Merchant`).
/// `canRepair` makes it a repair merchant (`CanMerchantRepair`).
fn open_merchant(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
    let merchant = PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|entry| *entry == "Merchant")
        .ok_or_else(|| runtime_error("Enum.PlayerInteractionType.Merchant is not defined"))?
        as i32;
    let can_repair = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    {
        let mut sim = borrow_state_mut(state)?;
        sim.merchant_frame_open = true;
        sim.merchant_repair_capable = can_repair;
        sim.active_player_interactions.insert(merchant);
    }
    publish_merchant_opened(state, merchant)?;
    Ok(0)
}

// Wrath `MerchantFrame.lua:9,25` opens on `MERCHANT_SHOW`. The later clients
// call `MerchantFrame_MerchantShow` from the interaction manager.
fn publish_merchant_opened(state: &mut LuaState, interaction: i32) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return dispatch_event_now(state, "MERCHANT_SHOW", &[]);
    }
    let args = [Val::Num(f64::from(interaction))];
    dispatch_event_now(state, "PLAYER_INTERACTION_MANAGER_FRAME_SHOW", &args)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetMerchantItemCostInfo", get_merchant_item_cost_info)?;
    LuaApiMut::register_function(lua, "GetMerchantItemCostItem", get_merchant_item_cost_item)?;
    LuaApiMut::register_function(lua, "GetMerchantItemMaxStack", get_merchant_item_max_stack)?;
    LuaApiMut::register_function(lua, "BuyMerchantItem", buy_merchant_item)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "SellCursorItem", sell_cursor_item)?;
    }
    LuaApiMut::register_function(lua, "BuybackItem", buyback_item)
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("OpenMerchant", open_merchant)?
        .set_function("AddBuybackItem", super::merchant_buyback::add_buyback_item)
}
