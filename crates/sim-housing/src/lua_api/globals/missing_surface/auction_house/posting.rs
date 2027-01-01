use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::lua_api::state::SimState;
use sim_inventory::{BagItem, CARRIED_BAG_IDS};

const AUCTION_HOUSE_AUCTION_CREATED: &str = "AUCTION_HOUSE_AUCTION_CREATED";
const AUCTION_CANCELED: &str = "AUCTION_CANCELED";
const OWNED_AUCTIONS_UPDATED: &str = "OWNED_AUCTIONS_UPDATED";

/// Vendor-sell percentage paid as deposit. Multiplied by quantity and
/// duration band to mirror the live client's deposit formula
/// (`AuctionHouseUtil.lua` builds it the same way).
const DEPOSIT_PERCENT: i64 = 15;
const SECONDS_24_HOURS: i64 = 24 * 60 * 60;

/// `Enum.AuctionStatus.Active`: the owned row is eligible for cancellation.
const AUCTION_STATUS_ACTIVE: i32 = 0;
const AUCTION_STATUS_SOLD: i32 = 1;

/// `Enum.AuctionHouseTimeLeftBand.VeryLong`. Fresh posts always start
/// here — 12h/24h/48h durations all sit inside the 12..48h window the
/// VeryLong band spans.
const TIME_LEFT_BAND_VERY_LONG: i32 = 4;

/// 15% of vendor-sell × quantity × duration band, rounded down to copper.
/// Matches the live client's posted-deposit formula closely enough for
/// the sell-frame to display consistent numbers.
fn deposit_for(sim: &SimState, item_id: u32, duration: i32, quantity: i32) -> i64 {
    let Some(item) = sim.item_info(item_id) else {
        return 0;
    };
    let sell_price = item.sell_price as i64;
    let qty = quantity.max(0) as i64;
    let dur = duration.clamp(1, 3) as i64;
    (sell_price * qty * DEPOSIT_PERCENT * dur) / 100
}

/// Maps `Enum.AuctionHouseDuration` (1..3) to seconds. Out-of-range
/// values fall back to the longest duration so a tester passing 0
/// still gets a usable row.
fn time_left_seconds_for_duration(duration: i32) -> i64 {
    match duration {
        1 => SECONDS_12_HOURS,
        2 => SECONDS_24_HOURS,
        _ => SECONDS_48_HOURS,
    }
}

fn next_auction_id(state: &mut LuaState) -> LuaResult<i32> {
    let next = borrow_state(state)?
        .auction_owned
        .iter()
        .map(|row| row.auction_id)
        .max()
        .unwrap_or(0)
        + 1;
    Ok(next)
}

fn dispatch_owned_auctions_updated(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, OWNED_AUCTIONS_UPDATED, &[])
}

fn dispatch_auction_created(state: &mut LuaState, auction_id: i32) -> LuaResult<()> {
    dispatch_event_now(
        state,
        AUCTION_HOUSE_AUCTION_CREATED,
        &[Val::Num(auction_id as f64)],
    )
}

fn dispatch_auction_canceled(state: &mut LuaState, auction_id: i32) -> LuaResult<()> {
    dispatch_event_now(state, AUCTION_CANCELED, &[Val::Num(auction_id as f64)])
}

/// Read a nilable copper amount. `bid?`/`buyout?` slots default to 0
/// when the addon omits them (matches the live client treating
/// `nil`/`0` as "no bid set").
fn read_optional_money_arg(state: &mut LuaState, slot: i32) -> LuaResult<i64> {
    Ok(match Val::from_stack(state, slot)? {
        Val::Num(n) => n as i64,
        _ => 0,
    })
}

/// Captures the per-listing inputs `PostItem`/`PostCommodity` collect
/// from the Lua stack so the shared finalize path stays under the
/// param-overload threshold.
struct PostListingContext {
    item_id: u32,
    duration: i32,
    quantity: i32,
    bid_amount: i64,
    buyout_amount: i64,
    deposit: i64,
}

/// Build + append a fresh `OwnedAuction`, deduct the deposit, fire the
/// pair of post-listing events, and clear the in-flight quote. Shared
/// between `PostItem`/`PostCommodity` and their `Confirm*` siblings.
fn finalize_owned_auction_post(
    state: &mut LuaState,
    source: (i32, i32),
    ctx: &PostListingContext,
) -> LuaResult<()> {
    let auction_id = next_auction_id(state)?;
    let posted = settle_owned_auction_post(&mut *borrow_state_mut(state)?, source, ctx, auction_id);
    if !posted {
        return dispatch_event_now(state, "AUCTION_HOUSE_POST_ERROR", &[]);
    }
    crate::c_api::new_items::publish_bag_receipt(state, source.0)?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    dispatch_auction_created(state, auction_id)?;
    dispatch_owned_auctions_updated(state)
}

fn settle_owned_auction_post(
    sim: &mut SimState,
    source: (i32, i32),
    ctx: &PostListingContext,
    auction_id: i32,
) -> bool {
    let has_funds = sim.player.money >= ctx.deposit;
    if !has_funds || ctx.quantity <= 0 || ctx.bid_amount < 0 || ctx.buyout_amount < 0 {
        return false;
    }
    let Some(item) = take_posted_quantity(sim, source, ctx.quantity) else {
        return false;
    };
    sim.player.money -= ctx.deposit;
    sim.auction_posted_items.insert(auction_id, item);
    let row = build_owned_auction_row(sim, auction_id, ctx);
    sim.auction_owned.push(row);
    index_owned_listing(sim, auction_id, ctx);
    sim.auction_sell_quote = None;
    true
}

fn index_owned_listing(sim: &mut SimState, auction_id: i32, ctx: &PostListingContext) {
    sim.auction_index.insert(
        i64::from(auction_id),
        AuctionRowInfo {
            owner: sim.player.name.clone(),
            bid_amount: ctx.bid_amount,
            buyout_amount: ctx.buyout_amount,
            deposit: ctx.deposit,
            consortium_cut: 0,
        },
    );
}

fn postable_stack(sim: &SimState, source: (i32, i32)) -> Option<&BagItem> {
    if !CARRIED_BAG_IDS.contains(&source.0)
        || !(1..=sim.inventory().bag_num_slots(source.0)).contains(&source.1)
    {
        return None;
    }
    sim.bag_items.get(&source)
}

fn take_posted_quantity(sim: &mut SimState, source: (i32, i32), quantity: i32) -> Option<BagItem> {
    postable_stack(sim, source)?;
    let item = sim.bag_items.get_mut(&source)?;
    if item.stack_count < quantity {
        return None;
    }
    if item.stack_count == quantity {
        return sim.inventory_mut().remove_bag_item(source);
    }
    item.stack_count -= quantity;
    Some(BagItem {
        stack_count: quantity,
        owned_identity: None,
        ..item.clone()
    })
}

fn build_owned_auction_row(
    sim: &SimState,
    auction_id: i32,
    ctx: &PostListingContext,
) -> OwnedAuction {
    let item_level = sim
        .item_info(ctx.item_id)
        .map(|item| item.item_level as i32)
        .unwrap_or(0);
    OwnedAuction {
        auction_id,
        item_id: ctx.item_id as i32,
        item_level,
        quantity: ctx.quantity,
        bid_amount: ctx.bid_amount,
        buyout_amount: ctx.buyout_amount,
        status: AUCTION_STATUS_ACTIVE,
        time_left: TIME_LEFT_BAND_VERY_LONG,
        time_left_seconds: time_left_seconds_for_duration(ctx.duration),
    }
}

/// Read the posted prices, with commodity buyout extended to the whole stack.
fn bid_and_buyout(
    state: &mut LuaState,
    kind: AuctionSellQuoteKind,
    quantity: i32,
) -> LuaResult<(i64, i64)> {
    let price = read_optional_money_arg(state, 4)?;
    match kind {
        AuctionSellQuoteKind::Item => Ok((price, read_optional_money_arg(state, 5)?)),
        AuctionSellQuoteKind::Commodity => Ok((0, price.saturating_mul(i64::from(quantity)))),
    }
}

/// Local posts settle immediately; native settlement timing is unknown (R88h153).
fn post_listing(state: &mut LuaState, kind: AuctionSellQuoteKind) -> LuaResult<()> {
    let location = Val::from_stack(state, 1)?;
    let source = read_numeric_item_slot(state, location);
    let Some(ItemSlot::Bag(bag, slot)) = source else {
        return Ok(());
    };
    let Some(item_id) = extract_item_id_from_location(state, location) else {
        return Ok(());
    };
    let duration = i32::from_stack(state, 2)?;
    let quantity = i32::from_stack(state, 3)?;
    let (bid_amount, buyout_amount) = bid_and_buyout(state, kind, quantity)?;
    let ctx = PostListingContext {
        item_id,
        duration,
        quantity,
        bid_amount,
        buyout_amount,
        deposit: deposit_for(&*borrow_state(state)?, item_id, duration, quantity),
    };
    finalize_owned_auction_post(state, (bag, slot), &ctx)
}

fn post_without_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    // AuctionHouseDocumentation: PostItem/PostCommodity return needsConfirmation.
    state.push(Val::Bool(false));
    Ok(1)
}

/// INFERRED local settlement of a supplied row. It has no local escrow payload.
/// R88h156: the original view has no canceled row status; `Sold` is a sale.
fn cancel_supplied_auction(state: &LuaState, auction_id: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = sim
        .auction_owned
        .iter()
        .position(|row| row.auction_id == auction_id && row.status == AUCTION_STATUS_ACTIVE)
    else {
        return Ok(false);
    };
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        // INFERRED R88h226: refresh without a sold row or remote settlement.
        sim.auction_owned.remove(index);
        sim.auction_index.remove(&i64::from(auction_id));
    } else {
        preserve_legacy_cancel_settlement(&mut sim, index);
    }
    Ok(true)
}

fn preserve_legacy_cancel_settlement(sim: &mut SimState, index: usize) {
    let row = &mut sim.auction_owned[index];
    row.status = AUCTION_STATUS_SOLD;
    let fee = cancel_cost_for_buyout(row.buyout_amount);
    sim.player.money += (row.bid_amount - fee).max(0);
}

pub fn c_auction_house_calculate_item_deposit(state: &mut LuaState) -> LuaResult<u32> {
    let location = Val::from_stack(state, 1)?;
    let duration = i32::from_stack(state, 2)?;
    let quantity = i32::from_stack(state, 3)?;
    let Some(item_id) = extract_item_id_from_location(state, location) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let deposit = deposit_for(&*borrow_state(state)?, item_id, duration, quantity);
    state.push(Val::Num(deposit as f64));
    Ok(1)
}

pub fn c_auction_house_calculate_commodity_deposit(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    let duration = i32::from_stack(state, 2)?;
    let quantity = i32::from_stack(state, 3)?;
    let deposit = deposit_for(&*borrow_state(state)?, item_id as u32, duration, quantity);
    state.push(Val::Num(deposit as f64));
    Ok(1)
}

pub fn c_auction_house_post_item(state: &mut LuaState) -> LuaResult<u32> {
    post_listing(state, AuctionSellQuoteKind::Item)?;
    post_without_confirmation(state)
}

pub fn c_auction_house_post_commodity(state: &mut LuaState) -> LuaResult<u32> {
    post_listing(state, AuctionSellQuoteKind::Commodity)?;
    post_without_confirmation(state)
}

pub fn c_auction_house_confirm_post_item(state: &mut LuaState) -> LuaResult<u32> {
    post_listing(state, AuctionSellQuoteKind::Item)?;
    Ok(0)
}

pub fn c_auction_house_confirm_post_commodity(state: &mut LuaState) -> LuaResult<u32> {
    post_listing(state, AuctionSellQuoteKind::Commodity)?;
    Ok(0)
}

pub fn c_auction_house_cancel_sell(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.auction_sell_quote = None;
    Ok(0)
}

pub fn c_auction_house_cancel_auction(state: &mut LuaState) -> LuaResult<u32> {
    let auction_id = i32::from_stack(state, 1)?;
    if let Some(bag) = cancel_local_listing(state, auction_id)? {
        crate::c_api::new_items::publish_bag_receipt(state, bag)?;
    } else if borrow_state(state)?
        .auction_posted_items
        .contains_key(&auction_id)
    {
        return Ok(0);
    } else if !cancel_supplied_auction(state, auction_id)? {
        return Ok(0);
    }
    dispatch_auction_canceled(state, auction_id)?;
    dispatch_owned_auctions_updated(state)?;
    Ok(0)
}

fn cancel_local_listing(state: &mut LuaState, auction_id: i32) -> LuaResult<Option<i32>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(item) = sim.auction_posted_items.get(&auction_id).cloned() else {
        return Ok(None);
    };
    let Some(bag) = sim.inventory_mut().receive_bag_item(item) else {
        return Ok(None);
    };
    sim.auction_posted_items.remove(&auction_id);
    sim.auction_owned.retain(|row| row.auction_id != auction_id);
    sim.auction_index.remove(&i64::from(auction_id));
    Ok(Some(bag))
}
