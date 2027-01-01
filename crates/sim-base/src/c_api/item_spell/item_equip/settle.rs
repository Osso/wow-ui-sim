use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
use crate::lua_api::state::SimState;
pub const OFF_HAND: i32 = 17;
const TWO_HAND_TYPE: u8 = 17;

pub type Primaries = [Option<i32>; 2];

/// `None` is unknown: the off hand then takes only a requested item.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn dual_wield(sim: &SimState) -> Option<bool> {
    Some(sim.global_observations.allows_dual_wield())
}

/// Wrath, Mists, Era and Anniversary: `Some` for a known Dual Wield spell. Their class
/// data does not teach it, so its absence stays unknown.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub fn dual_wield(sim: &SimState) -> Option<bool> {
    const DUAL_WIELD_SPELL: u32 = 674;
    crate::lua_api::globals::spellbook_data::player_knows_spell(sim, DUAL_WIELD_SPELL)
        .then_some(true)
}

/// A two-hand weapon that cannot go into the off hand.
pub fn takes_both_hands(sim: &SimState, item_id: u32, primaries: Primaries) -> bool {
    sim.item_kind(item_id)
        .is_some_and(|kind| kind.inventory_type == TWO_HAND_TYPE)
        && !equipment_slots(sim, item_id, primaries).any(|slot| slot == OFF_HAND)
}
