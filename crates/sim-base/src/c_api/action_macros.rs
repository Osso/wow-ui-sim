use crate::lua_api::state::SimState;
use crate::lua_api::state_types::MacroInfo;
use rilua::LuaResult;
use rilua::runtime_error;
#[cfg(modern_retail_api)]
mod known_spell;
pub mod mount_spells;
pub mod resolved;
#[cfg(modern_retail_api)]
pub(crate) use known_spell::find_known_spell;
pub(crate) use mount_spells::collected_mounts;
#[cfg(not(collections_api))]
#[cfg(not(modern_retail_api))]
pub(crate) use mount_spells::find_mount_spell;
pub(crate) use mount_spells::is_mount_spell;
pub(crate) use mount_spells::known_mount_spells;
pub(crate) use mount_spells::{is_book_mount, is_pushed_mount};
pub(crate) use resolved::MacroTarget;
pub(crate) use resolved::action_target;

pub fn clear_slot(sim: &mut SimState, slot: u32) {
    sim.action_bars.remove(&slot);
    sim.action_collections.remove(&slot);
    sim.action_outfits.remove(&slot);
    sim.action_macros.remove(&slot);
    sim.equipped_gear_outfit_action_slots.remove(&slot);
    // Each write of a slot comes through here or marks by itself.
    sim.usability_watch.mark_dirty();
}

pub fn clear_all_slots(sim: &mut SimState) {
    sim.action_macros.clear();
    sim.action_bars.clear();
    sim.action_collections.clear();
    sim.action_outfits.clear();
    sim.equipped_gear_outfit_action_slots.clear();
    sim.usability_watch.mark_dirty();
}

pub fn assign_macro(sim: &mut SimState, slot: u32, id: u32) -> LuaResult<()> {
    let exists = id
        .checked_sub(1)
        .and_then(|index| sim.macros.get(index as usize))
        .is_some_and(|entry| !entry.name.is_empty());
    if slot == 0 || !exists {
        return Err(runtime_error(
            "macro action requires a positive slot and existing macro",
        ));
    }
    clear_slot(sim, slot);
    sim.action_macros.insert(slot, id);
    Ok(())
}

pub fn macro_at_action_slot(sim: &SimState, slot: u32) -> Option<&MacroInfo> {
    let index = sim.action_macros.get(&slot)?.checked_sub(1)?;
    sim.macros
        .get(index as usize)
        .filter(|entry| !entry.name.is_empty())
}
