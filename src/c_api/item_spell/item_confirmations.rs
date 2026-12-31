//! Pending item action confirmations and locally submitted requests.
use super::item_equip::{ensure_identity, find_identity_slot};
use crate::c_api::item_location::read_numeric_item_slot;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, runtime_error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationKind {
    BindAction,
    BindEnchant,
    ReplaceEnchant,
    ReplaceTradeEnchant,
    ReplaceTradeskillEnchant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmationTarget {
    Owned(u64),
    Trade(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConfirmation {
    pub kind: ConfirmationKind,
    pub target: ConfirmationTarget,
    pub spell_id: Option<u32>,
}

#[derive(Debug, Default)]
pub struct ItemConfirmationState {
    pub pending: Option<ItemConfirmation>,
    pub submitted: Vec<ItemConfirmation>,
}

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, callback) in [
        ("ActionBindsItem", bind_action as rilua::RustFn),
        ("BindEnchant", bind_enchant),
        ("ReplaceEnchant", replace_enchant),
        ("ReplaceTradeEnchant", replace_trade_enchant),
    ] {
        table_set_rust_fn_static(state, table, name, callback)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table,
            "ReplaceTradeskillEnchant",
            replace_tradeskill_enchant,
        )?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetPendingItemConfirmation", supply_confirmation)?;
    if !ACTIVE.shares_retail_12_api() {
        return Ok(builder);
    }
    let builder = super::limited_currency::register_admin(builder)?;
    super::item_classifiers::register_admin(builder)
}

fn parse_kind(name: &str) -> LuaResult<ConfirmationKind> {
    use ConfirmationKind::*;
    match name {
        "ActionBindsItem" => Ok(BindAction),
        "BindEnchant" => Ok(BindEnchant),
        "ReplaceEnchant" => Ok(ReplaceEnchant),
        "ReplaceTradeEnchant" => Ok(ReplaceTradeEnchant),
        "ReplaceTradeskillEnchant" => Ok(ReplaceTradeskillEnchant),
        _ => Err(runtime_error("unknown item confirmation kind")),
    }
}

fn read_target(state: &mut LuaState, kind: ConfirmationKind) -> LuaResult<ConfirmationTarget> {
    if kind == ConfirmationKind::ReplaceTradeEnchant {
        let guid = String::from_stack(state, 2)?;
        if guid.is_empty() {
            return Err(runtime_error("expected trade target GUID"));
        }
        return Ok(ConfirmationTarget::Trade(guid));
    }
    let slot = read_numeric_item_slot(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("expected occupied ItemLocation"))?;
    let mut sim = borrow_state_mut(state)?;
    ensure_identity(&mut sim, slot)
        .map(ConfirmationTarget::Owned)
        .ok_or_else(|| runtime_error("expected occupied ItemLocation"))
}

fn supply_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    let kind = parse_kind(&String::from_stack(state, 1)?)?;
    let spell_id = Option::<u32>::from_stack(state, 3)?;
    if kind != ConfirmationKind::BindAction && spell_id.is_none_or(|id| id == 0) {
        return Err(runtime_error("enchant confirmation requires a spell ID"));
    }
    let target = read_target(state, kind)?;
    borrow_state_mut(state)?.item_confirmations.pending = Some(ItemConfirmation {
        kind,
        target,
        spell_id,
    });
    Ok(0)
}

fn submit(state: &mut LuaState, kind: ConfirmationKind) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim
        .item_confirmations
        .pending
        .as_ref()
        .is_none_or(|request| request.kind != kind)
    {
        return Ok(0);
    }
    let request = sim.item_confirmations.pending.take().unwrap();
    let present = match &request.target {
        ConfirmationTarget::Owned(identity) => find_identity_slot(&sim, *identity).is_some(),
        ConfirmationTarget::Trade(_) => true,
    };
    if present {
        sim.item_confirmations.submitted.push(request);
    }
    Ok(0)
}

macro_rules! callback {
    ($name:ident, $kind:ident) => {
        pub(crate) fn $name(state: &mut LuaState) -> LuaResult<u32> {
            submit(state, ConfirmationKind::$kind)
        }
    };
}
callback!(bind_action, BindAction);
callback!(bind_enchant, BindEnchant);
callback!(replace_enchant, ReplaceEnchant);
callback!(replace_trade_enchant, ReplaceTradeEnchant);
callback!(replace_tradeskill_enchant, ReplaceTradeskillEnchant);
