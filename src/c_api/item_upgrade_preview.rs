//! Supplied owned-item upgrade previews and free bag-item preview transitions.
use super::item_location::ItemSlot;
use super::item_spell::item_equip::{ensure_identity, find_identity_slot, identity_at};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UpgradePreview {
    info: serde_json::Value,
    current_item_level: u32,
    is_pvp_item_level: bool,
    #[serde(default)]
    is_bound: bool,
    #[serde(default)]
    effects: Vec<(String, Option<String>)>,
    #[serde(default)]
    pvp_levels: Option<(u32, u32)>,
}

#[derive(Default)]
pub(crate) struct ItemUpgradePreviews {
    supplied: HashMap<u32, UpgradePreview>,
    advanced: HashMap<u64, UpgradePreview>,
    selected: Option<u64>,
}

pub(crate) fn select_item(sim: &mut SimState, slot: Option<ItemSlot>) {
    sim.item_upgrade_previews.selected = slot.and_then(|slot| ensure_identity(sim, slot));
}

// VERIFIED (R88h201, Retail 70688): level, link and tooltip resolve the same
// selected instance. Simulator identity remains stable when an item moves.
pub(crate) fn selected_slot(sim: &SimState) -> Option<ItemSlot> {
    find_identity_slot(sim, sim.item_upgrade_previews.selected?)
}

pub(crate) fn owned_level(sim: &SimState, slot: ItemSlot) -> Option<u32> {
    owned_level_by_identity(sim, identity_at(sim, slot))
}

pub(crate) fn owned_level_by_identity(sim: &SimState, identity: Option<u64>) -> Option<u32> {
    let preview = sim.item_upgrade_previews.advanced.get(&identity?)?;
    Some(preview.current_item_level)
}

pub(crate) fn preview_level(sim: &SimState, slot: ItemSlot) -> Option<u32> {
    Some(preview_for_slot(sim, slot)?.current_item_level)
}

fn preview_for_slot(sim: &SimState, slot: ItemSlot) -> Option<&UpgradePreview> {
    let previews = &sim.item_upgrade_previews;
    let identity = identity_at(sim, slot)?;
    previews
        .advanced
        .get(&identity)
        .or_else(|| previews.supplied.get(&slot.item_id(sim)?))
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_ItemUpgrade")?;
    // ItemUpgradeDocumentation.lua:94–157; records are supplied, not derived.
    for (name, handler) in [
        ("GetItemUpgradeItemInfo", item_info as RustFn),
        ("GetItemHyperlink", hyperlink),
        ("IsItemBound", is_bound),
        ("UpgradeItem", upgrade),
        ("GetItemUpgradeCurrentLevel", current_level),
        ("GetNumItemUpgradeEffects", effect_count),
        ("GetItemUpgradeEffect", effect),
        ("GetItemUpgradePvpItemLevelDeltaValues", pvp_levels),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetItemUpgradePreview", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let preview: UpgradePreview = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid item upgrade preview: {error}")))?;
    if !preview.info.is_object() {
        return Err(runtime_error("upgrade preview info must be an object"));
    }
    borrow_state_mut(state)?
        .item_upgrade_previews
        .supplied
        .insert(item_id, preview);
    Ok(0)
}

fn selected_preview(state: &mut LuaState) -> LuaResult<Option<UpgradePreview>> {
    let Some(slot) = super::item_spell::current_item_upgrade_location(state) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(preview_for_slot(&sim, slot).cloned())
}

fn item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(preview) = selected_preview(state)? else {
        return Ok(0);
    };
    let value = super::helpers::allocate_lua_value_from_json(state, &preview.info);
    state.push(value);
    Ok(1)
}

fn current_level(state: &mut LuaState) -> LuaResult<u32> {
    let Some(preview) = selected_preview(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(preview.current_item_level)));
    state.push(Val::Bool(preview.is_pvp_item_level));
    Ok(2)
}

fn effect_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = selected_preview(state)?.map_or(0, |preview| preview.effects.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn effect(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some((original, upgrade)) = selected_preview(state)?.and_then(|preview| {
        let offset = index.checked_sub(1)? as usize;
        preview.effects.get(offset).cloned()
    }) else {
        return Ok(0);
    };
    let original = create_string(state, &original);
    let upgraded = upgrade.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(original);
    state.push(upgraded);
    Ok(2)
}

fn pvp_levels(state: &mut LuaState) -> LuaResult<u32> {
    let Some((current, upgraded)) = selected_preview(state)?.and_then(|preview| preview.pvp_levels)
    else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(current)));
    state.push(Val::Num(f64::from(upgraded)));
    Ok(2)
}

fn hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = super::item_spell::current_item_upgrade_location(state) else {
        return Ok(0);
    };
    let link = {
        let sim = borrow_state(state)?;
        let captured = match slot {
            ItemSlot::Bag(bag, index) => sim
                .bag_items
                .get(&(bag, index))
                .and_then(|item| item.hyperlink.clone()),
            ItemSlot::Equipment(index) => {
                super::item_spell::resolve_equipped_location_item(&sim, index)
                    .and_then(|(_, link)| link)
            }
        };
        captured.or_else(|| {
            slot.item_id(&sim)
                .and_then(super::item_spell::item_link_for_id)
        })
    };
    let Some(link) = link else { return Ok(0) };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn is_bound(state: &mut LuaState) -> LuaResult<u32> {
    let bound = selected_preview(state)?.is_some_and(|preview| preview.is_bound);
    state.push(Val::Bool(bound));
    Ok(1)
}

// INFERRED: a supplied, free and eligible transition advances the preview.
// A paid or unknown-cost request fails without mutating the host item.
fn upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let count = Option::<u32>::from_stack(state, 1)?.unwrap_or(1);
    let location = super::item_spell::current_item_upgrade_location(state);
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    // Equipped selection is supported, but its upgrade transaction is not established.
    let Some(slot @ ItemSlot::Bag(bag, _)) = location else {
        dispatch_event_now(state, "ITEM_UPGRADE_FAILED", &[])?;
        return Ok(0);
    };
    let completed = advance_owned_preview(&mut *borrow_state_mut(state)?, slot, count);
    if completed {
        dispatch_event_now(state, "ITEM_UPGRADE_MASTER_UPDATE", &[])?;
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(bag))])?;
    } else {
        dispatch_event_now(state, "ITEM_UPGRADE_FAILED", &[])?;
    }
    Ok(0)
}

fn advance_owned_preview(sim: &mut SimState, slot: ItemSlot, count: u32) -> bool {
    let Some(identity) = identity_at(sim, slot) else {
        return false;
    };
    let Some(mut preview) = preview_for_slot(sim, slot).cloned() else {
        return false;
    };
    if !advance_free_preview(&mut preview, count) {
        return false;
    }
    sim.item_upgrade_previews.advanced.insert(identity, preview);
    true
}

fn free_rank(row: &serde_json::Value) -> bool {
    row.get("failureMessage")
        .is_none_or(serde_json::Value::is_null)
        && ["currencyCostsToUpgrade", "itemCostsToUpgrade"]
            .iter()
            .all(|key| {
                row.get(key)
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(Vec::is_empty)
            })
}

fn next_level(preview: &UpgradePreview, count: usize) -> Option<(u64, u32)> {
    let info = &preview.info;
    let rank = info["currUpgrade"].as_u64()?;
    let target = rank.checked_add(count as u64)?;
    if count == 0
        || target > info["maxUpgrade"].as_u64()?
        || info["itemUpgradeable"].as_bool() != Some(true)
    {
        return None;
    }
    let rows = info["upgradeLevelInfos"].as_array()?;
    if !rows.get(1..=count)?.iter().all(free_rank) {
        return None;
    }
    let increment = u32::try_from(rows[count]["itemLevelIncrement"].as_u64()?).ok()?;
    Some((target, increment))
}

fn advance_free_preview(preview: &mut UpgradePreview, count: u32) -> bool {
    let Some((target, increment)) = next_level(preview, count as usize) else {
        return false;
    };
    let Some(level) = preview.current_item_level.checked_add(increment) else {
        return false;
    };
    preview.current_item_level = level;
    preview.is_bound = true;
    preview.info["currUpgrade"] = serde_json::json!(target);
    let rows = preview.info["upgradeLevelInfos"]
        .as_array_mut()
        .expect("validated rows");
    rows.drain(..count as usize);
    for row in rows {
        if let Some(delta) = row["itemLevelIncrement"].as_u64() {
            row["itemLevelIncrement"] =
                serde_json::json!(delta.saturating_sub(u64::from(increment)));
        }
    }
    true
}
