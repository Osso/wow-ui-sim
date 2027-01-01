//! The items of `GetItemComparisonInfo` and the stat rows of `GetItemComparisonDelta`.
//!
//! The selection is that of clean room answer 392, b (VERIFIED on Retail, PTR and Forever). The
//! rows of changes are those of answer 339, 3 d (VERIFIED on Mists, INFERRED on the other clients).

use super::ComparisonItem;
use super::bag_partner::find_bag_partners;
use super::worn::worn_items_for;
use crate::global_strings::get_global_string;
use crate::item_values::stats::{TotalKind, rating_per_percent, totals};
use crate::items::ItemInfo;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_combat::c_api::c_tooltip_comparison::model::Change;
pub(super) use sim_combat::c_api::c_tooltip_comparison::model::Method;
pub(super) use sim_combat::c_api::c_tooltip_comparison::model::SelectedItem;
pub(super) use sim_combat::c_api::c_tooltip_comparison::model::Selection;
use sim_combat::c_api::c_tooltip_comparison::model::accumulate;
use sim_combat::c_api::c_tooltip_comparison::model::is_left_out;
use sim_combat::c_api::c_tooltip_comparison::model::resolve;
use sim_combat::c_api::c_tooltip_comparison::model::selected_equipment;
pub(super) use sim_combat::c_api::c_tooltip_comparison::model::upgraded_copy_guid;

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

/// The numbers of the client, or the stats that a host supplied.
fn stats(sim: &SimState, item: &ComparisonItem) -> Option<Vec<Change>> {
    let resolved = resolve(sim, item)?;
    let level = resolved.level?;
    let supplied = sim.item_tooltip_inputs.get(&(resolved.id, level));
    if let Some(input) = supplied.filter(|input| !input.stats.is_empty()) {
        let stats = input.stats.iter().map(|stat| Change {
            kind: TotalKind::Stat(u16::MAX),
            label: stat.label.clone(),
            per_percent: None,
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
                per_percent: rating_per_percent(&total.name),
                amount: total.amount,
            })
        });
    Some(named.collect())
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
