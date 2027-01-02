//! Single functions of Retail, PTR and Forever that no stock file calls.
//! See `docs/specs/documented-client-functions.md`.

use super::helpers::checked;
use super::helpers::push_nil;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// `Enum.PlayerInteractionType.TraitSystem`.
const TRAIT_SYSTEM_INTERACTION: i32 = 61;

pub type Methods = &'static [(&'static str, RustFn)];

pub const GLOBALS: Methods = &[
    ("CaseAccentInsensitiveParse", case_accent_insensitive),
    // The event profiler is off: no event ID and no times.
    ("GetCurrentEventID", push_nil::<()>),
    ("GetEventTime", checked::<f64>),
    // VERIFIED (answer 647, J): it does not write the CVar. The simulator has no console key.
    ("SetConsoleKey", checked::<String>),
    // INFERRED: no known spell has the stuck effect, so there is no cast.
    ("Stuck", checked::<()>),
];

/// VERIFIED (answer 647, F): link types 0 to 3, the low 16 bits of the difficulty, and `JOURNAL_LINK_COLOR`,
/// whose value is that of the client table `GlobalColor`.
pub fn encounter_journal_link(state: &mut LuaState) -> LuaResult<u32> {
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
/// The level is at least 2, except for the raid difficulties. VERIFIED on Retail (clean-room answer 683).
pub fn set_journal_key_level(state: &mut LuaState) -> LuaResult<u32> {
    const RAID_DIFFICULTIES: std::ops::RangeInclusive<u32> = 14..=17;
    let level = i32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let journal = &mut sim.encounter_journal;
        journal.preview_key_level = if RAID_DIFFICULTIES.contains(&journal.difficulty) {
            level
        } else {
            level.max(2)
        };
    }
    set_journal_preview(state)
}

pub fn set_journal_preview(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    let arguments = [Val::Num(f64::from(difficulty))];
    dispatch_event_now(state, "EJ_DIFFICULTY_UPDATE", &arguments)?;
    Ok(0)
}

/// VERIFIED (answer 647, J): platform 0 is Windows, platform 1 always gives false, a larger one is an error. An SDL
/// mapping line is `GUID,name,binding,...`; INFERRED: only its form decides the result.
pub fn add_sdl_mapping(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn close_trait_system(state: &mut LuaState) -> LuaResult<u32> {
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
