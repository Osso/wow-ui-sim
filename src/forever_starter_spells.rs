//! Forever 70707 starter SpellName, Spell, SpellMisc and SpellEffect projections.
use phf::{Map, phf_map};
use sim_data::spells::SpellInfo;

struct StarterSpell {
    info: SpellInfo,
    description: &'static str,
}

const fn starter_spell(
    name: &'static str,
    icon_file_data_id: u32,
    school_mask: u32,
    implicit_target: u8,
    subtext: &'static str,
    description: &'static str,
) -> StarterSpell {
    StarterSpell {
        info: SpellInfo {
            name,
            subtext,
            icon_file_data_id,
            school_mask,
            implicit_target,
            attributes_9: Some(0),
        },
        description,
    }
}

static STARTERS: Map<u32, StarterSpell> = phf_map! {
    75u32 => starter_spell("Auto Shot", 132369, 1, 6, "", "Automatically shoots the target until cancelled."),
    78u32 => starter_spell("Heroic Strike", 132282, 1, 6, "Rank 1", "A strong attack that increases melee damage by $s1 and causes a high amount of threat."),
    133u32 => starter_spell("Fireball", 135812, 4, 6, "Rank 1", "Hurls a fiery ball that causes $s1 Fire damage and an additional $o2 Fire damage over $d."),
    331u32 => starter_spell("Healing Wave", 136052, 8, 45, "Rank 1", "Heals a friendly target for $s1."),
    585u32 => starter_spell("Smite", 135924, 2, 6, "Rank 1", "Smite an enemy for $s1 Holy damage."),
    686u32 => starter_spell("Shadow Bolt", 136197, 32, 6, "Rank 1", "Sends a shadowy bolt at the enemy, causing $s1 Shadow damage."),
    1752u32 => starter_spell("Sinister Strike", 136189, 1, 6, "Rank 1", "An instant strike that causes $s1 damage in addition to your normal weapon damage.  Awards $s2 combo $lpoint:points;."),
    5176u32 => starter_spell("Wrath", 136006, 8, 6, "Rank 1", "Causes $s1 Nature damage to the target."),
};

pub(crate) fn spell(id: u32) -> Option<&'static SpellInfo> {
    STARTERS.get(&id).map(|spell| &spell.info)
}

pub(crate) fn description(id: u32) -> Option<&'static str> {
    STARTERS.get(&id).map(|spell| spell.description)
}
