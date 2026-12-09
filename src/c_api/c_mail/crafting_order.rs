//! INFERRED: project the supplied crafting-order record on the selected mail.
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::state::CraftingOrderMail;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_Mail")?;
    // Retail and Forever MailInfoDocumentation.lua:21 and CraftingOrderUISharedDocumentation.lua:144.
    table_set_rust_fn_static(state, ns, "GetCraftingOrderMailInfo", read_crafting_order)
}

fn read_crafting_order(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|slot| sim.player.inbox.get(slot as usize))
            .and_then(|mail| mail.crafting_order.clone())
    };
    match row {
        Some(row) => push_crafting_order(state, &row),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn push_crafting_order(state: &mut LuaState, row: &CraftingOrderMail) {
    let info = create_table(state);
    state.push(info);
    table_set(state, info, "reason", Val::Num(f64::from(row.reason)));
    if let Some(money) = row.commission_paid {
        table_set(state, info, "commissionPaid", Val::Num(money as f64));
    }
    for (key, value) in [
        ("recipeName", Some(row.recipe_name.as_str())),
        ("crafterNote", row.crafter_note.as_deref()),
        ("crafterGUID", row.crafter_guid.as_deref()),
        ("crafterName", row.crafter_name.as_deref()),
        ("customerGUID", row.customer_guid.as_deref()),
        ("customerName", row.customer_name.as_deref()),
    ] {
        if let Some(value) = value {
            let text = create_string(state, value);
            table_set(state, info, key, text);
        }
    }
}
