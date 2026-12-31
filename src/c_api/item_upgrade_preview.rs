//! Supplied owned-item upgrade previews and free bag-item preview transitions.
use super::item_location::ItemSlot;
use super::item_spell::item_equip::{ensure_identity, find_identity_slot, identity_at};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::table::Table;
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

/// Clients whose vendor UI reads `C_ItemUpgrade` previews.
pub(crate) fn is_supported() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
    )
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

/// `C_Item.GetItemUpgradeInfo(itemInfo)` (answer 647, G): nil without an item record; the track only from a supplied
/// record. INFERRED: the levels of an item without a track are 0.
#[cfg(modern_retail_api)]
pub(super) fn upgrade_info(state: &mut LuaState) -> LuaResult<u32> {
    let item = Val::from_stack(state, 1)?;
    let item = super::item_spell::parse_item_id_key(state, item)
        .ok_or_else(|| runtime_error("Usage: C_Item.GetItemUpgradeInfo(itemInfo)"))?;
    let info = item_upgrade_record(&*borrow_state(state)?, item);
    let value = match info {
        Some(info) => super::helpers::allocate_lua_value_from_json(state, &info),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn item_upgrade_record(sim: &SimState, item: u32) -> Option<serde_json::Value> {
    let Some(preview) = sim.item_upgrade_previews.supplied.get(&item) else {
        sim.item_info(item)?;
        return Some(serde_json::json!({ "currentLevel": 0, "maxLevel": 0, "maxItemLevel": 0 }));
    };
    let info = &preview.info;
    Some(serde_json::json!({
        "currentLevel": info["currUpgrade"],
        "maxLevel": info["maxUpgrade"],
        "maxItemLevel": info["maxItemLevel"],
        "trackString": info["customUpgradeString"],
    }))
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
        ("UpgradeItem", upgrade),
        ("GetNumItemUpgradeEffects", effect_count),
        ("GetItemUpgradeEffect", effect),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    if ACTIVE != ClientProfile::Mists {
        register_retail_queries(state, ns)?;
    }
    Ok(())
}

fn register_retail_queries(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, handler) in [
        ("IsItemBound", is_bound as RustFn),
        ("GetItemUpgradeCurrentLevel", current_level),
        ("GetItemUpgradePvpItemLevelDeltaValues", pvp_levels),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !is_supported() {
        return Ok(builder);
    }
    let builder = builder.set_function("SetItemUpgradePreview", supply)?;
    if ACTIVE != ClientProfile::Mists {
        return Ok(builder);
    }
    builder.set_function("SetCurrencyQuantity", supply_currency_quantity)
}

/// The Justice or Valor a Mists character holds to pay for upgrades, as stored:
/// hundredths for both.
fn supply_currency_quantity(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let quantity = u32::from_stack(state, 2)?;
    let quantity = i32::try_from(quantity).map_err(|_| runtime_error("quantity is too large"))?;
    borrow_state_mut(state)?
        .currency_info
        .get_mut(&currency_id)
        .ok_or_else(|| runtime_error("unknown currency ID"))?
        .quantity = quantity;
    Ok(0)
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
                .and_then(|id| super::item_spell::item_link_for_id(&sim, id))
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

// INFERRED: a supplied, eligible transition advances the preview. Retail only
// completes free ranks; Mists charges the currencies of each rank. A failed
// request mutates nothing.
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
        if ACTIVE == ClientProfile::Mists {
            dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
        }
        dispatch_event_now(state, "ITEM_UPGRADE_MASTER_UPDATE", &[])?;
        super::new_items::publish_bag_updates(state, [bag])?;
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
    let advanced = if ACTIVE == ClientProfile::Mists {
        advance_paid_preview(sim, &mut preview, count)
    } else {
        advance_free_preview(&mut preview, count)
    };
    if !advanced {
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

/// The ranks a Mists purchase would add and their total price.
struct PaidRanks {
    target: u64,
    levels: u32,
    costs: HashMap<i32, i64>,
}

// Mists rows are absolute: row `currUpgrade` is the current rank
// (`Blizzard_ItemUpgradeUI.lua` `ItemUpgradeFrame_GetUpgradeInfo`).
// VERIFIED (request 92): a row's `itemLevelIncrement` is the difference to the
// previous rank, so bought ranks add their sum.
fn paid_ranks(info: &serde_json::Value, count: usize) -> Option<PaidRanks> {
    let rank = usize::try_from(info["currUpgrade"].as_u64()?).ok()?;
    let target = rank.checked_add(count)?;
    if count == 0 || target as u64 > info["maxUpgrade"].as_u64()? {
        return None;
    }
    let mut ranks = PaidRanks {
        target: target as u64,
        levels: 0,
        costs: HashMap::new(),
    };
    for row in info["upgradeLevelInfos"]
        .as_array()?
        .get(rank + 1..=target)?
    {
        add_rank(&mut ranks, row)?;
    }
    Some(ranks)
}

fn add_rank(ranks: &mut PaidRanks, row: &serde_json::Value) -> Option<()> {
    let increment = u32::try_from(row["itemLevelIncrement"].as_u64()?).ok()?;
    ranks.levels = ranks.levels.checked_add(increment)?;
    for cost in row["currencyCostsToUpgrade"].as_array()? {
        let id = i32::try_from(cost["currencyID"].as_i64()?).ok()?;
        let amount = u32::try_from(cost["cost"].as_u64()?).ok()?;
        *ranks.costs.entry(id).or_default() += stored_cost(id, i64::from(amount));
    }
    Some(())
}

/// The Mists panel compares the cost with the shown quantity, so the cost is in
/// shown units.
#[cfg(feature = "client-mists")]
fn stored_cost(currency_id: i32, cost: i64) -> i64 {
    crate::lua_api::globals::currency_data::mists::stored_amount(currency_id, cost)
}

#[cfg(not(feature = "client-mists"))]
fn stored_cost(_currency_id: i32, cost: i64) -> i64 {
    cost
}

fn charge_currencies(sim: &mut SimState, costs: &HashMap<i32, i64>) -> bool {
    let affordable = costs.iter().all(|(id, cost)| {
        let held = sim.currency_info.get(id);
        held.is_some_and(|currency| i64::from(currency.quantity) >= *cost)
    });
    if !affordable {
        return false;
    }
    for (id, cost) in costs {
        if let Some(currency) = sim.currency_info.get_mut(id) {
            currency.quantity -= *cost as i32;
        }
    }
    true
}

fn advance_paid_preview(sim: &mut SimState, preview: &mut UpgradePreview, count: u32) -> bool {
    let Some(ranks) = paid_ranks(&preview.info, count as usize) else {
        return false;
    };
    let Some(level) = preview.current_item_level.checked_add(ranks.levels) else {
        return false;
    };
    if !charge_currencies(sim, &ranks.costs) {
        return false;
    }
    preview.current_item_level = level;
    preview.info["currUpgrade"] = serde_json::json!(ranks.target);
    true
}
