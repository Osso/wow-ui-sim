//! Host item-to-slot links and the corresponding upgrade watermark records.
use super::{borrow_state, borrow_state_mut, read_input, register_methods};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Upgrades {
    item_slots: BTreeMap<u32, u32>,
    watermarks: BTreeMap<u32, Watermarks>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Watermarks {
    character: u32,
    account: u32,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = read_input(state)?;
    borrow_state_mut(state)?.scenario_observations.upgrades = input;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ItemUpgradeDocumentation.lua:34,51,68.
    register_methods(
        state,
        "C_ItemUpgrade",
        &[
            ("GetHighWatermarkForItem", watermarks_for_item),
            ("GetHighWatermarkForSlot", watermarks_for_slot),
            ("GetHighWatermarkSlotForItem", watermark_slot_for_item),
        ],
    )
}

fn item_slot(state: &LuaState) -> LuaResult<Option<u32>> {
    let Some(item) = crate::c_api::item_spell::parse_item_id_key(state, stack_val(state, 1)) else {
        return Ok(None);
    };
    Ok(borrow_state(state)?
        .scenario_observations
        .upgrades
        .item_slots
        .get(&item)
        .copied())
}

fn watermark_slot_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = item_slot(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(slot)));
    Ok(1)
}

fn watermarks_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = item_slot(state)? else {
        return Ok(0);
    };
    push_watermarks(state, slot)
}

fn watermarks_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    push_watermarks(state, slot)
}

fn push_watermarks(state: &mut LuaState, slot: u32) -> LuaResult<u32> {
    let row = borrow_state(state)?
        .scenario_observations
        .upgrades
        .watermarks
        .get(&slot)
        .copied();
    let Some(row) = row else { return Ok(0) };
    state.push(Val::Num(f64::from(row.character)));
    state.push(Val::Num(f64::from(row.account)));
    Ok(2)
}

#[cfg(test)]
#[test]
fn item_upgrade_watermarks_share_slot_rows() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetItemUpgradeWatermarks('{"itemSlots":{"6948":1,"19019":2},"watermarks":{"1":{"character":520,"account":525},"2":{"character":540,"account":546}}}')
        assert(C_ItemUpgrade.GetHighWatermarkSlotForItem(6948) == 1)
        assert(C_ItemUpgrade.GetHighWatermarkSlotForItem('item:19019') == 2)
        local c,a = C_ItemUpgrade.GetHighWatermarkForItem(6948)
        assert(c == 520 and a == 525)
        c,a = C_ItemUpgrade.GetHighWatermarkForItem('item:19019')
        assert(c == 540 and a == 546)
        c,a = C_ItemUpgrade.GetHighWatermarkForSlot(2)
        assert(c == 540 and a == 546)
        c,a = C_ItemUpgrade.GetHighWatermarkForSlot(1)
        assert(c == 520 and a == 525)
        A_Admin.SetItemUpgradeWatermarks('{}')
        assert(select('#', C_ItemUpgrade.GetHighWatermarkSlotForItem(6948)) == 0)
        assert(select('#', C_ItemUpgrade.GetHighWatermarkForItem(6948)) == 0)
        assert(select('#', C_ItemUpgrade.GetHighWatermarkForSlot(2)) == 0)
    "#).unwrap();
}
