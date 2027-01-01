use crate::lua_api::state::SimState;
use sim_base::spell_auto_place::write_slot;

/// Write the queued spell of `slot`. Returns false for a slot that is not queued.
pub(crate) fn take_from_queue(sim: &mut SimState, slot: u32) -> bool {
    let queue = &mut sim.spell_intro_queue;
    let Some(index) = queue.iter().position(|queued| queued.slot == slot) else {
        return false;
    };
    let spell = queue.remove(index).spell;
    write_slot(sim, slot, spell);
    true
}

/// Write the first queued entry of `spell` to the slot that the stock UI gives.
#[cfg(ptr_forever_api)]
pub(crate) fn take_spell_from_queue(sim: &mut SimState, spell: u32, slot: u32) -> bool {
    let was_queued = drop_from_queue(sim, spell);
    if was_queued {
        write_slot(sim, slot, spell);
    }
    was_queued
}

#[cfg(ptr_forever_api)]
pub(crate) fn drop_from_queue(sim: &mut SimState, spell: u32) -> bool {
    let queue = &mut sim.spell_intro_queue;
    let index = queue.iter().position(|queued| queued.spell == spell);
    index.map(|index| queue.remove(index)).is_some()
}
