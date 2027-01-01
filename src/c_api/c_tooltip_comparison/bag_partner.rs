//! The bag items that complete a shown one-hand item, when the worn item needs both hands.
//!
//! VERIFIED (clean room answer 392, b, difference 2): Retail, PTR and Forever then search a partner
//! for the other hand. INFERRED: only bags 0-4 and only items that the player can use; the order
//! is item level, then place. A client can put the preference of the specialization first.

use super::model::{Method, SelectedItem, owned_comparison_level};
use sim_items::c_api::c_tooltip_comparison::bag_partner::CARRIED_BAGS;
use sim_items::c_api::c_tooltip_comparison::bag_partner::bag_place;
use sim_items::c_api::c_tooltip_comparison::bag_partner::partner_level;
use std::cmp::Reverse;

use super::ItemIdentity;
use super::model::Method;
use super::model::SelectedItem;
use super::model::upgraded_copy_guid;
use super::worn::{Hands, MAIN_HAND, worn_item_needs_both_hands};
use crate::c_api::item_spell::container_item_link;
use crate::c_api::item_spell::item_equip::missing_requirement;
use crate::lua_api::state::SimState;
use sim_inventory::BagItem;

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
        .filter_map(|(place, item)| selected_partner(sim, *place, item))
        .collect()
}

fn is_partner(sim: &SimState, shown: &Hands, item_id: u32) -> bool {
    let fits = Hands::of_item(sim, item_id).is_some_and(|hands| {
        !hands.needs_both && ((shown.main && hands.off) || (shown.off && hands.main))
    });
    fits && missing_requirement(sim, item_id).is_none()
}

fn selected_partner(
    sim: &SimState,
    (bag, slot): (i32, i32),
    item: &BagItem,
) -> Option<SelectedItem> {
    Some(SelectedItem {
        link: container_item_link(sim, item)?,
        place: ItemSlot::Bag(bag, slot),
    })
}
