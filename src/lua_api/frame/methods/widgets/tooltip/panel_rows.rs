use super::merchant_loot::row_argument;
use super::merchant_loot::show_item;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::legacy_auction::listed_item_id;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_frames::lua_api::frame::methods::widgets::tooltip::panel_rows::MISTS_METHODS;
use sim_frames::lua_api::frame::methods::widgets::tooltip::panel_rows::set_auction_sell_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::panel_rows::set_currency_by_id;
use sim_frames::lua_api::frame::methods::widgets::tooltip::panel_rows::set_guild_bank_item;

const AUCTION_METHODS: &[(&str, RustFn)] = &[
    ("SetAuctionItem", set_auction_item),
    ("SetAuctionSellItem", set_auction_sell_item),
];

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in AUCTION_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    if !ACTIVE.is_vanilla_client() {
        table_set_rust_fn(state, metatable, "SetGuildBankItem", set_guild_bank_item)?;
    }
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetCurrencyByID", set_currency_by_id)?;
    }
    if ACTIVE == ClientProfile::Mists {
        for (name, func) in MISTS_METHODS {
            table_set_rust_fn(state, metatable, name, *func)?;
        }
    }
    Ok(())
}

fn set_auction_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let list = String::from_stack(state, 2)?;
    let index = row_argument(state, 3)?;
    let item_id = listed_item_id(&*borrow_state(state)?, &list, index);
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}
