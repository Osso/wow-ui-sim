//! R80: host-supplied ordinary item stat amounts and producer metadata; R88aw: bag-item status snapshots.
//! Native item-mod amount calculation and calculated SellPrice values remain UNKNOWN.

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub use sim_base::c_api::item_tooltip::ItemTooltipInput;
pub use sim_base::c_api::item_tooltip::ItemTooltipStat;
pub use sim_base::c_api::item_tooltip::SellPriceStatusInput;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !ACTIVE.uses_retail_model() {
        return Ok(builder);
    }
    builder.set_function(
        "SetItemTooltipSellPriceQuantities",
        set_item_tooltip_sell_price_quantities,
    )
}

fn set_item_tooltip_sell_price_quantities(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = read_u32(state, 1, "itemID")?;
    let current = read_optional_u32(state, 2, "currentQuantity")?;
    let prepared_max = read_optional_u32(state, 3, "preparedMaxQuantity")?;
    let mut sim = borrow_state_mut(state)?;
    match (current, prepared_max) {
        (Some(current), Some(prepared_max)) => {
            sim.item_tooltip_sell_price_quantities
                .insert(item_id, (current, prepared_max));
        }
        _ => {
            sim.item_tooltip_sell_price_quantities.remove(&item_id);
        }
    }
    Ok(0)
}

fn read_optional_u32(state: &LuaState, position: i32, field: &str) -> LuaResult<Option<u32>> {
    if stack_val(state, position).is_nil() {
        Ok(None)
    } else {
        read_u32(state, position, field).map(Some)
    }
}

fn read_u32(state: &LuaState, position: i32, field: &str) -> LuaResult<u32> {
    match stack_val(state, position) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&value) =>
        {
            Ok(value as u32)
        }
        _ => Err(runtime_error(format!(
            "A_Admin.SetItemTooltipSellPriceQuantities: {field} must be an unsigned integer"
        ))),
    }
}
