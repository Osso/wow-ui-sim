//! The looks of individual inventory items: own, changed and shown.

use crate::lua_api::methods::{borrow_state, create_table, table_get, table_set};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::usage_error;
use sim_inventory::AppliedTransmog;

fn index(value: Val) -> Option<i32> {
    match value {
        Val::Num(n) if n.is_finite() && n >= i32::MIN as f64 && n <= i32::MAX as f64 => {
            Some(n as i32)
        }
        _ => None,
    }
}

/// Register the three queries of an item's look (ItemDocumentation.lua of Retail, PTR, Forever, Mists).
pub fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    let queries: [(&'static str, RustFn); 3] = [
        ("GetAppliedItemTransmogInfo", applied_look),
        ("GetBaseItemTransmogInfo", base_look),
        ("GetCurrentItemTransmogInfo", current_look),
    ];
    for (name, query) in queries {
        table_set_rust_fn_static(state, table, name, query)?;
    }
    Ok(())
}

/// The item at a location: its ID and its changed look.
struct LocatedItem {
    item_id: u32,
    applied: Option<AppliedTransmog>,
}

fn applied_look(state: &mut LuaState) -> LuaResult<u32> {
    let item = located_item(state, "GetAppliedItemTransmogInfo")?;
    push_look(state, item.applied.unwrap_or_default())
}

fn base_look(state: &mut LuaState) -> LuaResult<u32> {
    let item = located_item(state, "GetBaseItemTransmogInfo")?;
    let look = own_look(state, item.item_id)?;
    push_look(state, look)
}

/// INFERRED from the name and `DressUpItemLocation`: the look that the item shows now. A part that
/// is not changed (0) is that of the item itself.
fn current_look(state: &mut LuaState) -> LuaResult<u32> {
    let item = located_item(state, "GetCurrentItemTransmogInfo")?;
    let mut look = item.applied.unwrap_or_default();
    if look.appearance_id == 0 {
        look.appearance_id = own_look(state, item.item_id)?.appearance_id;
    }
    push_look(state, look)
}

/// 0 is `Constants.Transmog.NoTransmogID`: the item has no look, for example a potion.
fn own_look(state: &LuaState, item_id: u32) -> LuaResult<AppliedTransmog> {
    let sim = borrow_state(state)?;
    Ok(AppliedTransmog {
        appearance_id: sim
            .world
            .item_look(item_id)
            .map_or(0, |look| look.source_id),
        ..AppliedTransmog::default()
    })
}

fn located_item(state: &mut LuaState, function: &str) -> LuaResult<LocatedItem> {
    let usage = format!("Usage: local info = C_Item.{function}(itemLoc)");
    let location = stack_val(state, 1);
    if !matches!(location, Val::Table(_)) {
        return Err(usage_error(state, 1, &usage));
    }
    let equipment = index(table_get(state, location, "equipmentSlotIndex"));
    let bag = index(table_get(state, location, "bagID"));
    let slot = index(table_get(state, location, "slotIndex"));
    let sim = borrow_state(state)?;
    let item = if let Some(slot) = equipment {
        sim.player
            .equipped_items
            .get(&slot)
            .map(|item| LocatedItem {
                item_id: item.item_id,
                applied: item.applied_transmog,
            })
    } else if let (Some(bag), Some(slot)) = (bag, slot) {
        sim.bag_items.get(&(bag, slot)).map(|item| LocatedItem {
            item_id: item.item_id,
            applied: item.applied_transmog,
        })
    } else {
        None
    };
    item.ok_or_else(|| usage_error(state, 1, &usage))
}

fn push_look(state: &mut LuaState, look: AppliedTransmog) -> LuaResult<u32> {
    let result = create_table(state);
    copy_mixin(state, result)?;
    for (name, id) in [
        ("appearanceID", look.appearance_id),
        ("secondaryAppearanceID", look.secondary_appearance_id),
        ("illusionID", look.illusion_id),
    ] {
        table_set(state, result, name, Val::Num(f64::from(id)));
    }
    state.push(result);
    Ok(1)
}

fn copy_mixin(state: &mut LuaState, result: Val) -> LuaResult<()> {
    let key = state.gc.intern_string(b"ItemTransmogInfoMixin");
    let mixin = state
        .gc
        .tables
        .get(state.global)
        .map(|t| t.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    let (Val::Table(source), Val::Table(target)) = (mixin, result) else {
        return Err(runtime_error("ItemTransmogInfoMixin is unavailable"));
    };
    let mut entries = Vec::new();
    let table = state
        .gc
        .tables
        .get(source)
        .ok_or_else(|| runtime_error("ItemTransmogInfoMixin is unavailable"))?;
    let mut key = Val::Nil;
    while let Some((next, value)) = table.next(key, &state.gc.string_arena)? {
        entries.push((next, value));
        key = next;
    }
    let table = state
        .gc
        .tables
        .get_mut(target)
        .ok_or_else(|| runtime_error("transmog result is unavailable"))?;
    for (key, value) in entries {
        table.raw_set(key, value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(target);
    Ok(())
}
