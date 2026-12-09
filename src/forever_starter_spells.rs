//! Forever 70707 starter and Paladin aura SpellName, Spell, SpellMisc and SpellEffect projections.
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

const DEVOTION_DESCRIPTION: &str = "Gives $s1 additional armor to party members within $a1 yards.  Players may only have one Aura on them per Paladin at any one time.";
const RETRIBUTION_DESCRIPTION: &str = "Causes $s1 Holy damage to any creature that strikes a party member within $a1 yards. Players may only have one Aura on them per Paladin at any one time.";

static STARTERS: Map<u32, StarterSpell> = phf_map! {
    // Same-build source checksums: camelot-traits-provenance.json (R88h194).
    465u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 1", DEVOTION_DESCRIPTION),
    643u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 3", DEVOTION_DESCRIPTION),
    1032u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 5", DEVOTION_DESCRIPTION),
    7294u32 => starter_spell("Retribution Aura", 135873, 2, 1, "Rank 1", RETRIBUTION_DESCRIPTION),
    10290u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 2", DEVOTION_DESCRIPTION),
    10291u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 4", DEVOTION_DESCRIPTION),
    10292u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 6", DEVOTION_DESCRIPTION),
    10293u32 => starter_spell("Devotion Aura", 135893, 2, 1, "Rank 7", DEVOTION_DESCRIPTION),
    10298u32 => starter_spell("Retribution Aura", 135873, 2, 1, "Rank 2", RETRIBUTION_DESCRIPTION),
    10299u32 => starter_spell("Retribution Aura", 135873, 2, 1, "Rank 3", RETRIBUTION_DESCRIPTION),
    10300u32 => starter_spell("Retribution Aura", 135873, 2, 1, "Rank 4", RETRIBUTION_DESCRIPTION),
    10301u32 => starter_spell("Retribution Aura", 135873, 2, 1, "Rank 5", RETRIBUTION_DESCRIPTION),
    19746u32 => starter_spell("Concentration Aura", 135933, 2, 1, "", "Gives a $s1% chance of ignoring spell interruption when damaged to all party members within $a1 yards.  Players may only have one Aura on them per Paladin at any one time."),
    19876u32 => starter_spell("Shadow Resistance Aura", 136192, 2, 1, "Rank 1", "Gives $s1 additional Shadow resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time."),
    19888u32 => starter_spell("Frost Resistance Aura", 135865, 2, 1, "Rank 1", "Gives $s1 additional Frost resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time."),
    19891u32 => starter_spell("Fire Resistance Aura", 135824, 2, 1, "Rank 1", "Gives $s1 additional Fire resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time."),
    75u32 => starter_spell("Auto Shot", 132369, 1, 6, "", "Automatically shoots the target until cancelled."),
    78u32 => starter_spell("Heroic Strike", 132282, 1, 6, "Rank 1", "A strong attack that increases melee damage by $s1 and causes a high amount of threat."),
    133u32 => starter_spell("Fireball", 135812, 4, 6, "Rank 1", "Hurls a fiery ball that causes $s1 Fire damage and an additional $o2 Fire damage over $d."),
    331u32 => starter_spell("Healing Wave", 136052, 8, 45, "Rank 1", "Heals a friendly target for $s1."),
    585u32 => starter_spell("Smite", 135924, 2, 6, "Rank 1", "Smite an enemy for $s1 Holy damage."),
    686u32 => starter_spell("Shadow Bolt", 136197, 32, 6, "Rank 1", "Sends a shadowy bolt at the enemy, causing $s1 Shadow damage."),
    1752u32 => starter_spell("Sinister Strike", 136189, 1, 6, "Rank 1", "An instant strike that causes $s1 damage in addition to your normal weapon damage.  Awards $s2 combo $lpoint:points;."),
    5176u32 => starter_spell("Wrath", 136006, 8, 6, "Rank 1", "Causes $s1 Nature damage to the target."),
    // VERIFIED: 70707 SpellName/Spell 88163, SpellMisc 871859, SpellEffect 1364225.
    88163u32 => starter_spell("Attack", 135274, 1, 0, "", "Starts combat by attacking a target with a melee weapon."),
};

pub(crate) fn spell(id: u32) -> Option<&'static SpellInfo> {
    STARTERS.get(&id).map(|spell| &spell.info)
}

pub(crate) fn description(id: u32) -> Option<&'static str> {
    STARTERS.get(&id).map(|spell| spell.description)
}
