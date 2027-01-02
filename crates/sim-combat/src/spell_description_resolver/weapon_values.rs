//! The weapon values of a text (answer 366, a): `$mw`, `$MW` for the main hand, `$ow` for the off hand and
//! `$rw` for the ranged weapon, with `b` for the damage and `s` for the delay of the item itself.

use crate::lua_api::state::SimState;
use crate::weapon_damage::{
    self, MAIN_HAND_SLOT, OFF_HAND_SLOT, RANGED_SLOT, has_weapon, player_damage,
};

/// VERIFIED on Mists, INFERRED on the other clients: the seconds of `$mws` and `$ows` without a weapon.
const DEFAULT_DELAY: f64 = 2.0;

struct WeaponToken {
    slot: i32,
    is_maximum: bool,
    kind: Kind,
    length: usize,
}

enum Kind {
    PlayerDamage,
    ItemDamage,
    ItemDelay,
}

/// `mw`, `MWB` and so on, the token without its `$`. All letters have the same case.
fn parse(token: &str) -> Option<WeaponToken> {
    let length = token
        .find(|letter: char| !letter.is_ascii_alphanumeric())
        .unwrap_or(token.len());
    let name = &token[..length];
    let is_maximum = name.starts_with(|letter: char| letter.is_ascii_uppercase());
    let same_case = name
        .chars()
        .all(|letter| letter.is_ascii_uppercase() == is_maximum);
    let lower = name.to_ascii_lowercase();
    let (hand, kind) = lower.split_once('w').filter(|_| same_case)?;
    Some(WeaponToken {
        slot: match hand {
            "m" => MAIN_HAND_SLOT,
            "o" => OFF_HAND_SLOT,
            "r" => RANGED_SLOT,
            _ => return None,
        },
        is_maximum,
        kind: match kind {
            "" => Kind::PlayerDamage,
            "b" => Kind::ItemDamage,
            "s" => Kind::ItemDelay,
            _ => return None,
        },
        length,
    })
}

/// The value of a weapon token and its length. None: not such a token, or a gap (`has_gap`).
pub(super) fn weapon_value(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    let weapon = parse(token)?;
    Some((value(sim, &weapon)?, weapon.length))
}

/// The damage and the delay of an item are known if the client has the item.
fn value(sim: &SimState, weapon: &WeaponToken) -> Option<f64> {
    match weapon.kind {
        Kind::PlayerDamage => Some(damage_of_player(sim, weapon)),
        _ if has_weapon(sim, weapon.slot) => value_of_item(sim, weapon),
        Kind::ItemDelay if weapon.slot != RANGED_SLOT => Some(DEFAULT_DELAY),
        Kind::ItemDamage | Kind::ItemDelay => Some(0.0),
    }
}

/// VERIFIED (answer 366, a): the damage and the delay of the item itself, without attack power and haste.
fn value_of_item(sim: &SimState, weapon: &WeaponToken) -> Option<f64> {
    let values = weapon_damage::weapon_values(sim, weapon.slot)?;
    if let Kind::ItemDelay = weapon.kind {
        return Some(f64::from(values.delay_ms) / 1000.0);
    }
    let damage = values.damages.first()?;
    let limit = if weapon.is_maximum {
        damage.maximum
    } else {
        damage.minimum
    };
    Some(f64::from(limit))
}

/// VERIFIED: the limits of `UnitDamage` and `UnitRangedDamage`, the minimum rounded down and the maximum
/// rounded up, at least 1.
fn damage_of_player(sim: &SimState, weapon: &WeaponToken) -> f64 {
    let damage = player_damage(sim, weapon.slot);
    if weapon.is_maximum {
        damage.maximum.ceil().max(1.0)
    } else {
        damage.minimum.floor().max(1.0)
    }
}

/// Whether `text` needs the damage or the delay of a weapon that the player has.
pub(super) fn has_gap(sim: &SimState, text: &str) -> bool {
    text.split('$')
        .skip(1)
        .filter_map(parse)
        .any(|weapon| value(sim, &weapon).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::ClientProfile;

    #[test]
    fn a_weapon_value_without_a_weapon() {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        let damage = player_damage(&sim, MAIN_HAND_SLOT);
        let (low, high) = (damage.minimum, damage.maximum);
        for (token, want) in [
            ("mwb/$mws", Some((0.0, 3))),
            ("MWS", Some((2.0, 3))),
            ("ows)", Some((2.0, 3))),
            ("rws", Some((0.0, 3))),
            ("mw/2", Some((low.floor(), 2))),
            ("MW", Some((high.ceil(), 2))),
            ("ow", Some((1.0, 2))),
            ("mW", None),
            ("mwx", None),
            ("m1", None),
        ] {
            assert_eq!(weapon_value(&sim, token), want, "{token}");
        }
        assert!(!has_gap(&sim, "Deals ${$mwb/$mws} to $s1."));
    }

    #[test]
    fn a_weapon_gives_its_damage_and_its_delay() {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        let mace = crate::lua_api::state::EquippedItem::new(2848);
        sim.player.equipped_items.insert(MAIN_HAND_SLOT, mace);
        let (low, high) = match crate::client_profile::ACTIVE {
            // At item level 11: the row has 14, before the level squish (docs/specs/item-levels.md).
            ClientProfile::Retail | ClientProfile::Ptr => (3.0, 4.0),
            ClientProfile::Era | ClientProfile::Anniversary => (18.0, 34.0),
            _ => (20.0, 38.0),
        };
        assert_eq!(weapon_value(&sim, "mwb"), Some((low, 3)));
        assert_eq!(weapon_value(&sim, "MWB"), Some((high, 3)));
        assert_eq!(weapon_value(&sim, "mws"), Some((2.6, 3)));
        assert_eq!(weapon_value(&sim, "owb"), Some((0.0, 3)));
        assert_eq!(weapon_value(&sim, "ow"), Some((1.0, 2)));
        let mace = crate::lua_api::state::EquippedItem::new(2848);
        sim.player.equipped_items.insert(OFF_HAND_SLOT, mace);
        let off_hand = player_damage(&sim, OFF_HAND_SLOT);
        assert_eq!(weapon_value(&sim, "owb"), Some((low, 3)));
        assert_eq!(
            weapon_value(&sim, "ow"),
            Some((off_hand.minimum.floor(), 2))
        );
        assert_eq!(weapon_value(&sim, "OW"), Some((off_hand.maximum.ceil(), 2)));
        assert!(!has_gap(&sim, "Deals ${$mwb/$mws}."));
    }

    #[test]
    fn the_damage_of_an_unknown_item_is_a_gap() {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        let unknown = crate::lua_api::state::EquippedItem::new(u32::MAX);
        sim.player.equipped_items.insert(MAIN_HAND_SLOT, unknown);
        assert_eq!(weapon_value(&sim, "mwb"), None);
        assert!(has_gap(&sim, "Deals ${$mwb/2}."));
        assert!(!has_gap(&sim, "Deals $mw to $MW and $m1."));
    }
}
