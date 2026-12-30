//! Structured data and game enum constants: icon list, item quality,
//! class names, game errors, and action bar state.

use super::IntDef;

// ============================================================================
// Icon List Data (for register_icon_list)
// ============================================================================

pub const ICON_LIST_DATA: &[(&'static str, i32)] = &[
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_1:", 1),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_2:", 2),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_3:", 3),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_4:", 4),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_5:", 5),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_6:", 6),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_7:", 7),
    ("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_8:", 8),
];

// ============================================================================
// Item Quality Colors Data (for register_item_quality_colors)
// ============================================================================

/// (quality_index, r, g, b, hex)
pub const ITEM_QUALITY_COLORS_DATA: &[(i32, f64, f64, f64, &str)] = &[
    (0, 0.62, 0.62, 0.62, "ff9d9d9d"), // Poor (gray)
    (1, 1.00, 1.00, 1.00, "ffffffff"), // Common (white)
    (2, 0.12, 1.00, 0.00, "ff1eff00"), // Uncommon (green)
    (3, 0.00, 0.44, 0.87, "ff0070dd"), // Rare (blue)
    (4, 0.64, 0.21, 0.93, "ffa335ee"), // Epic (purple)
    (5, 1.00, 0.50, 0.00, "ffff8000"), // Legendary (orange)
    (6, 0.90, 0.80, 0.50, "ffe6cc80"), // Artifact (light gold)
    (7, 0.00, 0.80, 1.00, "ff00ccff"), // Heirloom (light blue)
    (8, 0.00, 0.80, 1.00, "ff00ccff"), // WoW Token
];

// ============================================================================
// Class Names Data (for register_class_name_tables)
// ============================================================================

pub const CLASS_NAMES_DATA: &[(&'static str, &str)] = &[
    ("WARRIOR", "Warrior"),
    ("PALADIN", "Paladin"),
    ("HUNTER", "Hunter"),
    ("ROGUE", "Rogue"),
    ("PRIEST", "Priest"),
    ("DEATHKNIGHT", "Death Knight"),
    ("SHAMAN", "Shaman"),
    ("MAGE", "Mage"),
    ("WARLOCK", "Warlock"),
    ("MONK", "Monk"),
    ("DRUID", "Druid"),
    ("DEMONHUNTER", "Demon Hunter"),
    ("EVOKER", "Evoker"),
];

// ============================================================================
// Tooltip Default Colors Data
// ============================================================================

/// (r, g, b, a)
pub const TOOLTIP_DEFAULT_COLOR: (f64, f64, f64, f64) = (1.0, 1.0, 1.0, 1.0);
pub const TOOLTIP_DEFAULT_BG_COLOR: (f64, f64, f64, f64) = (0.0, 0.0, 0.0, 1.0);

// ============================================================================
// Wrath game error numbers (LE_GAME_ERR_*)
// Wrath has no data source. The other clients use `game_errors`.
// ============================================================================

#[cfg(feature = "client-wrath")]
pub const GAME_ERROR_STRINGS: &[IntDef] = &[
    ("LE_GAME_ERR_SPELL_FAILED_TOTEMS", 270),
    ("LE_GAME_ERR_SPELL_FAILED_REAGENTS", 271),
    ("LE_GAME_ERR_SPELL_FAILED_REAGENTS_GENERIC", 272),
    ("LE_GAME_ERR_SPELL_FAILED_EQUIPPED_ITEM", 275),
    ("LE_GAME_ERR_SPELL_FAILED_EQUIPPED_ITEM_CLASS_S", 276),
    ("LE_GAME_ERR_SPELL_FAILED_SHAPESHIFT_FORM_S", 277),
    ("LE_GAME_ERR_SPELL_FAILED_ANOTHER_IN_PROGRESS", 278),
    ("LE_GAME_ERR_SPELL_FAILED_S", 57),
    ("LE_GAME_ERR_SPELL_ALREADY_KNOWN_S", 63),
    ("LE_GAME_ERR_SPELL_FAILED_ALREADY_AT_FULL_MANA", 533),
    ("LE_GAME_ERR_OUT_OF_MANA", 355),
    ("LE_GAME_ERR_OUT_OF_RAGE", 356),
    ("LE_GAME_ERR_OUT_OF_FOCUS", 357),
    ("LE_GAME_ERR_OUT_OF_ENERGY", 358),
    ("LE_GAME_ERR_OUT_OF_CHI", 359),
    ("LE_GAME_ERR_OUT_OF_HEALTH", 360),
    ("LE_GAME_ERR_OUT_OF_RUNES", 361),
    ("LE_GAME_ERR_OUT_OF_RUNIC_POWER", 362),
    ("LE_GAME_ERR_OUT_OF_SOUL_SHARDS", 363),
    ("LE_GAME_ERR_OUT_OF_LUNAR_POWER", 364),
    ("LE_GAME_ERR_OUT_OF_HOLY_POWER", 365),
    ("LE_GAME_ERR_OUT_OF_MAELSTROM", 366),
    ("LE_GAME_ERR_OUT_OF_COMBO_POINTS", 367),
    ("LE_GAME_ERR_OUT_OF_INSANITY", 368),
    ("LE_GAME_ERR_OUT_OF_ESSENCE", 369),
    ("LE_GAME_ERR_OUT_OF_ARCANE_CHARGES", 370),
    ("LE_GAME_ERR_OUT_OF_FURY", 371),
    ("LE_GAME_ERR_OUT_OF_PAIN", 372),
    ("LE_GAME_ERR_OUT_OF_POWER_DISPLAY", 373),
    ("LE_GAME_ERR_SPELL_OUT_OF_RANGE", 399),
    ("LE_GAME_ERR_SPELL_UNLEARNED_S", 430),
    ("LE_GAME_ERR_SPELL_FAILED_ALREADY_AT_FULL_HEALTH", 532),
    ("LE_GAME_ERR_SPELL_FAILED_ALREADY_AT_FULL_POWER_S", 534),
    ("LE_GAME_ERR_SPELL_FAILED_EQUIPPED_SPECIFIC_ITEM", 347),
    ("LE_GAME_ERR_SPELL_FAILED_CANT_FLY_HERE", 1078),
    ("LE_GAME_ERR_SPELL_FAILED_NOTUNSHEATHED", 415),
    ("LE_GAME_ERR_GENERIC_NO_VALID_TARGETS", 726),
    ("LE_GAME_ERR_ITEM_COOLDOWN", 58),
    ("LE_GAME_ERR_CANT_USE_ITEM", 208),
    ("LE_GAME_ERR_ABILITY_COOLDOWN", 62),
    ("LE_GAME_ERR_SPELL_COOLDOWN", 61),
    ("LE_GAME_ERR_OUT_OF_RANGE", 171),
];

// ============================================================================
// Action Bar State Constants
// ============================================================================

pub const ACTIONBAR_STATE_CONSTANTS: &[IntDef] = &[
    ("LE_ACTIONBAR_STATE_MAIN", 1),
    ("LE_ACTIONBAR_STATE_OVERRIDE", 2),
];
