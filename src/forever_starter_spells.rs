//! Forever 70707 descriptions of the starter spells and the Paladin auras, from `Spell`.
use phf::{Map, phf_map};

const DEVOTION_DESCRIPTION: &str = "Gives $s1 additional armor to party members within $a1 yards.  Players may only have one Aura on them per Paladin at any one time.";
const RETRIBUTION_DESCRIPTION: &str = "Causes $s1 Holy damage to any creature that strikes a party member within $a1 yards. Players may only have one Aura on them per Paladin at any one time.";

static DESCRIPTIONS: Map<u32, &str> = phf_map! {
    // Same-build source checksums: camelot-traits-provenance.json (R88h194).
    465u32 => DEVOTION_DESCRIPTION,
    643u32 => DEVOTION_DESCRIPTION,
    1032u32 => DEVOTION_DESCRIPTION,
    7294u32 => RETRIBUTION_DESCRIPTION,
    10290u32 => DEVOTION_DESCRIPTION,
    10291u32 => DEVOTION_DESCRIPTION,
    10292u32 => DEVOTION_DESCRIPTION,
    10293u32 => DEVOTION_DESCRIPTION,
    10298u32 => RETRIBUTION_DESCRIPTION,
    10299u32 => RETRIBUTION_DESCRIPTION,
    10300u32 => RETRIBUTION_DESCRIPTION,
    10301u32 => RETRIBUTION_DESCRIPTION,
    19746u32 => "Gives a $s1% chance of ignoring spell interruption when damaged to all party members within $a1 yards.  Players may only have one Aura on them per Paladin at any one time.",
    19876u32 => "Gives $s1 additional Shadow resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time.",
    19888u32 => "Gives $s1 additional Frost resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time.",
    19891u32 => "Gives $s1 additional Fire resistance to all party and raid members within $a1 yards. Players may only have one Aura on them per Paladin at any one time.",
    75u32 => "Automatically shoots the target until cancelled.",
    78u32 => "A strong attack that increases melee damage by $s1 and causes a high amount of threat.",
    133u32 => "Hurls a fiery ball that causes $s1 Fire damage and an additional $o2 Fire damage over $d.",
    331u32 => "Heals a friendly target for $s1.",
    585u32 => "Smite an enemy for $s1 Holy damage.",
    686u32 => "Sends a shadowy bolt at the enemy, causing $s1 Shadow damage.",
    1752u32 => "An instant strike that causes $s1 damage in addition to your normal weapon damage.  Awards $s2 combo $lpoint:points;.",
    5176u32 => "Causes $s1 Nature damage to the target.",
    // VERIFIED: 70707 SpellName/Spell 88163, SpellMisc 871859, SpellEffect 1364225.
    88163u32 => "Starts combat by attacking a target with a melee weapon.",
};

pub(crate) fn description(id: u32) -> Option<&'static str> {
    DESCRIPTIONS.get(&id).copied()
}
