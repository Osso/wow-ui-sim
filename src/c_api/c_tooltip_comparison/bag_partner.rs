//! The bag items that complete a shown one-hand item, when the worn item needs both hands.
//!
//! VERIFIED (clean room answer 392, b, difference 2): Retail, PTR and Forever then search a partner
//! for the other hand. INFERRED: only bags 0-4 and only items that the player can use; the order
//! is item level, then place. A client can put the preference of the specialization first.

use std::cmp::Reverse;

use super::ItemIdentity;
use super::model::{Method, SelectedItem, owned_comparison_level, upgraded_copy_guid};
use super::worn::{Hands, MAIN_HAND, worn_item_needs_both_hands};
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::container_item_link;
use crate::c_api::item_spell::item_equip::{find_identity_slot, missing_requirement};
use crate::lua_api::state::SimState;
use sim_inventory::BagItem;

const CARRIED_BAGS: std::ops::RangeInclusive<i32> = 0..=4;

/// `None` when the worn item leaves a hand free, when the shown item needs both hands, or when no
/// bag item fits.
pub(super) fn find_bag_partners(
    sim: &SimState,
    shown_id: u32,
    shown: &ItemIdentity,
) -> Option<(Method, Vec<SelectedItem>)> {
    let hands = Hands::of_item(sim, shown_id)?;
    if hands.needs_both || !worn_item_needs_both_hands(sim, MAIN_HAND) {
        return None;
    }
    let partners = partners_best_first(sim, &hands, bag_place(sim, shown));
    let method = if hands.off {
        Method::WithBagMainHandItem
    } else {
        Method::WithBagOffHandItem
    };
    (!partners.is_empty()).then_some((method, partners))
}

fn partners_best_first(
    sim: &SimState,
    hands: &Hands,
    shown_place: Option<(i32, i32)>,
) -> Vec<SelectedItem> {
    let mut partners: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|(place, item)| {
            CARRIED_BAGS.contains(&place.0)
                && Some(**place) != shown_place
                && is_partner(sim, hands, item.item_id)
        })
        .collect();
    partners.sort_by_key(|(place, item)| (Reverse(partner_level(sim, item)), **place));
    partners
        .into_iter()
        .filter_map(|(_, item)| selected_partner(sim, item))
        .collect()
}

fn bag_place(sim: &SimState, shown: &ItemIdentity) -> Option<(i32, i32)> {
    match shown {
        ItemIdentity::Guid { bag, slot, .. } => Some((*bag, *slot)),
        ItemIdentity::Owned(identity) => match find_identity_slot(sim, *identity)? {
            ItemSlot::Bag(bag, slot) => Some((bag, slot)),
            ItemSlot::Equipment(_) => None,
        },
        ItemIdentity::Hyperlink(_) => None,
    }
}

fn is_partner(sim: &SimState, shown: &Hands, item_id: u32) -> bool {
    let fits = Hands::of_item(sim, item_id).is_some_and(|hands| {
        !hands.needs_both && ((shown.main && hands.off) || (shown.off && hands.main))
    });
    fits && missing_requirement(sim, item_id).is_none()
}

fn partner_level(sim: &SimState, item: &BagItem) -> Option<u16> {
    let identity = item.owned_identity.map(ItemIdentity::Owned);
    identity
        .and_then(|identity| owned_comparison_level(sim, &identity))
        .or_else(|| sim.item_info(item.item_id).map(|info| info.item_level))
}

fn selected_partner(sim: &SimState, item: &BagItem) -> Option<SelectedItem> {
    Some(SelectedItem {
        link: container_item_link(sim, item)?,
        guid: upgraded_copy_guid(sim, item.owned_identity),
    })
}
