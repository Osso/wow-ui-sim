use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::{ItemDescriptor, parse_bounded_item_link};
use crate::c_api::item_spell::item_link_for_id;
use crate::client_profile::ACTIVE;
use crate::item_values::stats::TotalKind;
use crate::items::ItemInfo;
use crate::lua_api::state::SimState;
pub(super) use sim_base::c_api::c_tooltip_comparison::model::owned_comparison_level;
pub(crate) use sim_base::c_api::c_tooltip_comparison::model::supported_slots;

/// `Enum.TooltipComparisonMethod`.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    Single = 0,
    WithBothHands = 1,
    WithBagMainHandItem = 2,
    WithBagOffHandItem = 3,
}

#[derive(Debug)]
pub struct Selection {
    pub method: Method,
    pub item: SelectedItem,
    pub additional_items: Vec<SelectedItem>,
}

#[derive(Debug)]
pub struct SelectedItem {
    pub link: String,
    pub guid: Option<String>,
}

pub struct ResolvedItem {
    pub id: u32,
    pub level: Option<u16>,
    /// With the bonuses of the link, such as a socket.
    pub info: ItemInfo,
}

pub fn resolve(sim: &SimState, item: &ComparisonItem) -> Option<ResolvedItem> {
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

pub fn selected_equipment(sim: &SimState, slot: i32) -> Option<SelectedItem> {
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
pub fn upgraded_copy_guid(sim: &SimState, identity: Option<u64>) -> Option<String> {
    let identity = identity?;
    owned_comparison_level(sim, &ItemIdentity::Owned(identity))?;
    Some(crate::c_api::item_spell::item_equip::owned_tooltip_guid(
        identity,
    ))
}

/// A number that the shown item changes.
#[derive(Debug)]
pub struct Change {
    pub kind: TotalKind,
    pub label: String,
    pub amount: f64,
}

/// The attack powers have no change (VERIFIED on Retail, answer 661, 15; INFERRED on PTR and Forever).
pub fn is_left_out(name: &str) -> bool {
    const LEFT_OUT: [&str; 2] = [
        "ITEM_MOD_ATTACK_POWER_SHORT",
        "ITEM_MOD_RANGED_ATTACK_POWER_SHORT",
    ];
    ACTIVE.shares_retail_12_api() && LEFT_OUT.contains(&name)
}

pub fn accumulate(changes: &mut Vec<Change>, rows: Vec<Change>, sign: f64) {
    for row in rows {
        let amount = sign * row.amount;
        match changes.iter_mut().find(|change| change.label == row.label) {
            Some(change) => change.amount += amount,
            None => changes.push(Change { amount, ..row }),
        }
    }
}

impl Change {
    /// The damage per second has one decimal. A lost socket has a row on Retail (VERIFIED, answer 661, 15), INFERRED
    /// on PTR and Forever. INFERRED: it has none on the older clients.
    pub fn is_shown(&self) -> bool {
        match self.kind {
            TotalKind::DamagePerSecond => (self.amount * 10.0).round() != 0.0,
            TotalKind::Stat(_) => self.amount != 0.0,
            TotalKind::Socket(_) => {
                self.amount > 0.0 || ACTIVE.shares_retail_12_api() && self.amount < 0.0
            }
        }
    }
}
