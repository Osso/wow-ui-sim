//! INFERRED starter membership from pinned Camelot 1.60.1.70707 rows.
use super::{BLACKSMITHING_LINE, MINING_LINE, NEUTRAL_GENERAL_LINE, SkillLineData, spell};

static CLASS_1: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Warrior",
        icon_id: 132292,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(78), spell(2457)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_2: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Paladin",
        icon_id: 135920,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(635), spell(5502), spell(20154)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_3: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Hunter",
        icon_id: 132164,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(75), spell(2973)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_4: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Rogue",
        icon_id: 132292,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(1752), spell(2098)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_5: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Priest",
        icon_id: 135920,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(585), spell(2050)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_7: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Shaman",
        icon_id: 136051,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(331), spell(403)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_8: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Mage",
        icon_id: 135846,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(133), spell(168)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_9: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Warlock",
        icon_id: 136172,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(686), spell(687)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

static CLASS_11: &[SkillLineData] = &[
    NEUTRAL_GENERAL_LINE,
    SkillLineData {
        name: "Druid",
        icon_id: 132276,
        spec_id: None,
        off_spec_id: None,
        spells: &[spell(5176), spell(5185)],
    },
    BLACKSMITHING_LINE,
    MINING_LINE,
];

pub(super) fn class_catalogue(class_id: i32) -> Option<&'static [SkillLineData]> {
    match class_id {
        1 => Some(CLASS_1),
        2 => Some(CLASS_2),
        3 => Some(CLASS_3),
        4 => Some(CLASS_4),
        5 => Some(CLASS_5),
        7 => Some(CLASS_7),
        8 => Some(CLASS_8),
        9 => Some(CLASS_9),
        11 => Some(CLASS_11),
        _ => None,
    }
}

pub(super) fn metadata(spell_id: u32) -> Option<(&'static str, u32)> {
    match spell_id {
        75 => Some(("Auto Shot", 132369)),
        78 => Some(("Heroic Strike", 132282)),
        133 => Some(("Fireball", 135812)),
        168 => Some(("Frost Armor", 135843)),
        331 => Some(("Healing Wave", 136052)),
        403 => Some(("Lightning Bolt", 136048)),
        585 => Some(("Smite", 135924)),
        635 => Some(("Holy Light", 135920)),
        686 => Some(("Shadow Bolt", 136197)),
        687 => Some(("Demon Skin", 136185)),
        1752 => Some(("Sinister Strike", 136189)),
        2050 => Some(("Lesser Heal", 135929)),
        2098 => Some(("Eviscerate", 132292)),
        2457 => Some(("Battle Stance", 132349)),
        2973 => Some(("Raptor Strike", 132223)),
        5176 => Some(("Wrath", 136006)),
        5185 => Some(("Healing Touch", 136041)),
        5502 => Some(("Sense Undead", 135974)),
        20154 => Some(("Seal of Righteousness", 132325)),
        _ => None,
    }
}
