//! Item-specialization membership over cached derived records (WM37, WM42).

use crate::lua_api::methods::{borrow_state_mut, create_table, table_set_num};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::specializations::spec_by_id;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub use sim_base::c_api::item_spell::item_spec::ItemSpecRecord;
use sim_base::spell_description_resolver::conditions::active_specialization;

fn numeric_id(value: Val, name: &str) -> LuaResult<i32> {
    match value {
        Val::Num(number)
            if number.is_finite() && number >= i32::MIN as f64 && number <= i32::MAX as f64 =>
        {
            Ok(number as i32)
        }
        _ => Err(runtime_error(format!(
            "C_Item.DoesItemContainSpec: expected {name}"
        ))),
    }
}

fn record_contains_spec(record: &ItemSpecRecord, class: i32, spec: i32) -> bool {
    if record.no_traits_and_specializations || record.no_stat_traits {
        return true;
    }
    let matched = record.specialization_ids.iter().any(|id| {
        if spec != 0 {
            i64::from(*id) == i64::from(spec)
        } else {
            spec_by_id(*id).map_or(0, |info| info.class_id as i32) == class
        }
    });
    matched || !record.reject_unmatched
}

/// INFERRED: collections class/spec filters reuse item specialization metadata.
pub fn matches_collection_filter(sim: &SimState, item: u32, class: i32, spec: i32) -> bool {
    if class == 0 && spec == 0 {
        return true;
    }
    let key = (item, level_band(sim.player.level));
    if let Some(record) = sim.item_spec_records.get(&key) {
        return record_contains_spec(record, class, spec);
    }
    super::item_spec_derive::derive_record(item, sim.player.level)
        .is_none_or(|record| record_contains_spec(&record, class, spec))
}

pub(super) fn does_item_contain_spec(state: &mut LuaState) -> LuaResult<u32> {
    let item = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let class = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let spec = rilua::table_security::unwrap_secret(state, stack_val(state, 3))?;
    let item = super::parse_item_id_key(state, item)
        .ok_or_else(|| runtime_error("C_Item.DoesItemContainSpec: expected itemInfo"))?;
    let class = numeric_id(class, "classID")?;
    let spec = if matches!(spec, Val::Nil) {
        0
    } else {
        numeric_id(spec, "specID")?
    };
    let result = class == 0 || player_item_contains_spec(state, item, class, spec)?;
    state.push(Val::Bool(result));
    Ok(1)
}

/// Cache band for the player-level selector: below 41, 41–109, 110 and above.
pub fn level_band(level: i32) -> u8 {
    match level {
        110.. => 2,
        41.. => 1,
        _ => 0,
    }
}

/// A cache hit is reused within its band. A miss builds once; missing item
/// data or selector zero builds nothing, and the query accepts.
fn player_item_contains_spec(
    state: &LuaState,
    item: u32,
    class: i32,
    spec: i32,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.player.present {
        return Ok(false);
    }
    let record = cached_record(&mut sim, item);
    Ok(record.is_none_or(|record| record_contains_spec(record, class, spec)))
}

fn cached_record(sim: &mut SimState, item: u32) -> Option<&ItemSpecRecord> {
    let level = sim.player.level;
    let key = (item, level_band(level));
    if level != 0 && !sim.item_spec_records.contains_key(&key) {
        let record = super::item_spec_derive::derive_record(item, level)?;
        sim.item_spec_records.insert(key, record);
    }
    sim.item_spec_records.get(&key)
}

/// The names of the specializations of the player's class that the item is for, empty when it is for
/// the active one. VERIFIED (clean-room answer 708).
pub fn other_specializations(sim: &mut SimState, item: u32) -> Vec<&'static str> {
    const ORDER_OF_NO_SPECIALIZATION: u32 = 4;
    let class = sim.player.class_index;
    let active = active_specialization(sim).map(|spec| spec.id);
    let Some(record) = cached_record(sim, item) else {
        return Vec::new();
    };
    let ids = &record.specialization_ids;
    let is_silent = record.no_traits_and_specializations || record.item_flag_27;
    if is_silent || active.is_some_and(|active| ids.contains(&active)) {
        return Vec::new();
    }
    let specs = ids.iter().filter_map(|&id| spec_by_id(id));
    specs
        .filter(|spec| spec.class_id as i32 == class)
        .filter(|spec| spec.order_index != ORDER_OF_NO_SPECIALIZATION)
        .map(|spec| spec.name)
        .collect()
}

/// WM48: serialize a fresh stable filtered subsequence of the shared record.
pub(super) fn get_item_spec_info(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("C_Item.GetItemSpecInfo: expected itemInfo"))?;
    let characterless_login_key =
        crate::c_api::c_game_rules::key_from_name(state, "CharacterlessLogin");
    let filtered = {
        let mut sim = borrow_state_mut(state)?;
        let class = if sim
            .game_rules
            .rules
            .get(&characterless_login_key)
            .and_then(|rule| rule.integer_value)
            .is_some_and(|v| v != 0)
        {
            14
        } else {
            sim.player.class_index
        };
        let Some(record) = cached_record(&mut sim, item) else {
            return Ok(0);
        };
        if record.no_traits_and_specializations || record.item_flag_27 {
            return Ok(0);
        }
        let bonding = super::item_spec_derive::item_bonding(item);
        record
            .specialization_ids
            .iter()
            .copied()
            .filter(|&id| {
                let spec = super::item_spec_derive::specialization_row(id);
                if spec.is_some_and(|(_, order)| order == 4) {
                    return false;
                }
                if bonding.is_some_and(|value| value != 1) {
                    return true;
                }
                spec.is_some_and(|(spec_class, _)| i32::from(spec_class) == class)
            })
            .collect::<Vec<_>>()
    };
    let Val::Table(table) = create_table(state) else {
        unreachable!("create_table returns a table")
    };
    for (index, id) in filtered.into_iter().enumerate() {
        table_set_num(state, table, (index + 1) as f64, Val::Num(f64::from(id)));
    }
    state.push(Val::Table(table));
    Ok(1)
}
