use super::merchant_purchases::{costs, offer};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// name, texture, price, stackCount, numAvailable, isPurchasable, isUsable, extendedCost,
/// currencyID. The offer model has one item per purchase, unlimited stock, no currency
/// eligibility requirement and no offer that sells a currency.
pub fn get_merchant_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let Some((_, item_id, record)) = offer(&*borrow_state(state)?, index) else {
        return Ok(0);
    };
    let item = borrow_state(state)?.item_info(item_id);
    let Some(item) = item else {
        return Ok(0);
    };
    let name = create_string(state, item.name);
    for value in [
        name,
        Val::Num(f64::from(item.icon_file_data_id)),
        Val::Num(record.price as f64),
        Val::Num(1.0),
        Val::Num(-1.0),
        Val::Bool(true),
        Val::Bool(true),
        Val::Bool(!costs(&record).is_empty()),
        Val::Nil,
    ] {
        state.push(value);
    }
    Ok(9)
}
