//! Single functions of Retail, PTR and Forever that no stock file calls.
//! See `docs/specs/documented-client-functions.md`.

use super::helpers::{checked, push_nil, register_methods};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// `Enum.PlayerInteractionType.TraitSystem`.
const TRAIT_SYSTEM_INTERACTION: i32 = 61;

type Methods = &'static [(&'static str, RustFn)];

const NAMESPACES: &[(&str, Methods)] = &[
    // No guild run, covenant preview or PvP scaling data: no value (MayReturnNothing).
    ("C_ChallengeMode", &[("GetGuildLeaders", checked::<()>)]),
    (
        "C_CovenantPreview",
        &[("GetCovenantInfoForPlayerChoiceResponseID", checked::<f64>)],
    ),
    (
        "C_PvP",
        &[("GetGlobalPvpScalingInfoForSpecID", checked::<f64>)],
    ),
    // Messages to a service that the simulator does not have.
    ("C_Club", &[("SetCommunityID", checked::<String>)]),
    (
        "C_EncounterJournal",
        &[
            ("GetEncounterJournalLink", encounter_journal_link),
            ("SetPreviewMythicPlusLevel", set_journal_preview),
            ("SetPreviewPvpTier", set_journal_preview),
        ],
    ),
    ("C_GamePad", &[("AddSDLMapping", add_sdl_mapping)]),
    (
        "C_Item",
        &[
            // No simulator action leaves a refundable item pending.
            ("EndRefund", checked::<f64>),
            (
                "GetItemUpgradeInfo",
                super::item_upgrade_preview::upgrade_info,
            ),
        ],
    ),
    (
        "C_Spell",
        &[(
            "GetAuraStatChanges",
            super::aura_stat_changes::aura_stat_changes,
        )],
    ),
    (
        "C_Traits",
        &[
            ("CloseTraitSystemInteraction", close_trait_system),
            ("TalentTestUnlearnSpells", checked::<()>),
        ],
    ),
];

const GLOBALS: Methods = &[
    ("CaseAccentInsensitiveParse", case_accent_insensitive),
    // The event profiler is off: no event ID and no times.
    ("GetCurrentEventID", push_nil::<()>),
    ("GetEventTime", checked::<f64>),
    // VERIFIED (answer 647, J): it does not write the CVar. The simulator has no console key.
    ("SetConsoleKey", checked::<String>),
    // INFERRED: no known spell has the stuck effect, so there is no cast.
    ("Stuck", checked::<()>),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (namespace, methods) in NAMESPACES {
        register_methods(state, namespace, methods)?;
    }
    for &(name, function) in GLOBALS {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// VERIFIED (answer 647, F): link types 0 to 3, the low 16 bits of the difficulty, and `JOURNAL_LINK_COLOR`,
/// whose value is that of the client table `GlobalColor`.
fn encounter_journal_link(state: &mut LuaState) -> LuaResult<u32> {
    let (link_type, id, text, difficulty) = <(i32, i32, String, u32)>::from_stack(state, 1)?;
    if !(0..=3).contains(&link_type) {
        return Err(runtime_error("GetEncounterJournalLink: invalid linkType"));
    }
    let difficulty = difficulty & 0xFFFF;
    let link = format!("|cff66bbff|Hjournal:{link_type}:{id}:{difficulty}|h[{text}]|h|r");
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

/// VERIFIED (answer 647, F): both preview setters send the current difficulty, also without a change. The journal
/// loot of the simulator has no item levels, so nothing reads the value.
fn set_journal_preview(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    let arguments = [Val::Num(f64::from(difficulty))];
    dispatch_event_now(state, "EJ_DIFFICULTY_UPDATE", &arguments)?;
    Ok(0)
}

/// VERIFIED (answer 647, J): platform 0 is Windows, platform 1 always gives false, a larger one is an error. An SDL
/// mapping line is `GUID,name,binding,...`; INFERRED: only its form decides the result.
fn add_sdl_mapping(state: &mut LuaState) -> LuaResult<u32> {
    let (platform, mapping) = <(u32, String)>::from_stack(state, 1)?;
    if platform > 1 {
        return Err(runtime_error("AddSDLMapping: platform is out of range"));
    }
    let mut fields = mapping.split(',');
    let guid = fields.next().unwrap_or_default();
    let has_guid = guid.len() == 32 && guid.bytes().all(|byte| byte.is_ascii_hexdigit());
    let has_name = fields.next().is_some_and(|name| !name.is_empty());
    state.push(Val::Bool(platform == 0 && has_guid && has_name));
    Ok(1)
}

/// VERIFIED (answer 647, H): the event comes also without an open window.
fn close_trait_system(state: &mut LuaState) -> LuaResult<u32> {
    super::c_player_interaction_manager::clear_interaction_type(state, TRAIT_SYSTEM_INTERACTION)?;
    dispatch_event_now(state, "TRAIT_SYSTEM_NPC_CLOSED", &[])?;
    Ok(0)
}

/// VERIFIED (answer 647, J): the English locale, the only one of the simulator, changes the case and keeps the accents.
fn case_accent_insensitive(state: &mut LuaState) -> LuaResult<u32> {
    let text: String = String::from_stack(state, 1)?
        .chars()
        .map(lower_case)
        .collect();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

/// The capitals of the native rules: Latin, OE, Y with diaeresis, and Cyrillic. The multiplication sign is one of them.
fn lower_case(letter: char) -> char {
    match letter {
        '×' => '÷',
        'A'..='Z' | 'À'..='Þ' | 'Œ' | 'Ÿ' | 'А'..='Я' | 'Ё' => {
            letter.to_lowercase().next().unwrap_or(letter)
        }
        _ => letter,
    }
}
