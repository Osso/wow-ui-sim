//! `C_Engraving` of Mists, Era and Anniversary over `SimState::engraving`.
//! Declarations: EngravingInfoDocumentation.lua.
mod admin;
mod catalog;

pub(crate) use admin::register_admin;

use super::engraving_inputs::EngravingData;
use super::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// The clients with an `EngravingInfoDocumentation.lua`.
fn is_modeled() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    )
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !is_modeled() {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_Engraving")?;
    for (name, function) in [
        ("IsEngravingEnabled", is_engraving_enabled as rilua::RustFn),
        ("GetEngravingModeEnabled", get_mode_enabled),
        ("SetEngravingModeEnabled", set_mode_enabled),
        ("GetCurrentRuneCast", get_current_rune),
        ("IsInventorySlotEngravable", is_slot_engravable),
        ("GetRuneForInventorySlot", get_slot_rune),
        (
            "IsInventorySlotEngravableByCurrentRuneCast",
            is_slot_engravable_by_current_cast,
        ),
        ("RefreshRunesList", record_refresh_request),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    catalog::register(state, ns)
}

fn require_supplied<T>(input: Option<T>, query: &str) -> LuaResult<T> {
    input.ok_or_else(|| runtime_error(format!("C_Engraving.{query}: unsupplied input")))
}

/// Mists names a missing input. Era and Anniversary answer it as a client without
/// runes: false or nil. For availability that default is user-decided; for the
/// current rune cast it is INFERRED. Neither is native evidence.
fn supplied_or_stock<T: Default>(input: Option<T>, query: &str) -> LuaResult<T> {
    if ACTIVE == ClientProfile::Mists {
        require_supplied(input, query)
    } else {
        Ok(input.unwrap_or_default())
    }
}

fn is_engraving_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let input = borrow_state(state)?.engraving.enabled;
    let enabled = supplied_or_stock(input, "IsEngravingEnabled")?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn get_mode_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.engraving.mode_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_mode_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.engraving.mode_enabled = enabled;
    dispatch_event_now(state, "ENGRAVING_MODE_CHANGED", &[Val::Bool(enabled)])?;
    Ok(0)
}

fn get_current_rune(state: &mut LuaState) -> LuaResult<u32> {
    let input = borrow_state(state)?.engraving.current_rune.clone();
    let rune = supplied_or_stock(input, "GetCurrentRuneCast")?;
    push_optional_rune(state, rune.as_ref())
}

fn read_inventory_slot(state: &LuaState) -> LuaResult<(i32, i32)> {
    Ok((i32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

/// The stock bag refresh reads this for every button of an open bag
/// (`Classic/ContainerFrame_Shared.lua:1088`), so the bag model answers it.
fn is_slot_engravable(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_inventory_slot(state)?;
    let eligible = {
        let sim = borrow_state(state)?;
        let supplied = sim.engraving.inventory_eligibility.get(&slot).copied();
        supplied.unwrap_or_else(|| catalog::bag_item_is_engravable(&sim, slot))
    };
    state.push(Val::Bool(eligible));
    Ok(1)
}

fn is_slot_engravable_by_current_cast(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_inventory_slot(state)?;
    let eligible = {
        let sim = borrow_state(state)?;
        let supplied = sim.engraving.current_cast_eligibility.get(&slot).copied();
        supplied.unwrap_or_else(|| catalog::bag_item_takes_current_rune(&sim, slot))
    };
    state.push(Val::Bool(eligible));
    Ok(1)
}

/// The simulator engraves no bag item, so only a supplied slot has a rune.
fn get_slot_rune(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_inventory_slot(state)?;
    let input = borrow_state(state)?
        .engraving
        .inventory_runes
        .get(&slot)
        .cloned();
    push_optional_rune(state, input.flatten().as_ref())
}

fn push_optional_rune(state: &mut LuaState, rune: Option<&EngravingData>) -> LuaResult<u32> {
    let value = rune.map_or(Val::Nil, |rune| encode_rune(state, rune));
    state.push(value);
    Ok(1)
}

/// Full pinned EngravingData declaration: EngravingInfoDocumentation.lua:329-340.
fn encode_rune(state: &mut LuaState, rune: &EngravingData) -> Val {
    let row = create_table(state);
    for (name, value) in [
        ("skillLineAbilityID", rune.skill_line_ability_id),
        ("itemEnchantmentID", rune.item_enchantment_id),
        ("iconTexture", rune.icon_texture),
        ("equipmentSlot", rune.equipment_slot),
        ("level", rune.level),
    ] {
        table_set(state, row, name, Val::Num(value as f64));
    }
    let name = create_string(state, &rune.name);
    table_set(state, row, "name", name);
    let spells = create_table(state);
    for (index, spell) in rune.learned_ability_spell_ids.iter().enumerate() {
        set_table_array(state, spells, index as i64 + 1, Val::Num(*spell as f64));
    }
    table_set(state, row, "learnedAbilitySpellIDs", spells);
    row
}

fn record_refresh_request(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.engraving.refresh_requests += 1;
    Ok(0)
}
