//! The worn items that the comparison tooltips show.
//!
//! VERIFIED for Mists (clean room answer 339, part 3) and for Retail, PTR and Forever (answer 392,
//! b); INFERRED for Era, Anniversary and Wrath.

use super::model::{stat_changes, supported_slots};
use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::parse_bounded_item_link;
use crate::c_api::item_spell::cursor_slot_compatibility::{goes_in_ranged_slot, is_ranged_type};
use crate::c_api::item_spell::item_equip::{dual_wield, takes_both_hands};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemKind;
use crate::lua_api::state::SimState;

pub(super) const MAIN_HAND: i32 = 16;
const OFF_HAND: i32 = 17;
const RANGED: i32 = 18;

// Inventory types.
const ONE_HAND: u8 = 13;
const SHIELD: u8 = 14;
const BOW: u8 = 15;
const TWO_HAND: u8 = 17;
const MAIN_HAND_WEAPON: u8 = 21;
const OFF_HAND_WEAPON: u8 = 22;
const HELD_IN_OFF_HAND: u8 = 23;
const THROWN: u8 = 25;
const GUN_CROSSBOW_WAND: u8 = 26;

/// The worn slots of the first and the second comparison tooltip.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct WornComparison {
    pub first: i32,
    pub second: Option<i32>,
    /// The shown item needs both hands and replaces a main hand item that does not: the first
    /// tooltip has the changes of both hands, also when the off hand is empty.
    pub combined: bool,
    pub in_hands: bool,
}

/// `None` when nothing is worn in a slot that the item of `link` replaces.
pub(crate) fn worn_comparison(sim: &SimState, link: &str) -> Option<WornComparison> {
    worn_items_for(sim, parse_bounded_item_link(link)?.descriptor.item_id)
}

/// `worn_comparison` for an item ID.
pub(super) fn worn_items_for(sim: &SimState, item_id: u32) -> Option<WornComparison> {
    let kind = sim.item_kind(item_id)?;
    let slots = if is_compared_in_ranged_slot(kind.inventory_type) {
        &[RANGED]
    } else {
        supported_slots(kind.inventory_type)
    };
    if slots.is_empty() {
        return hand_comparison(sim, Hands::of_item(sim, item_id)?);
    }
    let worn = slots.iter().copied().filter(|&slot| is_worn(sim, slot));
    let (first, second) = primary_and_additional(worn)?;
    Some(WornComparison {
        first,
        second,
        combined: false,
        in_hands: false,
    })
}

/// Forever has a ranged slot too (`INVSLOT_RANGED`), which `goes_in_ranged_slot` does not know.
fn is_compared_in_ranged_slot(inventory_type: u8) -> bool {
    let is_forever = matches!(ACTIVE, ClientProfile::WowForever);
    goes_in_ranged_slot(inventory_type) || (is_forever && is_ranged_type(inventory_type))
}

/// The second worn item is the first one of the comparison. `worn` is in slot order.
fn primary_and_additional(mut worn: impl Iterator<Item = i32>) -> Option<(i32, Option<i32>)> {
    let first = worn.next()?;
    Some(match worn.next() {
        Some(second) => (second, Some(first)),
        None => (first, None),
    })
}

fn is_worn(sim: &SimState, slot: i32) -> bool {
    sim.player.equipped_items.contains_key(&slot)
}

/// The hands that can hold an item.
pub(super) struct Hands {
    pub main: bool,
    pub off: bool,
    /// A two-hand weapon or a bow, gun or crossbow that leaves no free hand.
    pub needs_both: bool,
}

impl Hands {
    /// `None` for an item that no hand holds.
    pub(super) fn of_item(sim: &SimState, item_id: u32) -> Option<Self> {
        let kind = sim.item_kind(item_id)?;
        if is_compared_in_ranged_slot(kind.inventory_type) {
            return None;
        }
        let takes_both = takes_both_hands(sim, item_id, [None; 2]);
        // An unknown dual wield counts as none.
        let dual_wields = dual_wield(sim) == Some(true);
        let (main, off) = match kind.inventory_type {
            ONE_HAND => (true, dual_wields),
            SHIELD | HELD_IN_OFF_HAND => (false, true),
            BOW | MAIN_HAND_WEAPON | THROWN | GUN_CROSSBOW_WAND => (true, false),
            TWO_HAND => (true, !takes_both),
            OFF_HAND_WEAPON => (false, dual_wields),
            _ => return None,
        };
        Some(Self {
            main,
            off,
            needs_both: takes_both || is_two_hand_ranged(&kind),
        })
    }
}

fn is_two_hand_ranged(kind: &ItemKind) -> bool {
    const GUN_AND_CROSSBOW: [u8; 2] = [3, 18];
    kind.inventory_type == BOW
        || (kind.inventory_type == GUN_CROSSBOW_WAND && GUN_AND_CROSSBOW.contains(&kind.subclass))
}

fn hand_comparison(sim: &SimState, shown: Hands) -> Option<WornComparison> {
    let off_is_worn = is_worn(sim, OFF_HAND);
    let main_is_worn = is_worn(sim, MAIN_HAND);
    let main_needs_both = worn_item_needs_both_hands(sim, MAIN_HAND);
    if main_is_worn && (shown.main || main_needs_both) {
        let replaces_off = shown.needs_both || shown.off;
        let has_second = off_is_worn && !main_needs_both && replaces_off;
        return Some(WornComparison {
            first: MAIN_HAND,
            second: has_second.then_some(OFF_HAND),
            combined: shown.needs_both && !main_needs_both,
            in_hands: true,
        });
    }
    (off_is_worn && (shown.off || shown.needs_both)).then_some(WornComparison {
        first: OFF_HAND,
        second: None,
        combined: false,
        in_hands: true,
    })
}

pub(super) fn worn_item_needs_both_hands(sim: &SimState, slot: i32) -> bool {
    let item = sim.player.equipped_items.get(&slot);
    item.and_then(|item| Hands::of_item(sim, item.item_id))
        .is_some_and(|hands| hands.needs_both)
}

/// The stats that change when the item of `shown` replaces the worn items, in label order.
/// Empty when an item has no supplied stats.
pub(crate) fn link_stat_changes(
    sim: &SimState,
    shown: String,
    worn: String,
    also_worn: Option<String>,
) -> Vec<(String, i64)> {
    let also_worn = also_worn.map(ComparisonItem::of_link);
    let changes = stat_changes(
        sim,
        &ComparisonItem::of_link(shown),
        &ComparisonItem::of_link(worn),
        also_worn.as_ref(),
        false,
    );
    let changes = changes.into_iter().flatten();
    changes
        .map(|(label, amount)| (label.to_owned(), amount))
        .collect()
}

impl ComparisonItem {
    fn of_link(link: String) -> Self {
        Self {
            identity: ItemIdentity::Hyperlink(link),
            override_level: None,
        }
    }
}
