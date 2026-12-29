//! The game rules that a live Forever realm sends.

use crate::GameRuleValue;
use StartValue::{Bool, Float, Int};

/// An active rule of the realm. The client does not tell the number of a rule that is not an
/// integer.
#[derive(Clone, Copy)]
pub(crate) enum StartValue {
    Int(i32),
    Float,
    Bool,
}

/// The real number is UNKNOWN; it is not 0, because the rule is active.
const UNKNOWN_FLOAT: f64 = 0.5;

impl From<StartValue> for GameRuleValue {
    fn from(value: StartValue) -> Self {
        match value {
            Int(number) => Self::from_number(f64::from(number)),
            Float => Self::from_number(UNKNOWN_FLOAT),
            Bool => Self::true_marker(),
        }
    }
}

/// VERIFIED on a live client, Forever 1.60.1.71619: these 41 of the 169 rules are active, at
/// addon load, at world entry and 5 seconds later, and the integers have these values. The
/// types are INFERRED: `Cfg_GameRules` of build 70783, column `RuleType`, and each rule that is
/// not an integer reads 0. Rule 5 came through a 32-bit float, so it can be up to 64 off.
pub(crate) const FOREVER_START_RULES: &[(i32, StartValue)] = &[
    (3, Int(9_999_999)),     // MaxCharReservationsPerRealm
    (4, Int(3)),             // MaxAccountCharReservationsPerContentset
    (5, Int(1_793_833_216)), // EtaRealmLaunchTime
    (23, Int(1)),            // DisableHonorDecay
    (33, Int(20)),           // CustomActionbarOverlayHeightOffset
    (42, Int(1)),            // EncounterJournalDisabled
    (63, Int(1)),            // ChatLinkLevelToastsDisabled
    (70, Int(1)),            // WorldMapHelpPlateDisabled
    (89, Bool),              // AeLootDisabled
    (90, Bool),              // BinarySpellPushbackResist
    (93, Int(2)),            // PremadeGroupFinderStyle
    (101, Int(1)),           // MerchantFilterDisabled
    (102, Int(1)),           // HousingDashboardDisabled
    (109, Bool),             // TransmogEnabled
    (112, Bool),             // SingleTargetComboPoints
    (114, Int(1)),           // DisableCampsites
    (157, Int(1)),           // LootMethodStyle
    (162, Int(1)),           // DisableQuickJoin
    (173, Bool),             // UnflaggedPlayersCanAttackPvPFlaggedPlayers
    (174, Int(1)),           // CreatureDamageMultiplierAllowedSources
    (177, Bool),             // EnableAmmoSystem
    (181, Bool),             // ThrownWeaponsUseDurability
    (182, Bool),             // AutoLearnPetSpells
    (195, Bool),             // RPEDisabled
    (197, Bool),             // QuestLootRoundRobin
    (199, Int(-5)),          // StandardQuestXPDecayLevelOffset
    (200, Float),            // MinimumXPDecayCoefficient
    (206, Bool),             // ReagentBagsFitItemsOfTheirBagFamily
    (209, Bool),             // FishingClassicDifficulty
    (211, Bool),             // CraftFromBankRestricted
    (216, Int(1)),           // DynamicDistrictAffinityAssignmentAlgorithm
    (228, Bool),             // TrackAchievementsDisabled
    (241, Bool),             // DontAllowPartialTicks
    (242, Bool),             // EnableMaxBuffLevelDifference
    (243, Bool),             // PreventXPAndLootForExcessiveOutsideHelp
    (244, Bool),             // ManaRegenBonusStatMeansMp5
    (247, Bool),             // CannotSkinCreaturesTooHighLevelForYourSkinningSkill
    (249, Int(500)),         // RangedAttackDelay
    (251, Int(1)),           // AllowEmptyLoot
    (252, Bool),             // WeaponSwapIgnoresCombatSwapCd
    (255, Bool),             // RequirePvPFlagForPvPKillCredit
];
