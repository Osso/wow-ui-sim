//! The items of `GetItemComparisonInfo` and the stat rows of `GetItemComparisonDelta`.
//!
//! The selection is that of clean room answer 392, b (VERIFIED on Retail, PTR and Forever). The
//! rows of changes are those of answer 339, 3 d (VERIFIED on Mists, INFERRED on the other clients).

use super::bag_partner::find_bag_partners;
use super::worn::worn_items_for;
use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::{ItemDescriptor, parse_bounded_item_link};
use crate::c_api::item_spell::item_link_for_id;
use crate::client_profile::ACTIVE;
use crate::global_strings::get_global_string;
use crate::item_values::stats::{TotalKind, totals};
use crate::items::ItemInfo;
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
    level: Option<u16>,
    /// With the bonuses of the link, such as a socket.
    info: ItemInfo,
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
        level,
        info,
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

/// A number that the shown item changes.
#[derive(Debug)]
pub(crate) struct Change {
    pub kind: TotalKind,
    pub label: String,
    pub amount: f64,
}

/// The numbers of the client, or the stats that a host supplied.
fn stats(sim: &SimState, item: &ComparisonItem) -> Option<Vec<Change>> {
    let resolved = resolve(sim, item)?;
    let level = resolved.level?;
    let supplied = sim.item_tooltip_inputs.get(&(resolved.id, level));
    if let Some(input) = supplied.filter(|input| !input.stats.is_empty()) {
        let stats = input.stats.iter().map(|stat| Change {
            kind: TotalKind::Stat(u16::MAX),
            label: stat.label.clone(),
            amount: stat.amount.into(),
        });
        return Some(stats.collect());
    }
    let item = ItemInfo {
        item_level: level,
        ..resolved.info
    };
    let named = totals(sim, resolved.id, &item)
        .into_iter()
        .filter(|total| !is_left_out(&total.name))
        .filter_map(|total| {
            Some(Change {
                kind: total.kind,
                label: get_global_string(&total.name)?.to_owned(),
                amount: total.amount,
            })
        });
    Some(named.collect())
}

/// The attack powers have no change (VERIFIED on Retail, answer 661, 15; INFERRED on PTR and Forever).
fn is_left_out(name: &str) -> bool {
    const LEFT_OUT: [&str; 2] = [
        "ITEM_MOD_ATTACK_POWER_SHORT",
        "ITEM_MOD_RANGED_ATTACK_POWER_SHORT",
    ];
    ACTIVE.shares_retail_12_api() && LEFT_OUT.contains(&name)
}

fn accumulate(changes: &mut Vec<Change>, rows: Vec<Change>, sign: f64) {
    for row in rows {
        let amount = sign * row.amount;
        match changes.iter_mut().find(|change| change.label == row.label) {
            Some(change) => change.amount += amount,
            None => changes.push(Change { amount, ..row }),
        }
    }
}

/// The numbers that differ. `None` without a record of an item.
pub(super) fn stat_changes(
    sim: &SimState,
    candidate: &ComparisonItem,
    equipped: &ComparisonItem,
    paired: Option<&ComparisonItem>,
    add_paired: bool,
) -> Option<Vec<Change>> {
    let mut changes = Vec::new();
    accumulate(&mut changes, stats(sim, candidate)?, 1.0);
    accumulate(&mut changes, stats(sim, equipped)?, -1.0);
    if let Some(paired) = paired {
        // Inferred from the original manager: an optional bag pair augments
        // the candidate side; replacing both equipped hands subtracts the pair.
        let sign = if add_paired { 1.0 } else { -1.0 };
        accumulate(&mut changes, stats(sim, paired)?, sign);
    }
    changes.retain(Change::is_shown);
    changes.sort_by(|one, other| (&one.kind, &one.label).cmp(&(&other.kind, &other.label)));
    Some(changes)
}

impl Change {
    /// The damage per second has one decimal. A lost socket has a row on Retail (VERIFIED, answer 661, 15), INFERRED
    /// on PTR and Forever. INFERRED: it has none on the older clients.
    fn is_shown(&self) -> bool {
        match self.kind {
            TotalKind::DamagePerSecond => (self.amount * 10.0).round() != 0.0,
            TotalKind::Stat(_) => self.amount != 0.0,
            TotalKind::Socket(_) => {
                self.amount > 0.0 || ACTIVE.shares_retail_12_api() && self.amount < 0.0
            }
        }
    }
}
