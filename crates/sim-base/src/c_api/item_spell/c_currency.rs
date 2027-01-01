use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The one native currency-link builder (decomp Round 2 Q1, builds 70688 / 70668 /
/// 70707). Both link getters call it with a currency id and an amount and get
/// `|cnIQ<n>:|Hcurrency:<id>:<amount>|h[<name>]|h|r`, where `<n>` is the resolved
/// record's quality and `[<name>]` its plain name.
///
/// The builder formats into one destination buffer that is zero-initialised once
/// and never cleared, and it formats only when the id resolves. An unresolved id
/// (zero, or absent from currency data) therefore republishes the buffer itself:
/// empty until the first link is built, then the last built link.
pub fn build_currency_link(
    state: &mut LuaState,
    currency_id: i32,
    amount: i32,
) -> LuaResult<String> {
    let record = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .cloned();
    let Some(record) = record else {
        return Ok(borrow_state(state)?.currency_link_buffer.clone());
    };
    let link = format!(
        "|cnIQ{}:|Hcurrency:{currency_id}:{amount}|h[{}]|h|r",
        record.quality, record.name
    );
    borrow_state_mut(state)?.currency_link_buffer = link.clone();
    Ok(link)
}
