use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Spells that turn on minimap tracking. Authored from the rows of
/// `data/blizzard/spellbook/{era,wrath,mists}.tsv` whose description names the minimap: these
/// tables have no aura type column. Find Herbs, Find Minerals and Find Fish are in none.
const TRACKING_SPELLS: [u32; 12] = [
    1494, 2481, 5225, 5500, 5502, 19878, 19879, 19880, 19882, 19883, 19884, 19885,
];

pub const UPDATE_EVENT: &str = "MINIMAP_UPDATE_TRACKING";

/// Whether the catalog of this client has `id` as a tracking spell.
pub(crate) fn is_tracking_spell(id: u32) -> bool {
    TRACKING_SPELLS.contains(&id) && crate::class_spellbook::spell(id).is_some()
}

/// The rows of the tracking menu.
pub fn rows(sim: &SimState) -> impl Iterator<Item = u32> + '_ {
    TRACKING_SPELLS
        .into_iter()
        .filter(move |&id| is_tracking_spell(id) && player_knows_spell(sim, id))
}

/// The active tracking spell. A spell that the player does not know is not active.
pub fn active(sim: &SimState) -> Option<u32> {
    sim.tracking_spell
        .filter(|&id| rows(sim).any(|row| row == id))
}

/// Stores the choice and returns whether the active spell changed. A spell without a
/// row is no choice, so the stored spell was active when it was chosen.
pub fn choose(sim: &mut SimState, spell: Option<u32>) -> bool {
    if spell.is_some_and(|id| !rows(sim).any(|row| row == id)) {
        return false;
    }
    let before = active(sim);
    sim.tracking_spell = spell;
    active(sim) != before
}

/// Turns off a tracking spell that the player no longer knows and tells the UI. Every
/// change of the known spells calls it. INFERRED.
pub(crate) fn forget_unknown(state: &mut LuaState) -> LuaResult<()> {
    let lost = {
        let mut sim = borrow_state_mut(state)?;
        let lost = sim.tracking_spell.is_some() && active(&sim).is_none();
        if lost {
            sim.tracking_spell = None;
        }
        lost
    };
    if lost {
        fire_named_event_state(state, UPDATE_EVENT, &[]);
    }
    Ok(())
}
