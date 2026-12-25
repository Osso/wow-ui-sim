//! The item that `GameTooltip:GetItem` returns on Mists, Era, Anniversary and Wrath.
//!
//! VERIFIED consumer: `local name, link = self:GetItem()` in the Mists
//! `Blizzard_PTRFeedback_Tooltips.lua:54`. Wrath is INFERRED.

use super::content::lua_number;
use crate::c_api::item_spell::{container_item_link, item_link_for_id};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::inventory_probes::inventory_item_link;
use crate::lua_api::globals::missing_surface::tooltip_info::shown_item_id;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, table_get, table_set,
    val_to_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const LINK_KEY: &str = "hyperlink";

/// Writes the link of the shown item into the payload that `getter` built.
pub(super) fn stamp_link(
    state: &mut LuaState,
    tooltip: Val,
    getter: &str,
    args: &[Val],
) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let Some(item_id) = shown_item_id(state, tooltip) else {
        return Ok(());
    };
    let catalog = item_link_for_id(&*borrow_state(state)?, item_id);
    let Some(link) = instance_link(state, getter, args, catalog.as_deref())?.or(catalog) else {
        return Ok(());
    };
    let saved_top = state.top;
    state.push(tooltip);
    let link = create_string(state, &link);
    table_set(state, tooltip, LINK_KEY, link);
    state.top = saved_top;
    Ok(())
}

/// The link of the carried or named item itself, with its enchants and gems.
fn instance_link(
    state: &mut LuaState,
    getter: &str,
    args: &[Val],
    catalog: Option<&str>,
) -> LuaResult<Option<String>> {
    match (getter, args) {
        ("GetBagItem", &[bag, slot]) => {
            let position = lua_number(state, bag).zip(lua_number(state, slot));
            let sim = borrow_state(state)?;
            Ok(position
                .and_then(|(bag, slot)| sim.bag_items.get(&(bag as i32, slot as i32)))
                .and_then(|item| container_item_link(&sim, item)))
        }
        ("GetInventoryItem", &[unit, slot]) => {
            let unit = val_to_string(state, unit).unwrap_or_default();
            let slot = lua_number(state, slot).map(|slot| slot as i32);
            slot.map_or(Ok(None), |slot| inventory_item_link(state, &unit, slot))
        }
        ("GetHyperlink", &[link, ..]) => Ok(val_to_string(state, link)
            .zip(catalog)
            .and_then(|(link, catalog)| complete_link(&link, catalog))),
        _ => Ok(None),
    }
}

/// A bare `item:6948:...` takes the color and the name of the catalog link.
fn complete_link(link: &str, catalog: &str) -> Option<String> {
    if link.contains("|h[") {
        return Some(link.to_string());
    }
    let (color, rest) = catalog.split_once("|H")?;
    let (_, name) = rest.split_once("|h")?;
    Some(format!("{color}|H{link}|h{name}"))
}

/// Keeps the link of the payload on the tooltip. Its rows were replaced just before.
pub(super) fn record(state: &mut LuaState, tooltip_id: u64, tooltip: Val) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let link = table_get(state, tooltip, LINK_KEY);
    let link = val_to_string(state, link);
    let mut sim = borrow_state_mut(state)?;
    sim.tooltips.entry(tooltip_id).or_default().item_link = link;
    Ok(())
}

/// `name, link` of the shown item. With no item the original clients return zero values
/// and the other clients two nils.
pub(super) fn get_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let link = borrow_state(state)?
        .tooltips
        .get(&id)
        .and_then(|tooltip| tooltip.item_link.clone());
    if link.is_none() && !ACTIVE.shares_retail_12_api() {
        return Ok(0);
    }
    let name = link.as_deref().and_then(link_name).map(str::to_owned);
    for text in [name, link] {
        let value = text.map_or(Val::Nil, |text| create_string(state, &text));
        state.push(value);
    }
    Ok(2)
}

fn link_name(link: &str) -> Option<&str> {
    let (_, text) = link.split_once("|h[")?;
    text.rsplit_once("]|h").map(|(name, _)| name)
}
