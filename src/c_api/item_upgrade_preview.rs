//! Supplied bag-item upgrade previews. No native cost/eligibility or upgrade transaction inference.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UpgradePreview {
    info: serde_json::Value,
    current_item_level: u32,
    is_pvp_item_level: bool,
    #[serde(default)]
    effects: Vec<(String, Option<String>)>,
    #[serde(default)]
    pvp_levels: Option<(u32, u32)>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_ItemUpgrade")?;
    // ItemUpgradeDocumentation.lua:94–157; records are supplied, not derived.
    for (name, handler) in [
        ("GetItemUpgradeItemInfo", item_info as RustFn),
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
        .insert(item_id, preview);
    Ok(0)
}

fn selected_preview(state: &mut LuaState) -> LuaResult<Option<UpgradePreview>> {
    let Some((bag, slot)) = super::item_spell::current_item_upgrade_location(state) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let id = super::item_location::ItemSlot::Bag(bag, slot).item_id(&sim);
    Ok(id
        .and_then(|id| sim.item_upgrade_previews.get(&id))
        .cloned())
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
