use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table_with_fields};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::world_loot_object::WorldLootObject;
pub use sim_base::c_api::world_loot_object::WorldLootObjects;
pub(crate) use sim_base::c_api::world_loot_object::is_equippable_spell_slot;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_WorldLootObject")?;
    for (name, handler) in [
        (
            "DoesSlotMatchInventoryType",
            slot_matches as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetWorldLootObjectDistanceSquared", distance),
        ("GetWorldLootObjectInfo", info),
        ("GetWorldLootObjectInfoByGUID", info_guid),
        ("IsWorldLootObject", is_object),
        ("IsWorldLootObjectByGUID", is_object_guid),
        ("IsWorldLootObjectInRange", in_range),
        ("OnWorldLootObjectClick", click),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

fn by_unit<'a>(store: &'a WorldLootObjects, unit: &str) -> Option<&'a WorldLootObject> {
    store.objects.values().find(|obj| obj.unit_token == unit)
}

fn slot_matches(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let inventory = i32::from_stack(state, 2)?;
    let matches = matches!((slot, inventory), (212 | 213, 31) | (216 | 217, 32));
    state.push(Val::Bool(matches));
    Ok(1)
}
fn distance(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let value =
        by_unit(&borrow_state(state)?.world_loot_objects, &unit).map(|o| o.distance_squared);
    state.push(value.map_or(Val::Nil, Val::Num));
    Ok(1)
}
fn push_info(state: &mut LuaState, obj: Option<WorldLootObject>) -> LuaResult<u32> {
    if let Some(obj) = obj {
        let table = create_table_with_fields(
            state,
            &[
                ("inventoryType", Val::Num(obj.inventory_type as f64)),
                ("atMaxQuality", Val::Bool(obj.at_max_quality)),
                ("isUpgrade", Val::Bool(obj.is_upgrade)),
            ],
        );
        state.push(table);
        Ok(1)
    } else {
        Ok(0)
    }
}
fn info(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let obj = by_unit(&borrow_state(state)?.world_loot_objects, &unit).cloned();
    push_info(state, obj)
}
fn info_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let obj = borrow_state(state)?
        .world_loot_objects
        .objects
        .get(&guid)
        .cloned();
    push_info(state, obj)
}
#[cfg(not(feature = "client-wrath"))]
pub fn register_global(lua: &mut rilua::Lua) -> crate::Result<()> {
    // UnitDocumentation.lua:3379 (Retail), :3504 (Forever), nullable UnitToken.
    rilua::LuaApiMut::register_function(lua, "WorldLootObjectExists", object_exists)?;
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
fn object_exists(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(stack_val(state, 1), Val::Nil) {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    is_object(state)
}

fn is_object(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let found = by_unit(&borrow_state(state)?.world_loot_objects, &unit).is_some();
    state.push(Val::Bool(found));
    Ok(1)
}
fn is_object_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let found = borrow_state(state)?
        .world_loot_objects
        .objects
        .contains_key(&guid);
    state.push(Val::Bool(found));
    Ok(1)
}
fn in_range(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let found =
        by_unit(&borrow_state(state)?.world_loot_objects, &unit).is_some_and(|o| o.in_range);
    state.push(Val::Bool(found));
    Ok(1)
}
fn click(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let Val::Bool(left) = stack_val(state, 2) else {
        return Err(rilua::runtime_error(
            "OnWorldLootObjectClick requires a boolean isLeftClick",
        ));
    };
    borrow_state_mut(state)?
        .world_loot_objects
        .clicks
        .push((unit, left));
    Ok(0)
}
