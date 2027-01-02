//! The upgrade row of an heirloom. See `docs/specs/heirloom-upgrades.md`.

use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::heirloom_upgrades::upgrades_of;

/// VERIFIED (clean room answers 681-3 and 681-5): the level is the last upgrade that the item has, 0 without one.
/// INFERRED: the client compares the bonus lists of the item.
pub fn append_heirloom_upgrade(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    bonus_lists: &[u32],
) -> LuaResult<()> {
    let upgrades = upgrades_of(item_id);
    if upgrades.is_empty() {
        return Ok(());
    }
    let last = upgrades
        .iter()
        .rposition(|upgrade| bonus_lists.contains(&upgrade.bonus_list));
    let level = last.map_or(0, |index| index + 1) as f64;
    let key = "HEIRLOOM_UPGRADE_TOOLTIP_FORMAT";
    let text = super::format_global_pair(state, key, level, upgrades.len() as f64)?;
    super::append_line(state, tooltip, 0.0, &text, None);
    Ok(())
}
