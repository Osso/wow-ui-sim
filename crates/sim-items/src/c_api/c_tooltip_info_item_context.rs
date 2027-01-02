//! Retail item-context lookup with AllowedWhenUntainted authentication.
//! Argument 3 follows R88au.2; argument 4 follows R88au-a.

use super::ItemTooltipContext;
use super::item_descriptor::ItemDescriptor;
use crate::items::ItemInfo;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const API_NAME: &str = "C_TooltipInfo.GetItemByID";
const GET_ITEM_BY_ID_USAGE: &str = "Usage: local data = C_TooltipInfo.GetItemByID(itemID [, quality, itemContext, treasureContextLevel])";

pub fn authenticate_arguments(state: &LuaState) -> LuaResult<[Val; 4]> {
    let mut arguments = [Val::Nil; 4];
    for (offset, argument) in arguments.iter_mut().enumerate() {
        let position = offset as i32 + 1;
        // Original wrappers remain rooted on the existing call stack.
        *argument = unwrap_secret(state, stack_val(state, position)).map_err(|error| {
            rilua::runtime_error(format!("{API_NAME}: argument {position}: {error}"))
        })?;
    }
    Ok(arguments)
}

pub fn parse_optional_item_context(
    state: &LuaState,
    value: Val,
    position: i32,
) -> LuaResult<Option<u32>> {
    if value == Val::Nil {
        return Ok(None);
    }
    let signed = crate::c_api::read_untainted_signed32_argument(
        state,
        position,
        API_NAME,
        GET_ITEM_BY_ID_USAGE,
    )?;
    let context = signed as u8;
    Ok(Some(u32::from(if context <= 191 { context } else { 0 })))
}

pub fn parse_optional_treasure_level(
    state: &LuaState,
    value: Val,
    position: i32,
) -> LuaResult<Option<u32>> {
    if value == Val::Nil {
        return Ok(None);
    }
    let signed = crate::c_api::read_untainted_signed32_argument(
        state,
        position,
        API_NAME,
        GET_ITEM_BY_ID_USAGE,
    )?;
    // INFERRED (simulator mapping): preserve the native signed32 request's complete bit pattern.
    Ok(Some(signed as u32))
}

pub fn parse_u32(value: Val, position: i32) -> LuaResult<u32> {
    if let Val::Num(number) = value {
        if is_exact_u32(number) {
            return Ok(number as u32);
        }
    }
    Err(rilua::runtime_error(format!(
        "{API_NAME}: argument {position} requires a finite integral u32 number"
    )))
}

fn is_exact_u32(number: f64) -> bool {
    number.is_finite() && f64::from(number as u32) == number
}

pub fn select_item(state: &LuaState, key: ItemTooltipContext) -> LuaResult<Option<ItemInfo>> {
    // Copy the exact host input and release the borrow before any VM allocation.
    let level = borrow_state(state)?.item_tooltip_levels.get(&key).copied();
    let context = key.item_context.unwrap_or(0) as u8;
    if level.is_none() && context != 0 {
        return source_item(state, key.item_id, context);
    }
    let Some(catalog_item) = borrow_state(state)?.item_info(key.item_id) else {
        return Ok(None);
    };
    // INFERRED (simulator mapping; R88au.4 + R88av): a missing variant key keeps the base item.
    let mut item = catalog_item.clone();
    if let Some(level) = level {
        item.item_level = level;
    }
    Ok(Some(item))
}

/// The item with the bonus lists that its trees give for the context. VERIFIED on Retail (clean-room
/// answers 679b and 679c).
fn source_item(state: &LuaState, item_id: u32, context: u8) -> LuaResult<Option<ItemInfo>> {
    let sim = borrow_state(state)?;
    ItemDescriptor::of_source(item_id, context)
        .resolve(&sim, sim.player.level)
        .map_err(|error| rilua::runtime_error(format!("{API_NAME}: {error}")))
}
