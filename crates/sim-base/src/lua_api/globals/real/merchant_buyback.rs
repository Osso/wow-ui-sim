use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// A sold stack's configured read snapshot, independent of merchant stock.
/// Price is total copper; availability/usability/binding are supplied, not inferred from item type.
#[derive(Debug, Clone)]
pub struct BuybackItem {
    /// Original owned stack for a local sale; supplied rows only have read data.
    pub owned_item: Option<sim_inventory::BagItem>,
    pub item_id: u32,
    pub quantity: u32,
    pub price: u64,
    pub num_available: i32,
    pub is_usable: bool,
    pub is_bound: bool,
}

pub fn buyback_at(state: &LuaState) -> LuaResult<Option<BuybackItem>> {
    let index = i64::from_stack(state, 1)?;
    let slot = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let model = borrow_state(state)?;
    Ok(slot.and_then(|slot| model.merchant_buyback_items.get(slot).cloned()))
}
