use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::{ItemDescriptor, parse_bounded_item_link};
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{find_identity_slot, identity_at};
use crate::c_api::item_spell::item_link_for_id;
use crate::client_profile::ACTIVE;
use crate::item_values::stats::TotalKind;
use crate::item_values::stats::{TotalKind, rating_per_percent, totals};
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
    pub place: ItemSlot,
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
            let descriptor = descriptor_at(sim, ItemSlot::Bag(*bag, *slot))?;
            (descriptor.item_id == *item_id).then_some(descriptor)
        }
        ItemIdentity::Owned(identity) => descriptor_at(sim, find_identity_slot(sim, *identity)?),
        ItemIdentity::Hyperlink(link) => Some(parse_bounded_item_link(link)?.descriptor),
    }
}
/// The item in `place`, with the gems and bonuses of its own link.
fn descriptor_at(sim: &SimState, place: ItemSlot) -> Option<ItemDescriptor> {
    let item_id = place.item_id(sim)?;
    let link = match place {
        ItemSlot::Bag(bag, slot) => sim.bag_items.get(&(bag, slot))?.hyperlink.as_ref(),
        ItemSlot::Equipment(slot) => {
            let equipped = sim.player.equipped_items.get(&slot);
            equipped.and_then(|item| item.hyperlink.as_ref())
        }
    };
    let descriptor = match link {
        Some(link) => parse_bounded_item_link(link)?.descriptor,
        None => ItemDescriptor::catalog(item_id),
    };
    (descriptor.item_id == item_id).then_some(descriptor)
}

pub fn selected_equipment(sim: &SimState, slot: i32) -> Option<SelectedItem> {
    let equipped = sim.player.equipped_items.get(&slot)?;
    let link = equipped.hyperlink.clone();
    let link = link.or_else(|| item_link_for_id(sim, equipped.item_id))?;
    Some(SelectedItem {
        link,
        place: ItemSlot::Equipment(slot),
    })
}

/// A number that the shown item changes.
#[derive(Debug)]
pub struct Change {
    pub kind: TotalKind,
    pub label: String,
    /// A rating that Forever shows in percent has the number of the rating for 1%.
    pub per_percent: Option<f64>,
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
