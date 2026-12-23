//! Source-published Forever 1.60.1 finite enums and constants.

use crate::lua_api::methods::{create_string, create_table, table_get, table_set};
use rilua::Val;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) {
    register_enums(state);
    register_constants(state);
}

fn register_enums(state: &mut LuaState) {
    let enums = super::helpers::ensure_enum_table(state);
    publish(
        state,
        enums,
        "WeaponSlot",
        &[("MainHand", 0), ("OffHand", 1), ("Ranged", 2)],
    );
    publish(
        state,
        enums,
        "WeaponSlotMeta",
        &[("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
    );
    register_item_container_enums(state, enums);
    register_tracking_filters(state, enums);
    register_ping_results(state, enums);
    register_gamepad_overrides(state, enums);
    register_provider_experience_enums(state, enums);
    register_lfg_voice_mode(state, enums);
    register_loot_method_styles(state, enums);
}

fn register_loot_method_styles(state: &mut LuaState, enums: Val) {
    // Forever 70707 LootConstantsDocumentation.lua:22-32.
    let values = super::helpers::ensure_paired_table_field(state, enums, "LootMethodStyles")
        .expect("Enum group must have a secure registration peer");
    super::helpers::set_namespace_member(state, values, "PersonalOnly", Val::Nil)
        .expect("Enum group must have a secure registration peer");
    publish(
        state,
        enums,
        "LootMethodStyles",
        &[("Mainline", 0), ("Vanilla", 1)],
    );
    publish(
        state,
        enums,
        "LootMethodStylesMeta",
        &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
    );
}

fn register_lfg_voice_mode(state: &mut LuaState, enums: Val) {
    // Forever LFGConstantsDocumentation.lua:34-45; consumed by the VanillaStyle voice module.
    publish(
        state,
        enums,
        "LFGEntryVoiceMode",
        &[("None", 0), ("Legacy", 1), ("Discord", 2), ("Custom", 3)],
    );
    publish(
        state,
        enums,
        "LFGEntryVoiceModeMeta",
        &[("MinValue", 0), ("MaxValue", 3), ("NumValues", 4)],
    );
}

fn register_provider_experience_enums(state: &mut LuaState, enums: Val) {
    // Selected Forever 1.60.1.70374 VoiceChatDocumentation.lua.
    publish(
        state,
        enums,
        "VoiceProviderID",
        &[("Legacy", 0), ("Discord", 1)],
    );
    publish(
        state,
        enums,
        "VoiceProviderIDMeta",
        &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
    );
    // Selected Forever 1.60.1.70707 GameRulesDocumentation.lua.
    publish(
        state,
        enums,
        "ForeverExperiencePreset",
        &[("Classic", 0), ("Enhanced", 1)],
    );
    publish(
        state,
        enums,
        "ForeverExperiencePresetMeta",
        &[("MinValue", 0), ("MaxValue", 1), ("NumValues", 2)],
    );
}

/// VERIFIED on Forever 1.60.1.70707 (clean-room item 76). The shared list has two other names.
pub(crate) fn register_game_rules(state: &mut LuaState) {
    let rules = sim_game_rules::FOREVER_GAME_RULES;
    let enums = super::helpers::ensure_enum_table(state);
    let values = super::helpers::ensure_paired_table_field(state, enums, "GameRule")
        .expect("Enum group must have a secure registration peer");
    for absent in ["NoMultiboxing", "SpellbookPanelDisabled"] {
        super::helpers::set_namespace_member(state, values, absent, Val::Nil)
            .expect("Enum group must have a secure registration peer");
    }
    publish(state, enums, "GameRule", rules);
    publish(
        state,
        enums,
        "GameRuleMeta",
        &[
            ("MinValue", rules[0].1),
            ("MaxValue", rules[rules.len() - 1].1),
            ("NumValues", rules.len() as i32),
        ],
    );
}

pub(crate) fn register_player_swing_type(state: &mut LuaState) {
    // Shared enum bootstrap also restores this publication after cleanup.
    let enums = super::helpers::ensure_enum_table(state);
    // Forever SwingTimerDocumentation.lua publishes the event payload enum.
    publish(
        state,
        enums,
        "PlayerSwingType",
        &[("MainHand", 0), ("OffHand", 1), ("Ranged", 2)],
    );
    publish(
        state,
        enums,
        "PlayerSwingTypeMeta",
        &[("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
    );
}

fn register_gamepad_overrides(state: &mut LuaState, enums: Val) {
    publish(state, enums, "GamepadPossessBarOverride", POSSESS_OVERRIDES);
    publish(
        state,
        enums,
        "GamepadPossessBarOverrideMeta",
        &[("MinValue", 1), ("MaxValue", 12), ("NumValues", 12)],
    );
    publish(state, enums, "GamepadStanceBarOverride", STANCE_OVERRIDES);
    publish(
        state,
        enums,
        "GamepadStanceBarOverrideMeta",
        &[("MinValue", 1), ("MaxValue", 12), ("NumValues", 12)],
    );
}

fn register_constants(state: &mut LuaState) {
    let constants = super::helpers::ensure_global_table(state, "Constants");
    register_character_name_separators(state, constants);
    register_pet_constants(state, constants);
    register_transmog_constants(state, constants);
    register_quest_and_level_constants(state, constants);
}

fn register_character_name_separators(state: &mut LuaState, constants: Val) {
    // Native Forever 70425 camelot-enums.txt and Wowless 70532 globals.yaml:
    // display names use a space between first name and surname; links use '-'.
    let separators = match table_get(state, constants, "CharacterNameSeparatorConsts") {
        table @ Val::Table(_) => table,
        _ => {
            let table = create_table(state);
            table_set(state, constants, "CharacterNameSeparatorConsts", table);
            table
        }
    };
    for (name, separator) in [
        (
            "CHARACTERNAME_LINK_SEPARATOR",
            super::forever_tutorial_and_names::LINK_SEPARATOR,
        ),
        ("CHARACTERNAME_REALMNAME_SEPARATOR", "-"),
        (
            "CHARACTERNAME_SURNAME_SEPARATOR",
            super::forever_tutorial_and_names::SURNAME_SEPARATOR,
        ),
    ] {
        let value = create_string(state, separator);
        table_set(state, separators, name, value);
    }
}

fn register_pet_constants(state: &mut LuaState, constants: Val) {
    // Forever PetConstantsDocumentation 1.60.1 lines 49-54: one learned slot,
    // two stable slots, and three hunter slots (2 + 1). MAX_SUMMONABLE_HUNTER_PETS
    // and STABLED_PETS_FIRST_SLOT_INDEX alias the learned-slot value there.
    publish_constant_group(
        state,
        constants,
        "PetConsts",
        &[
            ("NUM_PET_SLOTS_THAT_NEED_LEARNED_SPELL", 1),
            ("MAX_SUMMONABLE_HUNTER_PETS", 1),
            ("STABLED_PETS_FIRST_SLOT_INDEX", 1),
            ("MAX_STABLE_SLOTS", 2),
            ("NUM_PET_SLOTS_HUNTER", 3),
        ],
    );
}

fn register_transmog_constants(state: &mut LuaState, constants: Val) {
    publish_constant_group(state, constants, "Transmog", &[("NoTransmogID", 0)]);
    publish_constant_group(
        state,
        constants,
        "TransmogOutfitDataConsts",
        &[("CLEAR_TRANSMOG_OUTFIT_MANUAL_SPELL_ID", 1_247_917)],
    );
    publish_constant_group(state, constants, "LegacyConsts", LEGACY_CONSTANTS);
}

fn register_quest_and_level_constants(state: &mut LuaState, constants: Val) {
    publish_constant_group(
        state,
        constants,
        "QuestLogConsts",
        &[("MAXIMUM_NUM_QUESTS_LOG_CAN_ACCEPT", 40)],
    );
    publish_constant_group(
        state,
        constants,
        "LevelConstsExposed",
        &[
            ("MIN_RES_SICKNESS_LEVEL", 10),
            ("MIN_ACHIEVEMENT_LEVEL", 10),
            ("MIN_TALENT_LEVEL", 10),
        ],
    );
}

// Forever 1.60.1.70707 BagIndexConstantsDocumentation.lua. Character tabs
// 1–6 retain their shared IDs; account tabs shift beyond all nine of them.
const FOREVER_BANK_BAG_INDICES: &[(&str, i32)] = &[
    ("CharacterBankTab_7", 12),
    ("CharacterBankTab_8", 13),
    ("CharacterBankTab_9", 14),
    ("AccountBankTab_1", 15),
    ("AccountBankTab_2", 16),
    ("AccountBankTab_3", 17),
    ("AccountBankTab_4", 18),
    ("AccountBankTab_5", 19),
    ("AccountBankTab_6", 20),
    ("AccountBankTab_7", 21),
    ("AccountBankTab_8", 22),
    ("AccountBankTab_9", 23),
];

pub(crate) fn register_bag_indices(state: &mut LuaState) {
    let enums = super::helpers::ensure_enum_table(state);
    publish(state, enums, "BagIndex", FOREVER_BANK_BAG_INDICES);
    publish(
        state,
        enums,
        "BagIndexMeta",
        &[("MinValue", -3), ("MaxValue", 23), ("NumValues", 27)],
    );
}

fn register_item_container_enums(state: &mut LuaState, enums: Val) {
    register_item_container_subclasses(state, enums);
    register_item_quiver_subclasses(state, enums);
}

fn register_item_container_subclasses(state: &mut LuaState, enums: Val) {
    // Forever 1.60.1.70707 ItemConstantsDocumentation.lua:325-346.
    publish(
        state,
        enums,
        "ItemContainerSubclass",
        &[
            ("Bag", 0),
            ("Soul", 1),
            ("Herb", 2),
            ("Enchanting", 3),
            ("Engineering", 4),
            ("Gem", 5),
            ("Mining", 6),
            ("Leatherworking", 7),
            ("Inscription", 8),
            ("Tacklebox", 9),
            ("Cooking", 10),
            ("Reagent", 11),
        ],
    );
    publish(
        state,
        enums,
        "ItemContainerSubclassMeta",
        &[("MinValue", 0), ("MaxValue", 11), ("NumValues", 12)],
    );
}

fn register_item_quiver_subclasses(state: &mut LuaState, enums: Val) {
    // Forever 1.60.1.70707 ItemConstantsDocumentation.lua:493-506.
    publish(
        state,
        enums,
        "ItemQuiverSubclass",
        &[
            ("ObsoleteQuiver", 0),
            ("ObsoleteBolts", 1),
            ("Quiver", 2),
            ("Ammopouch", 3),
        ],
    );
    publish(
        state,
        enums,
        "ItemQuiverSubclassMeta",
        &[("MinValue", 0), ("MaxValue", 3), ("NumValues", 4)],
    );
}

fn register_tracking_filters(state: &mut LuaState, enums: Val) {
    publish(
        state,
        enums,
        "MinimapTrackingFilter",
        &[("TrainerClass", 8388608), ("VendorAmmo", 16777216)],
    );
    publish(
        state,
        enums,
        "MinimapTrackingFilterMeta",
        &[("MinValue", 0), ("MaxValue", 16777216), ("NumValues", 26)],
    );
}

fn register_ping_results(state: &mut LuaState, enums: Val) {
    publish(state, enums, "PingResult", &[("FailedSilent", 8)]);
    publish(
        state,
        enums,
        "PingResultMeta",
        &[("MinValue", 0), ("MaxValue", 8), ("NumValues", 9)],
    );
    // Forever 70707 PingConstantsDocumentation.lua:37–48.
    publish(
        state,
        enums,
        "PingSetTargetState",
        &[("Ok", 0), ("Failed", 1), ("FailedSilent", 2)],
    );
    publish(
        state,
        enums,
        "PingSetTargetStateMeta",
        &[("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
    );
}

/// Forever Constants groups stay ordinary-only, as on master; the R88y Evidence: pr46-49-decomp-answers.md, sections R88y.
/// secure peer model applies to `Enum` registration here.
fn publish_constant_group(
    state: &mut LuaState,
    constants: Val,
    name: &str,
    fields: &[(&str, i32)],
) {
    let values = match table_get(state, constants, name) {
        value @ Val::Table(_) => value,
        _ => {
            let value = create_table(state);
            table_set(state, constants, name, value);
            value
        }
    };
    for &(field, value) in fields {
        table_set(state, values, field, Val::Num(f64::from(value)));
    }
}

fn publish(state: &mut LuaState, root: Val, name: &str, fields: &[(&str, i32)]) {
    let values = super::helpers::ensure_paired_table_field(state, root, name)
        .expect("Enum group must have a secure registration peer");
    for &(field, value) in fields {
        super::helpers::set_namespace_member(state, values, field, Val::Num(f64::from(value)))
            .expect("Enum group must have a secure registration peer");
    }
}

// Forever LegacyConstantsDocumentation.lua.
const LEGACY_CONSTANTS: &[(&str, i32)] = &[
    ("LEGACY_REWARD_TRACK_FACTION_ID", 2802),
    ("LEGACY_POINTS_TRAIT_CURRENCY_ID", 4225),
    ("LEGACY_TREE_PROFESSIONS_ID", 1187),
    ("LEGACY_TREE_ADVENTURE_ID", 1188),
    ("LEGACY_TREE_PROGRESSION_ID", 1189),
    ("LEGACY_TREE_ADVENTURE_TALENTED_NODE_ID", 110298),
];

// Forever GamepadUIDocumentation.lua; None deliberately differs from possession.
const STANCE_OVERRIDES: &[(&str, i32)] = &[
    ("None", 1),
    ("Page1LeftBar", 2),
    ("Page1RightBar", 3),
    ("Page1BottomBar", 4),
    ("Page2TopBar", 5),
    ("Page2LeftBar", 6),
    ("Page2RightBar", 7),
    ("Page2BottomBar", 8),
    ("Page3TopBar", 9),
    ("Page3LeftBar", 10),
    ("Page3RightBar", 11),
    ("Page3BottomBar", 12),
];

const POSSESS_OVERRIDES: &[(&str, i32)] = &[
    ("SpecialPageTopBar", 1),
    ("Page1LeftBar", 2),
    ("Page1RightBar", 3),
    ("Page1BottomBar", 4),
    ("Page2TopBar", 5),
    ("Page2LeftBar", 6),
    ("Page2RightBar", 7),
    ("Page2BottomBar", 8),
    ("Page3TopBar", 9),
    ("Page3LeftBar", 10),
    ("Page3RightBar", 11),
    ("Page3BottomBar", 12),
];
