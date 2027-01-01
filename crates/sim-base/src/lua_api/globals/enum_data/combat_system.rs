//! Combat, encounter, damage meter, and spell enum data.

use super::{EnumDef, SeqEnumDef};

pub const COMBAT_AUDIO_ALERT_TYPE: SeqEnumDef = ("CombatAudioAlertType", &["Health", "Cast"]);

pub const COMBAT_AUDIO_ALERT_THROTTLE: SeqEnumDef = (
    "CombatAudioAlertThrottle",
    &[
        "Sample",
        "PlayerHealth",
        "TargetHealth",
        "PlayerCast",
        "TargetCast",
        "PlayerResource1",
        "PlayerResource2",
        "PlayerHealthSamePercent",
        "TargetHealthSamePercent",
        "PlayerResource1SamePercent",
        "PlayerResource2SamePercent",
    ],
);

pub const COMBAT_AUDIO_ALERT_UNIT: SeqEnumDef = ("CombatAudioAlertUnit", &["Player", "Target"]);

// ============================================================================
// Damage Meter Enums
// ============================================================================

pub const DAMAGE_METER_SESSION_TYPE: SeqEnumDef =
    ("DamageMeterSessionType", &["Overall", "Current", "Expired"]);

pub const DAMAGE_METER_TYPE: SeqEnumDef = (
    "DamageMeterType",
    &[
        "DamageDone",
        "Dps",
        "HealingDone",
        "Hps",
        "Absorbs",
        "Interrupts",
        "Dispels",
        "DamageTaken",
        "AvoidableDamageTaken",
        "Deaths",
        "EnemyDamageTaken",
    ],
);

// ============================================================================
// Encounter Timeline / Warnings Enums
// ============================================================================

pub const ENCOUNTER_TIMELINE_TRACK: SeqEnumDef = (
    "EncounterTimelineTrack",
    &["Queued", "Short", "Medium", "Long", "Indeterminate"],
);

pub const ENCOUNTER_TIMELINE_EVENT_STATE: SeqEnumDef = (
    "EncounterTimelineEventState",
    &["Active", "Paused", "Finished", "Canceled"],
);

pub const ENCOUNTER_EVENT_SEVERITY: SeqEnumDef =
    ("EncounterEventSeverity", &["Low", "Medium", "High"]);

/// Declared with the same values by EncounterEventsSharedDocumentation.lua in every
/// profile cache except Wrath, which has no encounter-event files.
#[cfg(not(feature = "client-wrath"))]
pub const ENCOUNTER_EVENT_COLOR_TRIGGER: SeqEnumDef = (
    "EncounterEventColorTrigger",
    &["TextWarning", "TimelineEvent", "TimelineEventHighlight"],
);

#[cfg(not(feature = "client-wrath"))]
pub const ENCOUNTER_EVENT_COLOR_TRIGGER_META: EnumDef = (
    "EncounterEventColorTriggerMeta",
    &[("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
);

// ============================================================================
// Spell Aura Enums
// ============================================================================

pub const SPELL_AURA_VISIBILITY_TYPE: SeqEnumDef = (
    "SpellAuraVisibilityType",
    &["RaidInCombat", "RaidOutOfCombat", "EnemyTarget"],
);

// ============================================================================
// Prey / Hunt / UI Widget State Enums
// ============================================================================

pub const PREY_HUNT_PROGRESS_STATE: SeqEnumDef =
    ("PreyHuntProgressState", &["Cold", "Warm", "Hot", "Final"]);

// ============================================================================
// Status Bar Enums
// ============================================================================

pub const STATUS_BAR_FILL_STYLE: SeqEnumDef = (
    "StatusBarFillStyle",
    &["Standard", "StandardNoRangeFill", "Center", "Reverse"],
);

// ============================================================================
// Raid Dispel Display
// ============================================================================

pub const RAID_DISPEL_DISPLAY_TYPE: SeqEnumDef = (
    "RaidDispelDisplayType",
    &["Disabled", "DispellableByMe", "DisplayAll"],
);

pub const RAID_DISPEL_OVERLAY_TYPE: SeqEnumDef = (
    "RaidDispelOverlayType",
    &["Disabled", "UseDebuffColor", "UseBlack"],
);

pub const RAID_DISPEL_OVERLAY_TYPE_META: EnumDef = (
    "RaidDispelOverlayTypeMeta",
    &[("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
);
pub const COMBAT_AUDIO_ALERT_PARTY_PERCENT_VALUES_META: EnumDef = (
    "CombatAudioAlertPartyPercentValuesMeta",
    &[("MinValue", 0), ("MaxValue", 10), ("NumValues", 11)],
);
pub const COMBAT_AUDIO_ALERT_PLAYER_CAST_FORMAT_VALUES_META: EnumDef = (
    "CombatAudioAlertPlayerCastFormatValuesMeta",
    &[("MinValue", 0), ("MaxValue", 4), ("NumValues", 5)],
);
pub const COMBAT_AUDIO_ALERT_PLAYER_HEALTH_FORMAT_VALUES_META: EnumDef = (
    "CombatAudioAlertPlayerHealthFormatValuesMeta",
    &[("MinValue", 0), ("MaxValue", 5), ("NumValues", 6)],
);
pub const COMBAT_AUDIO_ALERT_SAY_IF_TARGETED_TYPE_META: EnumDef = (
    "CombatAudioAlertSayIfTargetedTypeMeta",
    &[("MinValue", 0), ("MaxValue", 3), ("NumValues", 4)],
);
pub const COMBAT_AUDIO_ALERT_TARGET_CAST_FORMAT_VALUES_META: EnumDef = (
    "CombatAudioAlertTargetCastFormatValuesMeta",
    &[("MinValue", 0), ("MaxValue", 6), ("NumValues", 7)],
);
pub const COMBAT_AUDIO_ALERT_TARGET_DEATH_BEHAVIOR_META: EnumDef = (
    "CombatAudioAlertTargetDeathBehaviorMeta",
    &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
);
pub const COMBAT_AUDIO_ALERT_TARGET_HEALTH_FORMAT_VALUES_META: EnumDef = (
    "CombatAudioAlertTargetHealthFormatValuesMeta",
    &[("MinValue", 0), ("MaxValue", 8), ("NumValues", 9)],
);
pub const COMBAT_AUDIO_ALERT_DEBUFF_SELF_ALERT_VALUES_META: EnumDef = (
    "CombatAudioAlertDebuffSelfAlertValuesMeta",
    &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
);
pub const COMBAT_AUDIO_ALERT_PLAYER_DEBUFF_FORMAT_VALUES_META: EnumDef = (
    "CombatAudioAlertPlayerDebuffFormatValuesMeta",
    &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
);

// ============================================================================
// NamePlate Style
// ============================================================================

pub const NAME_PLATE_STYLE: SeqEnumDef = (
    "NamePlateStyle",
    &[
        "Modern",
        "Thin",
        "Block",
        "HealthFocus",
        "CastFocus",
        "Legacy",
    ],
);
