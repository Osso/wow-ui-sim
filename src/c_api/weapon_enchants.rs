//! Weapon enchant snapshots shared by C_Item and the legacy temporary-enchant query.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(modern_retail_api)]
use crate::lua_api::methods::{create_string, create_table, table_set, table_set_num};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::api::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// ItemEnchantType.Temporary in the client API.
pub const TEMPORARY_ENCHANT_TYPE: u32 = 2;

/// Current server-provided enchant data; time remaining is in milliseconds.
#[derive(Clone, Debug)]
pub struct WeaponEnchant {
    pub enchant_type: u32,
    pub time_left: f64,
    pub charges: u32,
    pub enchant_id: u32,
    pub icon_id: u32,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    LuaApiMut::register_function(state, "GetWeaponEnchantInfo", legacy_info)?;
    #[cfg(not(modern_retail_api))]
    LuaApiMut::register_function(state, "CancelItemTempEnchantment", cancel_legacy_enchant)?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        let table = super::helpers::ensure_namespace(state, "C_Item")?;
        table_set_rust_fn_static(state, table, "GetWeaponEnchantInfo", weapon_info)?;
        let spell = super::helpers::ensure_namespace(state, "C_Spell")?;
        table_set_rust_fn_static(state, spell, "CancelItemTempEnchantment", cancel_enchant)?;
    }
    Ok(())
}

/// `CancelItemTempEnchantment(slot)` of the buff buttons: main hand 1, off hand 2, ranged 3
/// (BuffFrame.lua:485 of Wrath, :908 of the Classic clients).
#[cfg(not(modern_retail_api))]
fn cancel_legacy_enchant(state: &mut LuaState) -> LuaResult<u32> {
    match usize::try_from(i32::from_stack(state, 1)? - 1) {
        Ok(slot) => remove_temporary(state, slot),
        Err(_) => Ok(0),
    }
}

/// Permanent enchants and other slots are untouched. The event does not come in the call
/// (clean-room answer 531); INFERRED: a later update brings WEAPON_ENCHANT_CHANGED.
pub(super) fn remove_temporary(state: &mut LuaState, slot: usize) -> LuaResult<u32> {
    let removed = borrow_state_mut(state)?
        .weapon_enchants
        .get_mut(slot)
        .is_some_and(|enchants| {
            let before = enchants.len();
            enchants.retain(|enchant| enchant.enchant_type != TEMPORARY_ENCHANT_TYPE);
            enchants.len() != before
        });
    if removed {
        defer_rust_event(state, report_change, "WEAPON_ENCHANT_CHANGED")?;
    }
    Ok(0)
}

fn report_change(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "WEAPON_ENCHANT_CHANGED", &[]);
    Ok(0)
}

#[cfg(modern_retail_api)]
fn cancel_enchant(state: &mut LuaState) -> LuaResult<u32> {
    let slot = validate_weapon_slot(stack_val(state, 1))?;
    let enchant_type = u32::from_stack(state, 2)?;
    if enchant_type == TEMPORARY_ENCHANT_TYPE {
        borrow_state_mut(state)?.weapon_enchants[slot]
            .retain(|enchant| enchant.enchant_type != enchant_type);
        let player = create_string(state, "player");
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "UNIT_INVENTORY_CHANGED",
            &[player],
        )?;
    }
    Ok(0)
}

#[cfg(modern_retail_api)]
fn weapon_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = validate_weapon_slot(stack_val(state, 1))?;
    let enchants = borrow_state(state)?.weapon_enchants[slot].clone();
    let result = create_table(state);
    let Val::Table(array) = result else {
        unreachable!()
    };
    for (index, enchant) in enchants.iter().enumerate() {
        let entry = serialize_enchant(state, enchant);
        table_set_num(state, array, (index + 1) as f64, entry);
    }
    state.push(result);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn validate_weapon_slot(value: Val) -> LuaResult<usize> {
    match value {
        Val::Num(0.0) => Ok(0),
        Val::Num(1.0) => Ok(1),
        Val::Num(2.0) => Ok(2),
        _ => Err(rilua::runtime_error(
            "weaponSlot must be MainHand (0), OffHand (1), or Ranged (2)",
        )),
    }
}

#[cfg(modern_retail_api)]
fn serialize_enchant(state: &mut LuaState, enchant: &WeaponEnchant) -> Val {
    let entry = create_table(state);
    table_set(state, entry, "hasEnchant", Val::Bool(true));
    for (key, value) in [
        ("enchantType", enchant.enchant_type as f64),
        ("timeLeft", enchant.time_left),
        ("charges", enchant.charges as f64),
        ("enchantID", enchant.enchant_id as f64),
        ("enchantIconID", enchant.icon_id as f64),
    ] {
        table_set(state, entry, key, Val::Num(value));
    }
    entry
}

/// Numbers after each `has enchant` flag. Wrath reads expiration and charges
/// only (BuffFrame.lua:400), so its off-hand flag is the fourth value; the later
/// clients add the enchant ID and read the flag as the fifth value
/// (SecureGroupHeaders.lua:686).
const LEGACY_VALUES_PER_SLOT: usize = if cfg!(feature = "client-wrath") { 2 } else { 3 };

fn legacy_info(state: &mut LuaState) -> LuaResult<u32> {
    let enchants = borrow_state(state)?.weapon_enchants.clone();
    // The legacy contract exposes main-hand and off-hand only, never ranged.
    for slot in [&enchants[0], &enchants[1]] {
        let temporary = slot
            .iter()
            .find(|enchant| enchant.enchant_type == TEMPORARY_ENCHANT_TYPE);
        state.push(Val::Bool(temporary.is_some()));
        let values = temporary.map_or([0.0; 3], |enchant| {
            [
                enchant.time_left,
                enchant.charges as f64,
                enchant.enchant_id as f64,
            ]
        });
        for value in &values[..LEGACY_VALUES_PER_SLOT] {
            state.push(Val::Num(*value));
        }
    }
    Ok(2 * (1 + LEGACY_VALUES_PER_SLOT as u32))
}
