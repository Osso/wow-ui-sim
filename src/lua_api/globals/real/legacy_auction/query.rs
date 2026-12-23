//! Browse queries, list refreshes and sort order of the classic auction frames.

use super::rows::LegacyRow;
use super::{BIDDER_LIST_UPDATE, ITEM_LIST_UPDATE, OWNED_LIST_UPDATE};
use super::{number_arg, push_string, string_arg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{LegacyAuctionCategory, LegacyAuctionQuery, LegacyAuctionSort};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub(super) const GLOBALS: &[(&str, RustFn)] = &[
    ("QueryAuctionItems", query_auction_items),
    ("GetBidderAuctionItems", get_bidder_auction_items),
    ("GetOwnerAuctionItems", get_owner_auction_items),
    ("SortAuctionClearSort", sort_auction_clear_sort),
    ("SortAuctionSetSort", sort_auction_set_sort),
    ("SortAuctionApplySort", sort_auction_apply_sort),
    ("GetAuctionSort", get_auction_sort),
    ("SetAuctionsTabShowing", set_auctions_tab_showing),
    ("CloseAuctionHouse", close_auction_house),
];

/// Whether the browse query accepts the row.
pub(super) fn matches(request: &LegacyAuctionQuery, player_level: i32, row: &LegacyRow) -> bool {
    let item = row.item();
    let name = item.map_or("", |item| item.name).to_lowercase();
    let text = request.text.to_lowercase();
    let name_matches = if request.exact_match && !text.is_empty() {
        name == text
    } else {
        name.contains(&text)
    };
    let level = item.map_or(0, |item| i32::from(item.required_level));
    let level_matches = (request.min_level == 0 || level >= request.min_level)
        && (request.max_level == 0 || level <= request.max_level);
    let usable = !request.usable_only || level <= player_level;
    let quality = item.map_or(0, |item| i32::from(item.quality));
    let category = request.categories.is_empty()
        || (request.categories.iter()).any(|category| in_category(*category, row));
    name_matches && level_matches && usable && quality >= request.min_quality && category
}

fn in_category(category: LegacyAuctionCategory, row: &LegacyRow) -> bool {
    let Some(item) = row.item() else {
        return false;
    };
    item.item_class == Some(category.class_id)
        && category
            .subclass_id
            .is_none_or(|subclass| item.item_subclass == Some(subclass))
        && category
            .inventory_type
            .is_none_or(|slot| item.inventory_type == slot)
}

fn query_auction_items(state: &mut LuaState) -> LuaResult<u32> {
    let request = read_query(state);
    borrow_state_mut(state)?.legacy_auction.query = Some(request);
    dispatch_event_now(state, ITEM_LIST_UPDATE, &[])?;
    Ok(0)
}

/// Lua truth of a checkbox value: `1`/`0` and booleans both occur.
fn flag_arg(state: &LuaState, index: i32) -> bool {
    match stack_val(state, index) {
        Val::Bool(flag) => flag,
        Val::Num(number) => number != 0.0,
        _ => false,
    }
}

/// `name, minLevel, maxLevel`, shared by both argument orders.
fn read_name_and_levels(state: &LuaState) -> LegacyAuctionQuery {
    LegacyAuctionQuery {
        text: string_arg(state, 1),
        min_level: number_arg(state, 2).unwrap_or(0) as i32,
        max_level: number_arg(state, 3).unwrap_or(0) as i32,
        ..Default::default()
    }
}

fn page_arg(state: &LuaState, index: i32) -> usize {
    usize::try_from(number_arg(state, index).unwrap_or(0)).unwrap_or(0)
}

/// Wrath: `..., invTypeIndex, classIndex, subClassIndex, page, isUsable, quality`.
#[cfg(feature = "client-wrath")]
fn read_query(state: &mut LuaState) -> LegacyAuctionQuery {
    use crate::lua_api::globals::real::wrath_auction_catalog::query_categories;
    let inventory_index = number_arg(state, 4);
    let class_index = number_arg(state, 5);
    let subclass_index = number_arg(state, 6);
    LegacyAuctionQuery {
        categories: query_categories(class_index, subclass_index, inventory_index),
        page: page_arg(state, 7),
        usable_only: flag_arg(state, 8),
        min_quality: number_arg(state, 9).unwrap_or(0) as i32,
        ..read_name_and_levels(state)
    }
}

/// Mists and Era: `..., page, usable, quality, getAll, exactMatch, filterData`.
#[cfg(not(feature = "client-wrath"))]
fn read_query(state: &mut LuaState) -> LegacyAuctionQuery {
    LegacyAuctionQuery {
        categories: read_filter_data(state, stack_val(state, 9)),
        page: page_arg(state, 4),
        usable_only: flag_arg(state, 5),
        min_quality: number_arg(state, 6).unwrap_or(0) as i32,
        get_all: flag_arg(state, 7),
        exact_match: flag_arg(state, 8),
        ..read_name_and_levels(state)
    }
}

/// `filterData`: `{ {classID=, subClassID=, inventoryType=}, ... }`.
#[cfg(not(feature = "client-wrath"))]
fn read_filter_data(state: &mut LuaState, filter_data: Val) -> Vec<LegacyAuctionCategory> {
    use crate::lua_api::methods::table_get;
    let Val::Table(table_ref) = filter_data else {
        return Vec::new();
    };
    let rows = match state.gc.tables.get(table_ref) {
        Some(table) => table.array_slice().to_vec(),
        None => return Vec::new(),
    };
    let mut categories = Vec::new();
    for row in rows {
        let mut field = |key: &'static str| match table_get(state, row, key) {
            Val::Num(number) => u8::try_from(number as i64).ok(),
            _ => None,
        };
        if let Some(class_id) = field("classID") {
            categories.push(LegacyAuctionCategory {
                class_id,
                subclass_id: field("subClassID"),
                inventory_type: field("inventoryType"),
            });
        }
    }
    categories
}

fn get_bidder_auction_items(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, BIDDER_LIST_UPDATE, &[])?;
    Ok(0)
}

fn get_owner_auction_items(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, OWNED_LIST_UPDATE, &[])?;
    Ok(0)
}

fn sort_auction_clear_sort(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    borrow_state_mut(state)?.legacy_auction.sorts.remove(&list);
    Ok(0)
}

fn sort_auction_set_sort(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let column = string_arg(state, 2);
    let reverse = flag_arg(state, 3);
    let mut sim = borrow_state_mut(state)?;
    let sorts = sim.legacy_auction.sorts.entry(list).or_default();
    sorts.retain(|sort| sort.column != column);
    sorts.push(LegacyAuctionSort { column, reverse });
    Ok(0)
}

fn sort_auction_apply_sort(state: &mut LuaState) -> LuaResult<u32> {
    let event = match string_arg(state, 1).as_str() {
        "owner" => OWNED_LIST_UPDATE,
        "bidder" => BIDDER_LIST_UPDATE,
        _ => ITEM_LIST_UPDATE,
    };
    dispatch_event_now(state, event, &[])?;
    Ok(0)
}

/// `column, reverse` of the criterion at `index`, 1 being the primary one.
fn get_auction_sort(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let index = number_arg(state, 2).unwrap_or(1);
    let Some(depth) = usize::try_from(index).ok().and_then(|i| i.checked_sub(1)) else {
        return Ok(0);
    };
    let sort = (borrow_state(state)?.legacy_auction.sorts.get(&list))
        .and_then(|sorts| sorts.iter().rev().nth(depth).cloned());
    let Some(sort) = sort else {
        return Ok(0);
    };
    push_string(state, &sort.column);
    state.push(Val::Bool(sort.reverse));
    Ok(2)
}

fn set_auctions_tab_showing(state: &mut LuaState) -> LuaResult<u32> {
    let showing = flag_arg(state, 1);
    borrow_state_mut(state)?.legacy_auction.auctions_tab_showing = showing;
    Ok(0)
}

/// No auctioneer session is modeled, so there is nothing to close.
fn close_auction_house(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
