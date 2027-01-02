//! Scenario-supplied classifications used by the item overlay.
pub use sim_base::c_api::item_overlay::ItemOverlayFlag;
pub mod owned_context;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

fn supports_overlay() -> bool {
    // Forever 70707 ItemDocumentation.lua:1232,1247,1262,1293,1611 and
    // SoulbindsDocumentation.lua:459 declare these same identity queries.
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supports_overlay() {
        return Ok(());
    }
    let item = super::ensure_namespace(state, "C_Item")?;
    for (name, func) in [
        (
            "IsCorruptedItem",
            corrupted as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("IsCosmeticItem", cosmetic),
        ("IsCurioItem", curio),
        ("IsRelicItem", relic),
        ("IsDecorItem", decor),
        ("IsItemConduit", conduit_at_location),
    ] {
        table_set_rust_fn_static(state, item, name, func)?;
    }
    owned_context::register(state, item)?;
    let soulbinds = super::ensure_namespace(state, "C_Soulbinds")?;
    table_set_rust_fn_static(state, soulbinds, "IsItemConduitByItemInfo", conduit)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if supports_overlay() {
        owned_context::register_admin(builder.set_function("SetItemOverlayFlag", set_flag)?)
    } else {
        Ok(builder)
    }
}

fn set_flag(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let flag = match name.as_str() {
        "corrupted" => ItemOverlayFlag::Corrupted,
        "cosmetic" => ItemOverlayFlag::Cosmetic,
        "conduit" => ItemOverlayFlag::Conduit,
        "curio" => ItemOverlayFlag::Curio,
        "relic" => ItemOverlayFlag::Relic,
        "decor" => ItemOverlayFlag::Decor,
        _ => return Err(runtime_error("A_Admin.SetItemOverlayFlag: unknown flag")),
    };
    let Val::Bool(enabled) = stack_val(state, 3) else {
        return Err(runtime_error(
            "A_Admin.SetItemOverlayFlag: expected boolean",
        ));
    };
    let mut sim = borrow_state_mut(state)?;
    if enabled {
        sim.item_overlay_flags.insert((item_id, flag));
    } else {
        sim.item_overlay_flags.remove(&(item_id, flag));
    }
    Ok(0)
}

fn query(state: &mut LuaState, flag: ItemOverlayFlag) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(runtime_error("itemInfo must be an item ID or link"));
    }
    let id = super::item_spell::parse_item_id_key(state, value);
    let result = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| match flag {
            ItemOverlayFlag::Cosmetic => is_cosmetic(&sim, id),
            _ => sim.item_overlay_flags.contains(&(id, flag)),
        })
    };
    state.push(Val::Bool(result));
    Ok(1)
}

/// The cosmetic subclass of armor, or a supplied flag.
pub(crate) fn is_cosmetic(sim: &SimState, item_id: u32) -> bool {
    const COSMETIC_ARMOR: (u8, u8) = (4, 5);
    let is_of_subclass = sim.item_info(item_id).is_some_and(|item| {
        let kind = crate::items::detailed_item_kind(item);
        (kind.class, kind.subclass) == COSMETIC_ARMOR
    });
    let flag = (item_id, ItemOverlayFlag::Cosmetic);
    is_of_subclass || sim.item_overlay_flags.contains(&flag)
}

macro_rules! query_flag {
    ($name:ident, $flag:ident) => {
        fn $name(state: &mut LuaState) -> LuaResult<u32> {
            query(state, ItemOverlayFlag::$flag)
        }
    };
}
query_flag!(corrupted, Corrupted);
query_flag!(cosmetic, Cosmetic);
query_flag!(conduit, Conduit);
query_flag!(curio, Curio);
query_flag!(relic, Relic);
query_flag!(decor, Decor);

/// `C_Item.IsItemConduit(itemLoc)` (ItemDocumentation.lua:1392-1406 Retail,
/// :1430 Forever): the conduit flag of the item at the location. An empty
/// location answers false.
fn conduit_at_location(state: &mut LuaState) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    if !matches!(location, Val::Table(_)) {
        return Err(runtime_error("itemLoc must be an ItemLocation"));
    }
    let id = super::item_spell::location_item(state, location).map(|(id, _)| id);
    let result = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| {
            sim.item_overlay_flags
                .contains(&(id, ItemOverlayFlag::Conduit))
        })
    };
    state.push(Val::Bool(result));
    Ok(1)
}
