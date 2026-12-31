//! The purchase functions of the PTR shop. The simulator has no shop service: the answers are those of
//! a client that no shop answered (INFERRED). See `docs/specs/ptr-functions.md`.

use super::read_public_id;
use crate::c_api::crafting_input::{integer, read_array};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{closure::RustFn, gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

const METHODS: &[(&str, RustFn)] = &[
    ("BypassAchievementRequirement", without_shop),
    ("ConfirmVCProductPurchase", confirm_currency_purchase),
    ("GetSelectionGroupInfo", selection_groups),
    ("IsFinishedLoadingVirtualCurrencies", without_shop),
    ("PurchaseProductWithSelectedProducts", product_without_shop),
    (
        "ShouldDisplayUsesTemporaryCharactersWarningText",
        product_without_shop,
    ),
];

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for &(name, function) in METHODS {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn without_shop(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn product_without_shop(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    without_shop(state)
}

fn selection_groups(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    let groups = create_table(state);
    state.push(groups);
    Ok(1)
}

/// `Blizzard_SecureTransferUI` asks for the confirmation and reads the first product back with
/// `C_SecureTransfer.GetVCPurchaseProductID`.
fn confirm_currency_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let list = Val::from_stack(state, 1)?;
    let Some(&first) = read_array(state, list)?.first() else {
        return Ok(0);
    };
    let product = integer(first, "product ID", 1)?;
    borrow_state_mut(state)?
        .secure_transfer
        .get_or_insert_default()
        .vc_purchase_product_id = Some(f64::from(product));
    dispatch_event_now(state, "SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE", &[])?;
    Ok(0)
}
