//! The classic auction house globals (`QueryAuctionItems` and friends) over the
//! shared auction lists. Wrath, Mists, Era and Anniversary publish them.
//! See `docs/specs/classic-auction-house.md`.

mod query;
mod reads;
mod rows;
mod trade;

pub(crate) use trade::use_bag_item;

use crate::c_api::item_spell::classic_item_catalog;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::create_string;
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, Val};

const ITEM_LIST_UPDATE: &str = "AUCTION_ITEM_LIST_UPDATE";
const BIDDER_LIST_UPDATE: &str = "AUCTION_BIDDER_LIST_UPDATE";
const OWNED_LIST_UPDATE: &str = "AUCTION_OWNED_LIST_UPDATE";

/// Item of the row that `GetAuctionItemInfo(list, index)` reads.
pub(crate) fn listed_item_id(sim: &SimState, list: &str, index: i64) -> Option<u32> {
    u32::try_from(rows::row_at(sim, list, index)?.item_id).ok()
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let globals = reads::GLOBALS
        .iter()
        .chain(query::GLOBALS)
        .chain(trade::GLOBALS);
    for &(name, handler) in globals {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    // Wrath publishes its own selector-indexed form from its DBC catalog.
    if classic_item_catalog::catalog().is_some() {
        let name = "GetAuctionItemSubClasses";
        LuaApiMut::register_function(lua, name, reads::get_auction_item_sub_classes)?;
    }
    Ok(())
}

fn number_arg(state: &LuaState, index: i32) -> Option<i64> {
    match stack_val(state, index) {
        Val::Num(number) => Some(number as i64),
        _ => None,
    }
}

fn string_arg(state: &LuaState, index: i32) -> String {
    crate::lua_api::methods::val_to_string(state, stack_val(state, index)).unwrap_or_default()
}

fn push_string(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}
