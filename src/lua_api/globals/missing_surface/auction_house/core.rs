//! `C_AuctionHouse` probe surface backed by
//! `SimState.auction_browse_results` + `auction_replicate_items`.
//!
//! Migrates 3 entries off the namespace stub tables:
//!
//! - `C_AuctionHouse.GetAuctionItemSubClasses(classID)` — returns the
//!   subclass id array for an item class. Mists, Era and Anniversary
//!   use their client rows, the others the standard retail ranges;
//!   unknown class ids return an empty array.
//! - `C_AuctionHouse.GetReplicateItemInfo(index)` — returns the
//!   7-tuple row from `auction_replicate_items` for a 0-based index
//!   (retail uses 0-based indexing here), or nothing out of range.
//! - `C_AuctionHouse.GetBrowseResults()` — returns an array of
//!   `BrowseResultInfo` tables (itemKey, minPrice, totalQuantity,
//!   containsOwnerItem, appearanceLink nilable).

use super::super::{ensure_namespace, set_table_array};
use crate::c_api::item_spell::classic_item_catalog;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::vm::{gc::arena::GcRef, table::Table};
use rilua::{LuaResult, Val};
use sim_housing::lua_api::globals::missing_surface::auction_house::core::AuctionHouseMethod;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_calculate_commodity_deposit;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_calculate_item_deposit;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_cancel_auction;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_cancel_sell;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_close_auction_house;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_confirm_post_commodity;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_confirm_post_item;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_favorites_are_available;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_available_post_count;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_bid_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_bid_type;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_browse_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_cancel_cost;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_commodity_search_result_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_commodity_search_results_quantity;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_extra_browse_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_filter_groups;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_commodity_status;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_key_from_item;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_key_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_key_required_level;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_search_result_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_item_search_results_quantity;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_bid_item_bid;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_bid_item_buyout;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_commodity_search_result_price;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_item_search_result_bid;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_item_search_result_buyout;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_owned_auction_bid;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_max_owned_auction_buyout;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_bid_types;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_bids;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_commodity_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_item_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_owned_auction_types;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_num_owned_auctions;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_owned_auction_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_owned_auction_type;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_replicate_item_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_get_time_left_band_info;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_favorites;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_full_bid_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_full_browse_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_full_commodity_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_full_item_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_full_owned_auction_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_max_favorites;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_has_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_is_favorite_item;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_is_sell_item_valid;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_is_throttled_message_system_ready;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_make_item_key;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_post_commodity;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_post_item;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_query_bids;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_query_owned_auctions;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_refresh_commodity_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_refresh_item_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_request_more_browse_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_request_more_commodity_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_request_more_item_search_results;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_search_for_favorites;
#[cfg(modern_retail_api)]
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_search_for_item_keys;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_send_browse_query;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_send_search_query;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_send_sell_search_query;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_set_favorite_item;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_should_auto_populate_price;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::c_auction_house_supports_copper_values;
#[cfg(modern_retail_api)]
use sim_housing::lua_api::globals::missing_surface::auction_house::core::sample_item_link;
use sim_housing::lua_api::globals::missing_surface::auction_house::core::standard_subclass_count;

#[path = "purchases.rs"]
mod purchases;

include!("registry_and_rows.rs");
