//! Item reward classifiers: IsAnimaItemByID and IsArtifactPowerItem.

use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data::item_classifiers::{ARTIFACT_POWER_SPELLS, ITEM_CURRENCY_VALUES};
use sim_data_profile::item_effects::ITEM_EFFECTS;

const RESERVOIR_ANIMA_CURRENCY: u32 = 1813;
/// Spell extraction rejects this trigger and any trigger above 10 (WM34-A).
const REJECTED_TRIGGER: i32 = 8;
const MAX_TRIGGER: i32 = 10;

fn item_argument(state: &mut LuaState, api: &str) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error(format!("C_Item.{api}: expected itemInfo")))
}

/// Signed 32-bit wrapping total of anima-linked ItemCurrencyValue rows (WM45).
fn anima_value(item: u32) -> i32 {
    let start = ITEM_CURRENCY_VALUES.partition_point(|row| row.0 < item);
    let end = ITEM_CURRENCY_VALUES.partition_point(|row| row.0 <= item);
    ITEM_CURRENCY_VALUES[start..end]
        .iter()
        .filter(|(_, value, currencies)| {
            *value > 0 && currencies.contains(&RESERVOIR_ANIMA_CURRENCY)
        })
        .fold(0_i32, |total, (_, value, _)| total.wrapping_add(*value))
}

/// Whether any collected item-effect spell's effect index 0 grants artifact power (WM34-A).
fn grants_artifact_power(sim: &SimState, item: u32) -> bool {
    if sim.item_info(item).is_none() {
        return false;
    }
    let start = ITEM_EFFECTS.partition_point(|row| row.0 < item);
    let end = ITEM_EFFECTS.partition_point(|row| row.0 <= item);
    ITEM_EFFECTS[start..end]
        .iter()
        .any(|&(_, _, spell, trigger, ..)| {
            trigger != REJECTED_TRIGGER
                && trigger <= MAX_TRIGGER
                && u32::try_from(spell)
                    .is_ok_and(|spell| ARTIFACT_POWER_SPELLS.binary_search(&spell).is_ok())
        })
}

pub(super) fn is_anima_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item = item_argument(state, "IsAnimaItemByID")?;
    let supplied = borrow_state(state)?
        .item_reward_classifications
        .get(&item)
        .copied();
    state.push(Val::Bool(
        supplied.map_or_else(|| anima_value(item) > 0, |flags| flags.0),
    ));
    Ok(1)
}

pub(super) fn is_artifact_power_item(state: &mut LuaState) -> LuaResult<u32> {
    let item = item_argument(state, "IsArtifactPowerItem")?;
    let grants = {
        let sim = borrow_state(state)?;
        let supplied = sim.item_reward_classifications.get(&item);
        supplied.map_or_else(|| grants_artifact_power(&sim, item), |flags| flags.1)
    };
    state.push(Val::Bool(grants));
    Ok(1)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetItemRewardClassification", supply_classification)
}

fn supply_classification(state: &mut LuaState) -> LuaResult<u32> {
    let item = u32::from_stack(state, 1)?;
    let anima = bool::from_stack(state, 2)?;
    let artifact = bool::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .item_reward_classifications
        .insert(item, (anima, artifact));
    Ok(0)
}
