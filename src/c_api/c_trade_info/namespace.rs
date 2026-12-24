//! The `C_TradeInfo` table. Wrath has the global functions only.

use super::pickup_trade_money;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
use rilua::vm::table::Table;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let trade_info = ensure_namespace(state, "C_TradeInfo")?;
    table_set_rust_fn_static(state, trade_info, "PickupTradeMoney", pickup_trade_money)?;
    #[cfg(modern_retail_api)]
    register_warning_getters(state, trade_info)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_warning_getters(state: &mut LuaState, trade_info: GcRef<Table>) -> LuaResult<()> {
    // VERIFIED — the Retail getters read the same client-local warning value.
    // INFERRED (R88co) — C_TradeInfo shares C_SecureTransfer's Rust warning input.
    table_set_rust_fn_static(
        state,
        trade_info,
        "ShouldShowTradeOfferWarning",
        crate::c_api::secure_transfer::should_show_trade_offer_warning,
    )
}
