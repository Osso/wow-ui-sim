//! Row, selection and sell-slot queries of the classic auction frames.

use super::rows::{self, LegacyRow};
use super::{number_arg, push_string, string_arg};
use crate::c_api::item_spell::classic_item_catalog;
use crate::c_api::item_spell::{item_guid_for_bag_slot, item_link_for_id};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

/// `AuctionHouse` deposit rate of a faction house. The neutral house uses 25;
/// the simulator models no neutral auctioneer.
const DEPOSIT_RATE: u32 = 5;
/// The auction length that costs one times the deposit rate.
/// VERIFIED on Mists: 720 at classic expansion level 0, else 240. INFERRED that
/// Era and Anniversary take the level 0 branch.
const MINUTES_PER_DEPOSIT_STEP: f32 = match ACTIVE {
    ClientProfile::Era | ClientProfile::Anniversary => 720.0,
    _ => 240.0,
};

pub(super) const GLOBALS: &[(&str, RustFn)] = &[
    ("IsUsingLegacyAuctionClient", is_using_legacy_auction_client),
    ("CanSendAuctionQuery", can_send_auction_query),
    ("GetNumAuctionItems", get_num_auction_items),
    ("GetAuctionItemInfo", get_auction_item_info),
    ("GetAuctionItemTimeLeft", get_auction_item_time_left),
    ("GetAuctionItemLink", get_auction_item_link),
    (
        "GetAuctionItemBattlePetInfo",
        get_auction_item_battle_pet_info,
    ),
    ("GetSelectedAuctionItem", get_selected_auction_item),
    ("SetSelectedAuctionItem", set_selected_auction_item),
    ("GetAuctionSellItemInfo", get_auction_sell_item_info),
    ("CanCancelAuction", can_cancel_auction),
    ("GetAuctionDeposit", get_auction_deposit),
    ("CalculateAuctionDeposit", calculate_auction_deposit),
];

/// The subclass IDs the classic auction house lists under a class.
pub(super) fn get_auction_item_sub_classes(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(catalog), Some(class_id)) = (classic_item_catalog::catalog(), number_arg(state, 1))
    else {
        return Ok(0);
    };
    let mut count = 0;
    for subclass_id in catalog.auction_subclasses(class_id as i32) {
        state.push(Val::Num(f64::from(subclass_id)));
        count += 1;
    }
    Ok(count)
}

fn is_using_legacy_auction_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn can_send_auction_query(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// `numBatchAuctions, totalAuctions`.
fn get_num_auction_items(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let (shown, total) = {
        let sim = borrow_state(state)?;
        // Outside Wrath, a list without rows reports the supplied item IDs.
        let bare_items = ACTIVE != ClientProfile::Wrath
            && list == "list"
            && sim.auction_browse_results.is_empty();
        if bare_items {
            (
                sim.auction_browse_items.len(),
                sim.auction_browse_items.len(),
            )
        } else {
            let (rows, total) = rows::listing(&sim, &list);
            (rows.len(), total)
        }
    };
    state.push(Val::Num(shown as f64));
    state.push(Val::Num(total as f64));
    Ok(2)
}

fn argument_row(state: &LuaState) -> LuaResult<Option<LegacyRow>> {
    let list = string_arg(state, 1);
    let Some(index) = number_arg(state, 2) else {
        return Ok(None);
    };
    Ok(rows::row_at(&*borrow_state(state)?, &list, index))
}

fn get_auction_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = argument_row(state)? else {
        return Ok(0);
    };
    let player_level = borrow_state(state)?.player.level;
    let level = push_item_fields(state, &row, player_level);
    state.push(Val::Num(level));
    if ACTIVE == ClientProfile::Wrath {
        push_wrath_prices(state, &row);
        return Ok(13);
    }
    push_string(state, "REQ_LEVEL_ABBR");
    push_classic_prices(state, &row);
    Ok(18)
}

/// Pushes `name, texture, count, quality, canUse` and returns the required level.
fn push_item_fields(state: &mut LuaState, row: &LegacyRow, player_level: i32) -> f64 {
    let item = row.item;
    push_item_name(state, item, row.item_id);
    let icon = borrow_state(state).map_or(134400, |sim| sim.shown_item_icon(row.item_id as u32));
    push_texture(state, icon);
    state.push(Val::Num(f64::from(row.quantity)));
    state.push(Val::Num(item.map_or(0.0, |item| f64::from(item.quality))));
    let level = item.map_or(0, |item| i32::from(item.required_level));
    let usable = level <= player_level;
    state.push(match (ACTIVE, usable) {
        (ClientProfile::Wrath, true) => Val::Num(1.0),
        (ClientProfile::Wrath, false) => Val::Nil,
        _ => Val::Bool(usable),
    });
    f64::from(level)
}

/// `minBid, minIncrement, buyout, bidAmount, highBidder, owner, saleStatus`.
fn push_wrath_prices(state: &mut LuaState, row: &LegacyRow) {
    push_prices(state, row);
    state.push(if row.high_bidder {
        Val::Num(1.0)
    } else {
        Val::Nil
    });
    push_string(state, row.owner.as_deref().unwrap_or("Player"));
    state.push(Val::Num(f64::from(row.sale_status)));
}

/// The 3.4 and later tail: bidder and owner full names, item ID, `hasAllInfo`.
fn push_classic_prices(state: &mut LuaState, row: &LegacyRow) {
    push_prices(state, row);
    state.push(Val::Bool(row.high_bidder));
    state.push(Val::Nil);
    let owner = row.owner.as_deref().unwrap_or("Player");
    push_string(state, owner);
    push_string(state, owner);
    state.push(Val::Num(f64::from(row.sale_status)));
    state.push(Val::Num(f64::from(row.item_id)));
    state.push(Val::Bool(true));
}

fn push_prices(state: &mut LuaState, row: &LegacyRow) {
    for price in [row.min_bid, row.min_increment, row.buyout, row.bid] {
        state.push(Val::Num(price as f64));
    }
}

fn push_item_name(state: &mut LuaState, item: Option<&ItemInfo>, item_id: i32) {
    match item {
        Some(item) => push_string(state, item.name),
        None => push_string(state, &format!("Item {item_id}")),
    }
}

fn get_auction_item_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let time_left = argument_row(state)?.map_or(0, |row| row.time_left);
    state.push(Val::Num(f64::from(time_left)));
    Ok(1)
}

fn get_auction_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let row = argument_row(state)?;
    let link = row.and_then(|row| {
        let sim = borrow_state(state).ok()?;
        item_link_for_id(&sim, row.item_id as u32)
    });
    match link {
        Some(link) => push_string(state, &link),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_auction_item_battle_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

fn get_selected_auction_item(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let selected = {
        let sim = borrow_state(state)?;
        match list.as_str() {
            "list" => sim.selected_auction_list,
            "owner" => sim.selected_auction_owner,
            "bidder" => sim.selected_auction_bidder,
            _ => 0,
        }
    };
    state.push(Val::Num(f64::from(selected)));
    Ok(1)
}

fn set_selected_auction_item(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let selected = number_arg(state, 2).unwrap_or(0) as i32;
    let mut sim = borrow_state_mut(state)?;
    match list.as_str() {
        "list" => sim.selected_auction_list = selected,
        "owner" => sim.selected_auction_owner = selected,
        "bidder" => sim.selected_auction_bidder = selected,
        _ => {}
    }
    Ok(0)
}

fn get_auction_sell_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(sell_item) = borrow_state(state)?.auction_sell_item.clone() else {
        return Ok(push_empty_sell_item(state));
    };
    let item = borrow_state(state)?.item_info(sell_item.item_id);
    let count = f64::from(sell_item.stack_count);
    let sell_price = item.map_or(0.0, |item| f64::from(item.sell_price));
    push_item_name(state, item, sell_item.item_id as i32);
    let icon = borrow_state(state)?.shown_item_icon(sell_item.item_id);
    push_texture(state, icon);
    state.push(Val::Num(count));
    state.push(Val::Num(item.map_or(0.0, |item| f64::from(item.quality))));
    state.push(Val::Bool(true));
    for value in [sell_price, sell_price, count, count] {
        state.push(Val::Num(value));
    }
    state.push(Val::Num(f64::from(sell_item.item_id)));
    if ACTIVE == ClientProfile::Wrath {
        return Ok(10);
    }
    // VERIFIED consumer: Classic/Blizzard_AuctionUI.lua:2303 reads the item GUID after the item ID.
    // The item has no bag slot now, so its GUID names slot 0, which no bag has.
    let guid = create_string(state, &item_guid_for_bag_slot(0, 0, sell_item.item_id));
    state.push(guid);
    Ok(11)
}

/// `NEW_AUCTION_UPDATE` reads these after the item leaves the slot: the Wrath
/// frame indexes `ITEM_QUALITY_COLORS[quality]`, which starts at -1, and states
/// that `totalCount` is 0 then. The other values are INFERRED.
fn push_empty_sell_item(state: &mut LuaState) -> u32 {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Num(-1.0));
    state.push(Val::Nil);
    for _ in 0..4 {
        state.push(Val::Num(0.0));
    }
    9
}

fn can_cancel_auction(state: &mut LuaState) -> LuaResult<u32> {
    let index = number_arg(state, 1).unwrap_or(0);
    let can_cancel = rows::row_at(&*borrow_state(state)?, "owner", index)
        .is_some_and(|row| row.sale_status == 0);
    state.push(Val::Bool(can_cancel));
    Ok(1)
}

/// Auction length of duration index 1, 2 or 3.
pub(super) fn duration_hours(duration: i64) -> i64 {
    match duration {
        1 => 12,
        2 => 24,
        _ => 48,
    }
}

pub(super) fn sell_price(sim: &SimState, item_id: u32) -> u32 {
    sim.item_info(item_id).map_or(0, |item| item.sell_price)
}

/// The deposit of one stack. VERIFIED on Mists:
/// `trunc(f32(u32(count * sellPrice * rate) / 100) * (minutes / step))`,
/// without a minimum. INFERRED on the other clients.
pub(super) fn stack_deposit(duration: i64, sell_price: u32, count: i64) -> i64 {
    let value = (count.max(0) as u32)
        .wrapping_mul(sell_price)
        .wrapping_mul(DEPOSIT_RATE);
    let minutes = duration_hours(duration) * 60;
    let factor = minutes as f32 / MINUTES_PER_DEPOSIT_STEP;
    i64::from(((value / 100) as f32 * factor) as u32)
}

fn push_deposit(state: &mut LuaState, count: i64, stacks: i64) -> LuaResult<u32> {
    let duration = number_arg(state, 1).unwrap_or(1).clamp(1, 3);
    let vendor_price = {
        let sim = borrow_state(state)?;
        let item = sim.auction_sell_item.as_ref();
        item.map_or(0, |item| sell_price(&sim, item.item_id))
    };
    let deposit = stack_deposit(duration, vendor_price, count).saturating_mul(stacks.max(0));
    state.push(Val::Num(deposit as f64));
    Ok(1)
}

/// `duration, minBid, buyoutPrice, stackSize, numStacks`; the prices do not
/// change the deposit.
fn get_auction_deposit(state: &mut LuaState) -> LuaResult<u32> {
    let count = number_arg(state, 4).unwrap_or(1);
    let stacks = number_arg(state, 5).unwrap_or(1);
    push_deposit(state, count, stacks)
}

/// VERIFIED on Mists: a stub without return values. The Wrath UI shows the
/// result of `(duration, count)`, so Wrath computes it (INFERRED).
fn calculate_auction_deposit(state: &mut LuaState) -> LuaResult<u32> {
    if ACTIVE != ClientProfile::Wrath {
        return Ok(0);
    }
    let count = match number_arg(state, 2) {
        Some(count) => count,
        None => borrow_state(state)?
            .auction_sell_item
            .as_ref()
            .map_or(0, |item| i64::from(item.stack_count)),
    };
    push_deposit(state, count, 1)
}
