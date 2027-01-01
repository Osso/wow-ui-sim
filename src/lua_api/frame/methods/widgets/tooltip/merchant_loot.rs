use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::merchant_purchases::{Cost, costs, offer};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::position;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::row_argument;
use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::set_buyback_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::set_loot_currency;
use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::set_loot_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::set_loot_roll_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::show_currency;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::show_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::merchant_loot::show_row;

const METHODS: &[(&str, RustFn)] = &[
    ("SetBuybackItem", set_buyback_item),
    ("SetLootItem", set_loot_item),
    ("SetLootRollItem", set_loot_roll_item),
    ("SetMerchantCostItem", set_merchant_cost_item),
    ("SetMerchantItem", set_merchant_item),
];

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    // The 3.3.5a loot window has no currency slot.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetLootCurrency", set_loot_currency)?;
    }
    Ok(())
}

fn set_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        offer(sim, row).map(|(_, item_id, _)| item_id)
    })
}

/// `SetMerchantCostItem(row, ordinal)`: one part of the extended cost, in the ordinal
/// order of `GetMerchantItemCostItem`. The currency builder runs no `OnTooltipSetItem`.
fn set_merchant_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = row_argument(state, 2)?;
    let ordinal = row_argument(state, 3)?;
    let cost = merchant_cost(&*borrow_state(state)?, row, ordinal);
    match cost {
        Some(Cost::Item(item_id, _)) => {
            show_item(state, tooltip_id, item_id)?;
        }
        Some(Cost::Currency(currency_id, _)) => {
            show_currency(state, tooltip_id, f64::from(currency_id), None)?;
        }
        None => {}
    }
    Ok(0)
}

fn merchant_cost(sim: &SimState, row: i64, ordinal: i64) -> Option<Cost> {
    let (_, _, record) = offer(sim, row)?;
    costs(&record).get(position(ordinal)?).copied()
}
