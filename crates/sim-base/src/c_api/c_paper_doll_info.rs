use crate::c_api::weapon_enchants::{TEMPORARY_ENCHANT_TYPE, WeaponEnchant};
use crate::lua_api::SimState;

/// Weapon enchant index for the main-hand (16), off-hand (17), or ranged (18)
/// inventory slot.
pub fn weapon_enchant_slot(inventory_slot: i32) -> Option<usize> {
    match inventory_slot {
        16 => Some(0),
        17 => Some(1),
        18 => Some(2),
        _ => None,
    }
}

/// The temporary enchant of the item in an inventory slot.
pub fn temporary_enchant(sim: &SimState, inventory_slot: i32) -> Option<&WeaponEnchant> {
    sim.weapon_enchants[weapon_enchant_slot(inventory_slot)?]
        .iter()
        .find(|enchant| enchant.enchant_type == TEMPORARY_ENCHANT_TYPE)
}
