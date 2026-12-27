//! The worn items that the comparison tooltips of Mists, Era, Anniversary and Wrath show.
//!
//! VERIFIED for Mists (clean room answer 339, part 3); INFERRED for the other clients.

use super::model::{primary_and_additional, stat_changes, supported_slots};
use super::{ComparisonItem, ItemIdentity};
use crate::c_api::item_descriptor::parse_bounded_item_link;
use crate::c_api::item_spell::cursor_slot_compatibility::goes_in_ranged_slot;
use crate::c_api::item_spell::item_equip::{dual_wield, takes_both_hands};
use crate::items::ItemKind;
use crate::lua_api::state::SimState;

const MAIN_HAND: i32 = 16;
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
    /// The shown item replaces both hands: the first tooltip has the changes of both.
    pub combined: bool,
    pub in_hands: bool,
}

/// `None` when nothing is worn in a slot that the item of `link` replaces.
pub(crate) fn worn_comparison(sim: &SimState, link: &str) -> Option<WornComparison> {
    let item_id = parse_bounded_item_link(link)?.descriptor.item_id;
    let kind = sim.item_kind(item_id)?;
    let slots = if goes_in_ranged_slot(kind.inventory_type) {
        &[RANGED]
    } else {
        supported_slots(kind.inventory_type)
    };
    if slots.is_empty() {
        return hand_comparison(sim, Hands::of(sim, item_id, &kind)?);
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

fn is_worn(sim: &SimState, slot: i32) -> bool {
    sim.player.equipped_items.contains_key(&slot)
}

/// The hands that can hold an item.
struct Hands {
    main: bool,
    off: bool,
    /// A two-hand weapon or a bow, gun or crossbow that leaves no free hand.
    needs_both: bool,
}

impl Hands {
    /// `None` for an item that no hand holds.
    fn of(sim: &SimState, item_id: u32, kind: &ItemKind) -> Option<Self> {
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
            needs_both: takes_both || is_two_hand_ranged(kind),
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
            combined: has_second && shown.needs_both,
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

fn worn_item_needs_both_hands(sim: &SimState, slot: i32) -> bool {
    let item = sim.player.equipped_items.get(&slot);
    item.and_then(|item| Some((item.item_id, sim.item_kind(item.item_id)?)))
        .and_then(|(item_id, kind)| Hands::of(sim, item_id, &kind))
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
