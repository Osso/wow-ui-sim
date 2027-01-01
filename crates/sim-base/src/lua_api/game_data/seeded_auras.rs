//! Seeded auras: spells of the client, each with an aura text.
//!
//! Only spell IDs and scenario values are written here. The names and the icons come from the
//! spell table of the client. The casters follow the classes of the seeded party: paladin,
//! warrior, hunter, mage.

use super::PoolBuff;
use crate::client_profile::{ACTIVE, ClientProfile};

const BUFF_SECONDS: f64 = 3600.0;

/// `DispelType` 1 of `SpellCategories`.
const MAGIC: Option<&str> = Some("Magic");

/// (spell, caster, the player can apply it, dispel type)
type Buff = (i32, &'static str, bool, Option<&'static str>);
/// (spell, seconds, applications, dispel type)
type Debuff = (i32, f64, i32, Option<&'static str>);

/// The buffs of the player. The first one is also the buff of the seeded party.
const BUFFS: [Buff; 6] = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => [
        (21562, "player", true, MAGIC),  // Power Word: Fortitude
        (1459, "party2", true, MAGIC),   // Arcane Intellect
        (1126, "party3", true, MAGIC),   // Mark of the Wild
        (6673, "party1", true, None),    // Battle Shout
        (381748, "party4", true, MAGIC), // Blessing of the Bronze
        (104280, "player", false, None), // Well Fed
    ],
    ClientProfile::Mists => [
        (21562, "player", true, MAGIC),  // Power Word: Fortitude
        (1459, "party2", true, MAGIC),   // Arcane Brilliance
        (1126, "party3", true, MAGIC),   // Mark of the Wild
        (6673, "party1", true, None),    // Battle Shout
        (19740, "party4", true, MAGIC),  // Blessing of Might
        (104280, "player", false, None), // Well Fed
    ],
    ClientProfile::WowForever => [
        (19740, "player", true, MAGIC), // Blessing of Might, level 4
        (19742, "party1", true, MAGIC), // Blessing of Wisdom, level 14
        (1459, "party4", true, MAGIC),  // Arcane Intellect, level 1
        (6673, "party2", true, None),   // Battle Shout, level 1
        (604, "party4", true, MAGIC),   // Dampen Magic, level 12
        (19705, "player", false, None), // Well Fed
    ],
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => [
        (21562, "player", true, MAGIC), // Prayer of Fortitude
        (1459, "party2", true, MAGIC),  // Arcane Intellect
        (1126, "party3", true, MAGIC),  // Mark of the Wild
        (6673, "party1", true, None),   // Battle Shout
        (19740, "party4", true, MAGIC), // Blessing of Might
        (19705, "player", false, None), // Well Fed
    ],
};

/// The debuffs of a hostile target. The first one is also the debuff of the seeded party.
const DEBUFFS: [Debuff; 2] = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => [
        (113746, 15.0, 1, None), // Mystic Touch, on Mists Weakened Armor
        (589, 12.0, 2, MAGIC),   // Shadow Word: Pain
    ],
    // The durations of SpellDuration.
    ClientProfile::WowForever => [
        (7386, 30.0, 1, None),   // Sunder Armor
        (1130, 120.0, 1, MAGIC), // Hunter's Mark
    ],
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => [
        (7386, 15.0, 1, None), // Sunder Armor
        (589, 12.0, 2, MAGIC), // Shadow Word: Pain
    ],
};

pub(super) fn buff_pool() -> Vec<PoolBuff> {
    let buff = |&(spell_id, source, can_apply, dispel_type)| {
        let (name, icon) = client_spell(spell_id);
        (
            name,
            spell_id,
            icon,
            BUFF_SECONDS,
            source,
            can_apply,
            dispel_type,
        )
    };
    BUFFS.iter().map(buff).collect()
}

/// (name, spell, icon, dispel type)
pub(super) type PartyAura = (&'static str, i32, i32, Option<&'static str>);

/// The buff and the debuff of the seeded party.
pub(super) fn party_auras() -> [PartyAura; 2] {
    let rows = [(BUFFS[0].0, BUFFS[0].3), (DEBUFFS[0].0, DEBUFFS[0].3)];
    rows.map(|(spell_id, dispel_type)| {
        let (name, icon) = client_spell(spell_id);
        (name, spell_id, icon, dispel_type)
    })
}

/// (name, icon, row) of the seeded debuffs of a hostile target.
pub(crate) fn target_debuffs() -> [(&'static str, i32, Debuff); 2] {
    DEBUFFS.map(|debuff| {
        let (name, icon) = client_spell(debuff.0);
        (name, icon, debuff)
    })
}

fn client_spell(spell_id: i32) -> (&'static str, i32) {
    let id = spell_id as u32;
    let name = crate::spell_lookup::get_spell_name(id).expect("seeded aura spell has a name");
    let icon = crate::spell_lookup::get_spell_icon(id).expect("seeded aura spell has an icon");
    (name, icon as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_seeded_aura_has_an_aura_text() {
        let buffs = buff_pool().into_iter().map(|row| (row.0, row.1));
        let debuffs = target_debuffs().map(|(name, _, debuff)| (name, debuff.0));
        for (name, spell_id) in buffs.chain(debuffs) {
            let text = crate::item_effect_texts::aura_description(spell_id as u32);
            assert!(text.is_some(), "{name} {spell_id}");
        }
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn the_seeded_auras_have_the_names_and_icons_of_the_client() {
        let pool: Vec<_> = buff_pool().iter().map(|row| (row.0, row.2)).collect();
        let expected = [
            ("Blessing of Might", 135906),
            ("Blessing of Wisdom", 135970),
            ("Arcane Intellect", 135932),
            ("Battle Shout", 132333),
            ("Dampen Magic", 136006),
            ("Well Fed", 136000),
        ];
        assert_eq!(pool, expected);
        let party = [
            ("Blessing of Might", 19740, 135906, MAGIC),
            ("Sunder Armor", 7386, 132363, None),
        ];
        assert_eq!(party_auras(), party);
        let target = [
            ("Sunder Armor", 132363, (7386, 30.0, 1, None)),
            ("Hunter's Mark", 132212, (1130, 120.0, 1, MAGIC)),
        ];
        assert_eq!(target_debuffs(), target);
    }
}
