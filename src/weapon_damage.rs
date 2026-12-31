//! The weapons that the player has, and the damage of each hand. `UnitDamage`, `UnitRangedDamage` and the
//! weapon values of spell texts read them here. See `docs/specs/weapon-damage.md`.

use crate::c_api::item_upgrade_preview::owned_level_by_identity;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::{ItemValues, item_values};
use crate::lua_api::state::SimState;
use crate::player_power::{Hand, MELEE, RANGED, effective_attack_power};

pub(crate) const MAIN_HAND_SLOT: i32 = 16;
pub(crate) const OFF_HAND_SLOT: i32 = 17;
pub(crate) const RANGED_SLOT: i32 = 18;

/// The least and the most damage of a hit, and the seconds between two hits without haste.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WeaponDamage {
    pub minimum: f64,
    pub maximum: f64,
    pub delay: f64,
}

/// INFERRED: the damage of a hand without a weapon, before the attack power.
const UNARMED: WeaponDamage = WeaponDamage {
    minimum: 1.0,
    maximum: 2.0,
    delay: 2.0,
};
pub(crate) const NO_DAMAGE: WeaponDamage = WeaponDamage {
    minimum: 0.0,
    maximum: 0.0,
    delay: 0.0,
};

/// An item without a row counts as a weapon. A bow or a gun is in the slot of the main hand on the modern
/// clients.
pub(crate) fn has_weapon(sim: &SimState, slot: i32) -> bool {
    holds(sim, slot, &MELEE_TYPES)
        || holds(sim, slot, &RANGED_TYPES)
        || slot == RANGED_SLOT && holds(sim, MAIN_HAND_SLOT, &RANGED_TYPES)
}

/// One-hand, two-hand, main-hand and off-hand.
const MELEE_TYPES: [u8; 4] = [13, 17, 21, 22];
/// Bow, thrown, and the type of guns and wands.
const RANGED_TYPES: [u8; 3] = [15, 25, 26];

fn holds(sim: &SimState, slot: i32, inventory_types: &[u8]) -> bool {
    let equipped = sim.player.equipped_items.get(&slot);
    equipped.is_some_and(|item| {
        sim.item_info(item.item_id)
            .is_none_or(|info| inventory_types.contains(&info.inventory_type))
    })
}

/// The values of the item in the slot at its own level. None: no item, or the client does not know it.
pub(crate) fn weapon_values(sim: &SimState, slot: i32) -> Option<ItemValues> {
    let equipped = &sim.player.equipped_items;
    // The slot of the main hand also holds a bow or a gun.
    let owned = equipped
        .get(&slot)
        .or_else(|| equipped.get(&MAIN_HAND_SLOT))?;
    let item = sim.item_info(owned.item_id)?;
    let level = owned_level_by_identity(sim, owned.owned_identity)
        .and_then(|level| u16::try_from(level).ok())
        .unwrap_or(item.item_level);
    Some(item_values(owned.item_id, item, level))
}

/// The damage of the player with the weapon in the slot. The off hand has no damage without a weapon and
/// half of the damage with one. INFERRED: a bow in the slot of the main hand gives that hand no weapon.
pub(crate) fn player_damage(sim: &SimState, slot: i32) -> WeaponDamage {
    let is_armed = if slot == RANGED_SLOT {
        has_weapon(sim, slot)
    } else {
        holds(sim, slot, &MELEE_TYPES)
    };
    if slot == OFF_HAND_SLOT && !is_armed {
        return NO_DAMAGE;
    }
    let weapon = is_armed
        .then(|| weapon_values(sim, slot))
        .flatten()
        .and_then(|values| item_damage(&values))
        .unwrap_or(UNARMED);
    let (share, power) = match slot {
        OFF_HAND_SLOT => (0.5, effective_attack_power(&sim.player, MELEE, Hand::Off)),
        RANGED_SLOT => (1.0, effective_attack_power(&sim.player, RANGED, Hand::Main)),
        _ => (1.0, effective_attack_power(&sim.player, MELEE, Hand::Main)),
    };
    let bonus = power / attack_power_per_damage() * weapon.delay;
    WeaponDamage {
        minimum: weapon.minimum * share + bonus,
        maximum: weapon.maximum * share + bonus,
        delay: weapon.delay,
    }
}

fn item_damage(values: &ItemValues) -> Option<WeaponDamage> {
    let damage = values.damages.first()?;
    Some(WeaponDamage {
        minimum: f64::from(damage.minimum),
        maximum: f64::from(damage.maximum),
        delay: f64::from(values.delay_ms) / 1000.0,
    })
}

/// `ATTACK_POWER_MAGIC_NUMBER` of the paper doll: the attack power for 1 damage per second. Forever loads
/// `Camelot/PaperDollFrameStats.lua` last, which sets 14.
fn attack_power_per_damage() -> f64 {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => 3.5,
        _ => 14.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::state::EquippedItem;

    fn armed(slots: &[i32]) -> SimState {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        for &slot in slots {
            // A one-hand mace with a delay of 2.6 seconds.
            let mace = EquippedItem::new(2848);
            sim.player.equipped_items.insert(slot, mace);
        }
        sim
    }

    #[test]
    fn each_hand_has_the_damage_of_its_own_weapon() {
        let sim = armed(&[MAIN_HAND_SLOT, OFF_HAND_SLOT]);
        let item = weapon_values(&sim, OFF_HAND_SLOT).unwrap().damages[0];
        let bonus = |hand| {
            effective_attack_power(&sim.player, MELEE, hand) / attack_power_per_damage() * 2.6
        };
        let main = player_damage(&sim, MAIN_HAND_SLOT);
        let off = player_damage(&sim, OFF_HAND_SLOT);
        assert_eq!(main.minimum, f64::from(item.minimum) + bonus(Hand::Main));
        assert_eq!(main.maximum, f64::from(item.maximum) + bonus(Hand::Main));
        assert_eq!(
            off.minimum,
            f64::from(item.minimum) * 0.5 + bonus(Hand::Off)
        );
        assert_eq!(
            off.maximum,
            f64::from(item.maximum) * 0.5 + bonus(Hand::Off)
        );
        assert_eq!((main.delay, off.delay), (2.6, 2.6));
        assert!(off.minimum > 1.0);
    }

    #[test]
    fn a_bow_in_the_main_hand_has_only_ranged_damage() {
        let mut sim = armed(&[]);
        let unarmed = player_damage(&sim, MAIN_HAND_SLOT);
        // Worn Shortbow.
        let bow = EquippedItem::new(2504);
        sim.player.equipped_items.insert(MAIN_HAND_SLOT, bow);
        assert_eq!(player_damage(&sim, MAIN_HAND_SLOT), unarmed);
        let bow = weapon_values(&sim, RANGED_SLOT).unwrap();
        let delay = f64::from(bow.delay_ms) / 1000.0;
        let ranged = player_damage(&sim, RANGED_SLOT);
        let power = effective_attack_power(&sim.player, RANGED, Hand::Main);
        let bonus = power / attack_power_per_damage() * delay;
        assert_eq!(ranged.delay, delay);
        assert_eq!(ranged.maximum, f64::from(bow.damages[0].maximum) + bonus);
    }

    #[test]
    fn only_the_off_hand_has_no_damage_without_a_weapon() {
        let sim = armed(&[]);
        assert_eq!(player_damage(&sim, OFF_HAND_SLOT), NO_DAMAGE);
        for slot in [MAIN_HAND_SLOT, RANGED_SLOT] {
            let damage = player_damage(&sim, slot);
            assert_eq!(damage.maximum - damage.minimum, 1.0);
            assert!(damage.minimum > 1.0);
        }
    }
}
