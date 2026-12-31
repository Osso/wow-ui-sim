//! Single functions of Retail, PTR and Forever that no stock file calls.
//! See `docs/specs/documented-client-functions.md`.

use super::helpers::{checked, push_nil, register_methods};
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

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
    ("C_Club", &[("SetCommunityID", checked::<Val>)]),
    (
        "C_EncounterJournal",
        &[
            ("GetEncounterJournalLink", encounter_journal_link),
            // The journal data has no item levels for a keystone level or a PvP tier.
            ("SetPreviewMythicPlusLevel", checked::<f64>),
            ("SetPreviewPvpTier", checked::<f64>),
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
    ("C_Spell", &[("GetAuraStatChanges", aura_stat_changes)]),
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
    ("SetConsoleKey", set_console_key),
    // Only a request to the server.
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

/// INFERRED: the colour and the bracket form of the other journal links.
fn encounter_journal_link(state: &mut LuaState) -> LuaResult<u32> {
    let (link_type, id, text, difficulty) = <(i32, i32, String, i32)>::from_stack(state, 1)?;
    let link = format!("|cff66bbff|Hjournal:{link_type}:{id}:{difficulty}|h[{text}]|h|r");
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

/// An SDL mapping line is `GUID,name,binding,...`. INFERRED: only its form decides the result.
fn add_sdl_mapping(state: &mut LuaState) -> LuaResult<u32> {
    let (_platform, mapping) = <(i32, String)>::from_stack(state, 1)?;
    let mut fields = mapping.split(',');
    let guid = fields.next().unwrap_or_default();
    let has_guid = guid.len() == 32 && guid.bytes().all(|byte| byte.is_ascii_hexdigit());
    let has_name = fields.next().is_some_and(|name| !name.is_empty());
    state.push(Val::Bool(has_guid && has_name));
    Ok(1)
}

/// The spell tables have no aura amounts, so a spell changes nothing: 0, an empty list and nil.
fn aura_stat_changes(state: &mut LuaState) -> LuaResult<u32> {
    f64::from_stack(state, 1)?;
    let power_changes = create_table(state);
    state.push(Val::Num(0.0));
    state.push(power_changes);
    state.push(Val::Nil);
    Ok(3)
}

fn close_trait_system(state: &mut LuaState) -> LuaResult<u32> {
    super::c_player_interaction_manager::clear_interaction_type(state, TRAIT_SYSTEM_INTERACTION)?;
    Ok(0)
}

/// INFERRED: the key is the value of the `ConsoleKey` CVar.
fn set_console_key(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    borrow_state(state)?.cvars.set("ConsoleKey", &key);
    Ok(0)
}

/// INFERRED: the text in lower case, with the Latin letters without their accents.
fn case_accent_insensitive(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    let plain: String = text.to_lowercase().chars().map(without_accent).collect();
    let plain = create_string(state, &plain);
    state.push(plain);
    Ok(1)
}

fn without_accent(letter: char) -> char {
    const LETTERS: &[(&str, char)] = &[
        ("àáâãäåāăą", 'a'),
        ("çćĉċč", 'c'),
        ("ďđ", 'd'),
        ("èéêëēĕėęě", 'e'),
        ("ĝğġģ", 'g'),
        ("ìíîïĩīĭį", 'i'),
        ("ñńņň", 'n'),
        ("òóôõöøōŏő", 'o'),
        ("ŕŗř", 'r'),
        ("śŝşš", 's'),
        ("ţťŧ", 't'),
        ("ùúûüũūŭůűų", 'u'),
        ("ýÿŷ", 'y'),
        ("źżž", 'z'),
    ];
    LETTERS
        .iter()
        .find(|(accented, _)| accented.contains(letter))
        .map_or(letter, |&(_, plain)| plain)
}
