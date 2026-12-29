//! The weapon values of a text (answer 366, a): `$mw`, `$MW` for the main hand, `$ow` for the off hand and
//! `$rw` for the ranged weapon, with `b` for the damage and `s` for the delay of the item itself.

use crate::lua_api::globals::unit_stats::player_damage;
use crate::lua_api::state::SimState;

const MAIN_HAND: i32 = 16;
const OFF_HAND: i32 = 17;
const RANGED: i32 = 18;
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
            "m" => MAIN_HAND,
            "o" => OFF_HAND,
            "r" => RANGED,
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

/// LATER: the simulator has no damage and no delay of an item, so they are known only for an empty slot.
fn value(sim: &SimState, weapon: &WeaponToken) -> Option<f64> {
    match weapon.kind {
        Kind::PlayerDamage => Some(damage_of_player(sim, weapon)),
        _ if has_weapon(sim, weapon.slot) => None,
        Kind::ItemDelay if weapon.slot != RANGED => Some(DEFAULT_DELAY),
        Kind::ItemDamage | Kind::ItemDelay => Some(0.0),
    }
}

/// VERIFIED: the limits of `UnitDamage`, the minimum rounded down and the maximum rounded up, at least 1.
/// UnitDamage has 0 for the off hand, and UnitRangedDamage has the damage of the main hand.
fn damage_of_player(sim: &SimState, weapon: &WeaponToken) -> f64 {
    let (low, high) = match weapon.slot {
        OFF_HAND => (0.0, 0.0),
        _ => player_damage(&sim.player),
    };
    if weapon.is_maximum {
        high.ceil().max(1.0)
    } else {
        low.floor().max(1.0)
    }
}

/// An item without a row counts as a weapon. A bow or a gun is in the slot of the main hand on the modern
/// clients.
fn has_weapon(sim: &SimState, slot: i32) -> bool {
    // One-hand, ranged, two-hand, main-hand, off-hand, thrown and the ranged type of guns and wands.
    const WEAPON_TYPES: [u8; 7] = [13, 15, 17, 21, 22, 25, 26];
    const RANGED_TYPES: [u8; 3] = [15, 25, 26];
    let holds = |slot: i32, types: &[u8]| {
        sim.player.equipped_items.get(&slot).is_some_and(|item| {
            sim.item_info(item.item_id)
                .is_none_or(|info| types.contains(&info.inventory_type))
        })
    };
    holds(slot, &WEAPON_TYPES) || slot == RANGED && holds(MAIN_HAND, &RANGED_TYPES)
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

    #[test]
    fn a_weapon_value_without_a_weapon() {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        let (low, high) = player_damage(&sim.player);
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
    fn the_damage_of_a_weapon_is_a_gap() {
        let mut sim = SimState::default();
        sim.player.equipped_items.clear();
        let mace = crate::lua_api::state::EquippedItem::new(2848);
        sim.player.equipped_items.insert(MAIN_HAND, mace);
        assert_eq!(weapon_value(&sim, "mwb"), None);
        assert!(has_gap(&sim, "Deals ${$mwb/2}."));
        assert!(!has_gap(&sim, "Deals $mw to $MW and $m1."));
    }
}
