//! The callbacks for private auras. No stream of private auras or messages is modeled: only the
//! `A_Admin` functions of `private_aura_callbacks.lua` call them.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    create_table, table_get, table_get_static, table_set, table_set_num, table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::methods::{registry_table_or_create, table_get_num};

const DISPATCH: &str = include_str!("private_aura_callbacks.lua");
/// The registry table of the callbacks: `units` has a list for each unit token, the other two
/// fields hold one callback. The registry keeps them alive until they are removed or replaced.
const CALLBACKS: &str = "__private_aura_callbacks";
const UNITS: &str = "units";
const RAID_BOSS_MESSAGE: &str = "raidBossMessage";
const SHOW_DISPEL_TYPE: &str = "showDispelType";

pub fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // VERIFIED (wowless lists; Mists also clean-room answer 148): every client but Wrath.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    register(lua.state_mut())?;
    // VERIFIED (wowless lists): Retail, PTR and Forever do not have the public trigger.
    let has_trigger = !ACTIVE.shares_retail_12_api();
    lua.exec(&format!(
        "local hasShowDispelTypeTrigger = {has_trigger}\n{DISPATCH}"
    ))?;
    Ok(())
}

fn register(state: &mut LuaState) -> LuaResult<()> {
    let callbacks = registry_table_or_create(state, CALLBACKS);
    let units = create_table(state);
    table_set_static(state, callbacks, UNITS, units);
    let namespace = super::ensure_namespace(state, "C_UnitAurasPrivate")?;
    let functions: [(&str, rilua::RustFn); 4] = [
        ("AddPrivateAuraUpdateCallback", add_update_callback),
        ("RemovePrivateAuraUpdateCallback", remove_update_callback),
        ("SetPrivateRaidBossMessageCallback", set_raid_boss_callback),
        ("SetShowDispelTypeCallback", set_dispel_type_callback),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// The registered callbacks of a unit token, in order.
fn unit_callbacks(state: &mut LuaState, unit: &str) -> Vec<Val> {
    let callbacks = registry_table_or_create(state, CALLBACKS);
    let units = table_get_static(state, callbacks, UNITS);
    let Val::Table(list) = table_get(state, units, unit) else {
        return Vec::new();
    };
    (1..)
        .map(|index| table_get_num(state, list, f64::from(index)))
        .take_while(|callback| !matches!(callback, Val::Nil))
        .collect()
}

/// A new list for each change, so a callback can remove itself during a dispatch.
fn store_unit_callbacks(state: &mut LuaState, unit: &str, callbacks: &[Val]) {
    let list = create_table(state);
    if let Val::Table(list) = list {
        for (index, callback) in callbacks.iter().enumerate() {
            table_set_num(state, list, (index + 1) as f64, *callback);
        }
    }
    let registered = registry_table_or_create(state, CALLBACKS);
    let units = table_get_static(state, registered, UNITS);
    table_set(state, units, unit, list);
}

fn add_update_callback(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let mut callbacks = unit_callbacks(state, &unit);
    callbacks.push(stack_val(state, 2));
    store_unit_callbacks(state, &unit, &callbacks);
    Ok(0)
}

fn remove_update_callback(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let removed = stack_val(state, 2);
    let mut callbacks = unit_callbacks(state, &unit);
    callbacks.retain(|callback| *callback != removed);
    store_unit_callbacks(state, &unit, &callbacks);
    Ok(0)
}

fn set_raid_boss_callback(state: &mut LuaState) -> LuaResult<u32> {
    store_single_callback(state, RAID_BOSS_MESSAGE)
}

fn set_dispel_type_callback(state: &mut LuaState) -> LuaResult<u32> {
    store_single_callback(state, SHOW_DISPEL_TYPE)
}

fn store_single_callback(state: &mut LuaState, field: &'static str) -> LuaResult<u32> {
    let callback = stack_val(state, 1);
    let callbacks = registry_table_or_create(state, CALLBACKS);
    table_set_static(state, callbacks, field, callback);
    Ok(0)
}
