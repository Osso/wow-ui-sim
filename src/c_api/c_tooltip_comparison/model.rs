//! The items of `GetItemComparisonInfo` and the stat rows of `GetItemComparisonDelta`.
//!
//! The selection is that of clean room answer 392, b (VERIFIED on Retail, PTR and Forever). The
//! stat rows are INFERRED: they use only the stats that a host supplied.

use std::collections::BTreeMap;

use super::bag_partner::find_bag_partners;
use super::worn::worn_items_for;
use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::{ItemDescriptor, parse_bounded_item_link};
use crate::c_api::item_spell::item_link_for_id;
use crate::c_api::item_tooltip::ItemTooltipStat;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.TooltipComparisonMethod`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Method {
    Single = 0,
    WithBothHands = 1,
    WithBagMainHandItem = 2,
    WithBagOffHandItem = 3,
}

#[derive(Debug)]
pub(super) struct Selection {
    pub method: Method,
    pub item: SelectedItem,
    pub additional_items: Vec<SelectedItem>,
}

#[derive(Debug)]
pub(super) struct SelectedItem {
    pub link: String,
    pub guid: Option<String>,
}

struct ResolvedItem {
    id: u32,
    info: crate::items::ItemInfo,
    level: Option<u16>,
}

fn resolve(sim: &SimState, item: &ComparisonItem) -> Option<ResolvedItem> {
    let descriptor = resolve_descriptor(sim, &item.identity)?;
    let info = descriptor.resolve(sim, sim.player.level).ok()??;
    let level = match item.override_level {
        Some(level) => u16::try_from(level).ok(),
        None => Some(owned_comparison_level(sim, &item.identity).unwrap_or(info.item_level)),
    };
    Some(ResolvedItem {
        id: descriptor.item_id,
        info,
        level,
    })
}

fn resolve_descriptor(sim: &SimState, identity: &ItemIdentity) -> Option<ItemDescriptor> {
    match identity {
        ItemIdentity::Guid { bag, slot, item_id } => {
            let instance = sim.bag_items.get(&(*bag, *slot))?;
            if instance.item_id != *item_id {
                return None;
            }
            let descriptor = match &instance.hyperlink {
                Some(link) => parse_bounded_item_link(link)?.descriptor,
                None => ItemDescriptor::catalog(*item_id),
            };
            (descriptor.item_id == *item_id).then_some(descriptor)
        }
        ItemIdentity::Owned(identity) => {
            let slot = crate::c_api::item_spell::item_equip::find_identity_slot(sim, *identity)?;
            Some(ItemDescriptor::catalog(slot.item_id(sim)?))
        }
        ItemIdentity::Hyperlink(link) => Some(parse_bounded_item_link(link)?.descriptor),
    }
}

pub(super) fn owned_comparison_level(sim: &SimState, identity: &ItemIdentity) -> Option<u16> {
    #[cfg(feature = "retail-12-1-5")]
    if let ItemIdentity::Owned(id) = identity {
        return crate::c_api::item_upgrade_preview::owned_level_by_identity(sim, Some(*id))
            .and_then(|level| u16::try_from(level).ok());
    }
    let _ = (sim, identity);
    None
}

/// The slots of worn armor and accessories. The hands have their own rules: see `worn`.
pub(crate) fn supported_slots(inventory_type: u8) -> &'static [i32] {
    match inventory_type {
        1 => &[1],       // head
        2 => &[2],       // neck
        3 => &[3],       // shoulders
        4 => &[4],       // shirt
        5 | 20 => &[5],  // chest/robe
        6 => &[6],       // waist
        7 => &[7],       // legs
        8 => &[8],       // feet
        9 => &[9],       // wrist
        10 => &[10],     // hands
        11 => &[11, 12], // rings
        12 => &[13, 14], // trinkets
        16 => &[15],     // back
        19 => &[19],     // tabard
        _ => &[],
    }
}

pub(super) fn select(
    state: &LuaState,
    comparison: &ComparisonItem,
) -> LuaResult<Option<Selection>> {
    let sim = borrow_state(state)?;
    Ok(select_items(&sim, comparison))
}

fn select_items(sim: &SimState, comparison: &ComparisonItem) -> Option<Selection> {
    let shown = resolve(sim, comparison)?;
    let worn = worn_items_for(sim, shown.id)?;
    let item = selected_equipment(sim, worn.first)?;
    if let Some((method, partners)) = find_bag_partners(sim, shown.id, &comparison.identity) {
        return Some(Selection {
            method,
            item,
            additional_items: partners,
        });
    }
    let method = if worn.combined {
        Method::WithBothHands
    } else {
        Method::Single
    };
    let second = worn.second.and_then(|slot| selected_equipment(sim, slot));
    Some(Selection {
        method,
        item,
        additional_items: second.into_iter().collect(),
    })
}

fn selected_equipment(sim: &SimState, slot: i32) -> Option<SelectedItem> {
    let equipped = sim.player.equipped_items.get(&slot)?;
    let link = equipped.hyperlink.clone();
    let link = link.or_else(|| item_link_for_id(sim, equipped.item_id))?;
    Some(SelectedItem {
        link,
        guid: upgraded_copy_guid(sim, equipped.owned_identity),
    })
}

/// Retail's original comparison manager prefers a GUID over the hyperlink.
/// Use the owned token where the upgraded presentation differs from the catalog.
pub(super) fn upgraded_copy_guid(sim: &SimState, identity: Option<u64>) -> Option<String> {
    let identity = identity?;
    owned_comparison_level(sim, &ItemIdentity::Owned(identity))?;
    Some(crate::c_api::item_spell::item_equip::owned_tooltip_guid(
        identity,
    ))
}

fn stats<'a>(sim: &'a SimState, item: &ComparisonItem) -> Option<&'a [ItemTooltipStat]> {
    let resolved = resolve(sim, item)?;
    sim.item_tooltip_inputs
        .get(&(resolved.id, resolved.level?))
        .map(|input| input.stats.as_slice())
}

fn accumulate<'a>(delta: &mut BTreeMap<&'a str, i64>, rows: &'a [ItemTooltipStat], sign: i64) {
    for row in rows {
        *delta.entry(&row.label).or_default() += sign * i64::from(row.amount);
    }
}

pub(super) fn delta(
    state: &LuaState,
    candidate: &ComparisonItem,
    equipped: &ComparisonItem,
    paired: Option<&ComparisonItem>,
    add_paired: bool,
) -> LuaResult<Option<Vec<String>>> {
    let sim = borrow_state(state)?;
    // Host-supplied labels, deterministic order, no invented native colors or text.
    let changes = stat_changes(&sim, candidate, equipped, paired, add_paired);
    Ok(changes.map(|changes| {
        changes
            .into_iter()
            .map(|(label, amount)| format!("{amount:+} {label}"))
            .collect()
    }))
}

/// The amounts that differ, by label. `None` when an item has no supplied stats.
pub(super) fn stat_changes<'a>(
    sim: &'a SimState,
    candidate: &ComparisonItem,
    equipped: &ComparisonItem,
    paired: Option<&ComparisonItem>,
    add_paired: bool,
) -> Option<BTreeMap<&'a str, i64>> {
    let mut delta = BTreeMap::new();
    accumulate(&mut delta, stats(sim, candidate)?, 1);
    accumulate(&mut delta, stats(sim, equipped)?, -1);
    if let Some(paired) = paired {
        // Inferred from the original manager: an optional bag pair augments
        // the candidate side; replacing both equipped hands subtracts the pair.
        accumulate(
            &mut delta,
            stats(sim, paired)?,
            if add_paired { 1 } else { -1 },
        );
    }
    delta.retain(|_, amount| *amount != 0);
    Some(delta)
}
