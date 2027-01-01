//! The names of the stat types. INFERRED: the numbers of the older types are those of public emulators, and those of
//! Forever from 83 follow the order of its global strings. 27 of them were compared with items, for example 103 on
//! "Test Sword Chest".

use crate::client_profile::{ACTIVE, ClientProfile};

/// The first stat type that only Forever has, and the names from there.
const FIRST_FOREVER_TYPE: u8 = 83;
#[rustfmt::skip]
const FOREVER_NAMES: [&str; 58] = [
    "PHYSICAL_DAMAGE_DONE", "HOLY_DAMAGE_DONE", "FIRE_DAMAGE_DONE", "NATURE_DAMAGE_DONE", "FROST_DAMAGE_DONE",
    "SHADOW_DAMAGE_DONE", "ARCANE_DAMAGE_DONE", "TWOHANDED_AXES", "TWOHANDED_MACES", "TWOHANDED_SWORDS", "AXES",
    "BOWS", "CROSSBOWS", "DAGGERS", "DUAL_WIELD", "FIST_WEAPONS", "GUNS", "MACES", "POLEARMS", "STAVES",
    "SWORDS", "THROWN", "WANDS", "ALCHEMY", "BLACKSMITHING", "ENCHANTING", "ENGINEERING", "JEWELCRAFTING",
    "LEATHERWORKING", "HERBALISM", "MINING", "SKINNING", "COOKING", "FIRST_AID", "FISHING", "TAILORING",
    "FIRE_PENETRATION", "NATURE_PENETRATION", "FROST_PENETRATION", "SHADOW_PENETRATION", "ARCANE_PENETRATION",
    "SPELL_RESISTANCE_ALL_SCHOOLS", "ATTACK_POWER_VS_HUMANOID", "ATTACK_POWER_VS_ELEMENTAL",
    "ATTACK_POWER_VS_DEMON", "ATTACK_POWER_VS_UNDEAD", "ATTACK_POWER_VS_DRAGONKIN", "ATTACK_POWER_VS_GIANT",
    "ATTACK_POWER_VS_BEAST", "ATTACK_POWER_VS_MECHANICAL", "SPELL_DAMAGE_VS_HUMANOID",
    "SPELL_DAMAGE_VS_ELEMENTAL", "SPELL_DAMAGE_VS_DEMON", "SPELL_DAMAGE_VS_UNDEAD", "SPELL_DAMAGE_VS_DRAGONKIN",
    "SPELL_DAMAGE_VS_GIANT", "SPELL_DAMAGE_VS_BEAST", "SPELL_DAMAGE_VS_MECHANICAL",
];

/// The global string with the name of a stat, for example `ITEM_MOD_STAMINA_SHORT`. Resistances have none.
pub(super) fn global_name(kind: u8) -> Option<String> {
    Some(match kind {
        24 | 25 if ACTIVE.uses_retail_model() => {
            format!("ITEM_MOD_MODIFIED_CRAFTING_STAT_{}", kind - 23)
        }
        40 if ACTIVE.uses_retail_model() => "ITEM_MOD_VERSATILITY".into(),
        kind => format!("ITEM_MOD_{}_SHORT", name(kind)?),
    })
}

pub(super) fn name(kind: u8) -> Option<&'static str> {
    Some(match kind {
        0 => "MANA",
        1 => "HEALTH",
        3 => "AGILITY",
        4 => "STRENGTH",
        5 => "INTELLECT",
        6 => "SPIRIT",
        7 => "STAMINA",
        12 => "DEFENSE_SKILL_RATING",
        13 => "DODGE_RATING",
        14 => "PARRY_RATING",
        15 => "BLOCK_RATING",
        16 => "HIT_MELEE_RATING",
        17 => "HIT_RANGED_RATING",
        18 => "HIT_SPELL_RATING",
        19 => "CRIT_MELEE_RATING",
        20 => "CRIT_RANGED_RATING",
        21 => "CRIT_SPELL_RATING",
        31 => "HIT_RATING",
        32 => "CRIT_RATING",
        33 => "HIT_TAKEN_RATING",
        34 => "CRIT_TAKEN_RATING",
        35 => "RESILIENCE_RATING",
        36 => "HASTE_RATING",
        37 => "EXPERTISE_RATING",
        38 => "ATTACK_POWER",
        39 => "RANGED_ATTACK_POWER",
        41 => "SPELL_HEALING_DONE",
        42 => "SPELL_DAMAGE_DONE",
        43 => "MANA_REGENERATION",
        44 => "ARMOR_PENETRATION_RATING",
        45 => "SPELL_POWER",
        46 => "HEALTH_REGEN",
        47 => "SPELL_PENETRATION",
        48 => "BLOCK_VALUE",
        49 => "MASTERY_RATING",
        50 => "EXTRA_ARMOR",
        57 => "PVP_POWER",
        61 => "CR_SPEED",
        62 => "CR_LIFESTEAL",
        63 => "CR_AVOIDANCE",
        64 => "CR_STURDINESS",
        71 => "AGILITY_OR_STRENGTH_OR_INTELLECT",
        72 => "AGILITY_OR_STRENGTH",
        73 => "AGILITY_OR_INTELLECT",
        74 => "STRENGTH_OR_INTELLECT",
        // VERIFIED with the Retail tooltips of Wowhead (2027-01-01); INFERRED: 82.
        76 => "RESOURCEFULNESS",
        77 => "FINESSE",
        78 => "DEFTNESS",
        79 => "PERCEPTION",
        80 => "CRAFTING_SPEED",
        81 => "MULTICRAFT",
        82 => "INGENUITY",
        40 => "FERAL_ATTACK_POWER",
        59 => "CR_MULTISTRIKE",
        // Only Mists and Wrath have these strings.
        28 if HAS_HASTE_KINDS => "HASTE_MELEE_RATING",
        29 if HAS_HASTE_KINDS => "HASTE_RANGED_RATING",
        30 if HAS_HASTE_KINDS => "HASTE_SPELL_RATING",
        kind if ACTIVE == ClientProfile::WowForever => {
            let place = kind.checked_sub(FIRST_FOREVER_TYPE)?;
            FOREVER_NAMES.get(usize::from(place))?
        }
        _ => return None,
    })
}

const HAS_HASTE_KINDS: bool = matches!(ACTIVE, ClientProfile::Mists | ClientProfile::Wrath);

/// The number of `SPELL_SCHOOLn_CAP` for the resistance types: fire, frost, holy, shadow, nature, arcane.
pub(super) fn resistance_school(kind: u8) -> Option<u8> {
    const SCHOOLS: [u8; 6] = [2, 4, 1, 5, 3, 6];
    let place = kind.checked_sub(51)?;
    SCHOOLS.get(usize::from(place)).copied()
}
