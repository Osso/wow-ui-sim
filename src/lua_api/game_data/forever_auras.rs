//! Seeded auras of WoW Forever: spells that a level 20 character meets in the 70707 client.
//!
//! Only spell IDs are written here. The names and the icons come from the spell table of the
//! client. The casters follow the classes of the seeded party: paladin, warrior, hunter, mage.

use super::PoolBuff;

/// One hour for each buff, as in the pool of the other clients.
const BUFF_SECONDS: f64 = 3600.0;

/// (spell, caster, the player can apply it)
const BUFFS: [(i32, &str, bool); 6] = [
    (19740, "player", true),  // Blessing of Might, level 4
    (19742, "party1", true),  // Blessing of Wisdom, level 14
    (1459, "party4", true),   // Arcane Intellect, level 1
    (6673, "party2", true),   // Battle Shout, level 1
    (604, "party4", true),    // Dampen Magic, level 12
    (19705, "player", false), // Well Fed
];

const SUNDER_ARMOR: i32 = 7386;
const HUNTERS_MARK: i32 = 1130;

pub(super) fn buff_pool() -> Vec<PoolBuff> {
    let buff = |&(spell_id, source, can_apply)| {
        let (name, icon) = client_spell(spell_id);
        (name, spell_id, icon, BUFF_SECONDS, source, can_apply)
    };
    BUFFS.iter().map(buff).collect()
}

/// (name, spell, icon) of the buff and of the debuff of the seeded party.
pub(super) fn party_auras() -> [(&'static str, i32, i32); 2] {
    [BUFFS[0].0, SUNDER_ARMOR].map(|spell_id| {
        let (name, icon) = client_spell(spell_id);
        (name, spell_id, icon)
    })
}

/// (name, spell, icon, duration, dispel type) of the seeded debuffs of a hostile target.
/// The durations and the dispel type are those of SpellDuration and SpellCategories.
pub(crate) fn target_debuffs() -> [(&'static str, i32, i32, f64, Option<&'static str>); 2] {
    [
        (SUNDER_ARMOR, 30.0, None),
        (HUNTERS_MARK, 120.0, Some("Magic")),
    ]
    .map(|(spell_id, duration, dispel_type)| {
        let (name, icon) = client_spell(spell_id);
        (name, spell_id, icon, duration, dispel_type)
    })
}

fn client_spell(spell_id: i32) -> (&'static str, i32) {
    let id = spell_id as u32;
    let name = crate::spell_lookup::get_spell_name(id).expect("seeded aura spell has a name");
    let icon = crate::spell_lookup::get_spell_icon(id).expect("seeded aura spell has an icon");
    (name, icon as i32)
}

#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use super::*;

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
            ("Blessing of Might", 19740, 135906),
            ("Sunder Armor", 7386, 132363),
        ];
        assert_eq!(party_auras(), party);
        let target = [
            ("Sunder Armor", 7386, 132363, 30.0, None),
            ("Hunter's Mark", 1130, 132212, 120.0, Some("Magic")),
        ];
        assert_eq!(target_debuffs(), target);
    }
}
