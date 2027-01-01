//! The worn items that the comparison tooltips show.
//!
//! VERIFIED for Mists (clean room answer 339, part 3) and for Retail, PTR and Forever (answer 392,
//! b); INFERRED for Era, Anniversary and Wrath.

use super::ComparisonItem;
use super::model::Change;
use super::model::stat_changes;
use crate::lua_api::state::SimState;
pub(super) use sim_combat::c_api::c_tooltip_comparison::worn::Hands;
pub(super) use sim_combat::c_api::c_tooltip_comparison::worn::MAIN_HAND;
pub(crate) use sim_combat::c_api::c_tooltip_comparison::worn::WornComparison;
pub(crate) use sim_combat::c_api::c_tooltip_comparison::worn::worn_comparison;
pub(super) use sim_combat::c_api::c_tooltip_comparison::worn::worn_item_needs_both_hands;
pub(super) use sim_combat::c_api::c_tooltip_comparison::worn::worn_items_for;

/// The numbers that change when the item of `shown` replaces the worn items.
pub(crate) fn link_stat_changes(
    sim: &SimState,
    shown: String,
    worn: String,
    also_worn: Option<String>,
) -> Vec<Change> {
    let also_worn = also_worn.map(ComparisonItem::of_link);
    stat_changes(
        sim,
        &ComparisonItem::of_link(shown),
        &ComparisonItem::of_link(worn),
        also_worn.as_ref(),
        false,
    )
    .unwrap_or_default()
}
