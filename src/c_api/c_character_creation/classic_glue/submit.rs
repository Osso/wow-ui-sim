//! Character names and the create request.

use super::catalog::RaceRow;
use super::events::{self, EventArg};
use crate::c_api::c_character_creation_naming::name_rejection;
use crate::c_api::c_login::character_roster::{CharacterSlot, edit_roster, slots_for_sim};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::state_types::{BnetGameAccount, CharacterNameSeparator, DEFAULT_REALM_NAME};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const NAME_MIN_CHARACTERS: usize = 2;
const NAME_MAX_CHARACTERS: usize = 12;
const DEATH_KNIGHT_CLASS_ID: u32 = 6;
const DEATH_KNIGHT_START_LEVEL: i32 = 55;

pub(super) const MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("GenerateRandomName", generate_random_name),
    ("RequestRandomName", request_random_name),
    ("CreateCharacter", create_character),
    ("ToggleSelfFoundMode", toggle_self_found_mode),
];

/// Characters the simulated server allows on its realm. A native client gets
/// this number from the server (VERIFIED Mists). INFERRED values:
/// `CHARACTER_SELECT_MAX_CHARACTERS` of the client's own screen.
pub(crate) fn server_character_limit() -> usize {
    if ACTIVE == ClientProfile::Mists {
        11
    } else {
        9
    }
}

fn generate_random_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state_mut(state)?.classic_creation.random_name();
    let name = create_string(state, name);
    state.push(name);
    Ok(1)
}

fn request_random_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state_mut(state)?.classic_creation.random_name();
    let args = vec![EventArg::Bool(true), EventArg::Text(name.to_string())];
    events::defer(state, "RANDOM_CHARACTER_NAME_RESULT", args)?;
    Ok(0)
}

/// Stores the argument for the next create request; it does not invert the
/// stored value (VERIFIED Mists, INFERRED Era). When native resets it: UNKNOWN.
fn toggle_self_found_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    borrow_state_mut(state)?.classic_creation.self_found = enabled;
    Ok(0)
}

fn create_character(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let outcome = add_character(&mut *borrow_state_mut(state)?, &name);
    let args = match outcome {
        Ok(guid) => vec![EventArg::Bool(true), EventArg::Nil, EventArg::Text(guid)],
        Err(code) => vec![
            EventArg::Bool(false),
            EventArg::Text(code.to_string()),
            EventArg::Nil,
        ],
    };
    events::defer(state, "CHARACTER_CREATION_RESULT", args)?;
    Ok(0)
}

/// Global string key that rejects `name`, if any.
fn rejection(sim: &SimState, name: &str, roster: &[CharacterSlot]) -> Option<&'static str> {
    let length = name.chars().count();
    let taken = roster
        .iter()
        .filter_map(CharacterSlot::resolved_record)
        .any(|record| record.account.character_name.eq_ignore_ascii_case(name));
    if length == 0 {
        Some("CHAR_NAME_NO_NAME")
    } else if length < NAME_MIN_CHARACTERS {
        Some("CHAR_NAME_TOO_SHORT")
    } else if length > NAME_MAX_CHARACTERS {
        Some("CHAR_NAME_TOO_LONG")
    } else if taken {
        Some("CHAR_CREATE_NAME_IN_USE")
    } else if roster.len() >= server_character_limit() {
        Some("CHAR_CREATE_ACCOUNT_LIMIT")
    } else {
        name_rejection(sim, name)
    }
}

/// Append the selected character to the roster and return its GUID.
fn add_character(sim: &mut SimState, name: &str) -> Result<String, &'static str> {
    let roster = slots_for_sim(sim);
    if let Some(code) = rejection(sim, name, &roster) {
        return Err(code);
    }
    let guid = free_guid(&roster);
    let account = new_account(sim, name, guid.clone());
    let race_id = sim.classic_creation.race;
    if sim.classic_creation.female {
        sim.classic_creation.female_guids.insert(guid.clone());
    }
    if sim.classic_creation.self_found {
        sim.classic_creation.self_found_guids.insert(guid.clone());
    }
    let mut slot = CharacterSlot::from(account);
    if let Some(record) = slot.record.as_mut() {
        record.race_id = race_id;
    }
    edit_roster(sim).push(slot);
    Ok(guid)
}

fn free_guid(roster: &[CharacterSlot]) -> String {
    (1..)
        .map(|number| format!("Player-1-{number:08X}"))
        .find(|guid| roster.iter().all(|slot| slot.character_id != *guid))
        .expect("a roster holds fewer characters than there are GUIDs")
}

fn faction_name(race: &RaceRow) -> &'static str {
    match race.alliance {
        0 => "Alliance",
        1 => "Horde",
        _ => "",
    }
}

/// An account row without identity and with no presence.
fn offline_account() -> BnetGameAccount {
    BnetGameAccount {
        wow_account_guid: String::new(),
        game_account_id: 0,
        character_name: String::new(),
        surname: String::new(),
        name_separator: CharacterNameSeparator::Hyphen,
        realm_name: String::new(),
        realm_display_name: String::new(),
        realm_id: 1,
        class_id: 0,
        class_name: String::new(),
        character_level: 1,
        // The simulator has no starting-zone table.
        area_name: String::new(),
        is_online: false,
        is_game_afk: false,
        is_game_busy: false,
        client_program: "WoW".to_string(),
        faction_name: String::new(),
        race_name: String::new(),
        rich_presence: String::new(),
        can_summon: false,
        is_in_current_region: true,
        has_focus: false,
        wow_project_id: 1,
        timerunning_season_id: 0,
        region_id: 1,
        player_guid: String::new(),
    }
}

fn new_account(sim: &SimState, name: &str, guid: String) -> BnetGameAccount {
    let creation = &sim.classic_creation;
    let (race, class) = (creation.race_row(), creation.class_row());
    let mut account = BnetGameAccount {
        wow_account_guid: guid,
        character_name: name.to_string(),
        realm_name: DEFAULT_REALM_NAME.to_string(),
        realm_display_name: DEFAULT_REALM_NAME.to_string(),
        class_id: class.id as i32,
        class_name: class.name.to_string(),
        faction_name: faction_name(race).to_string(),
        race_name: race.name.to_string(),
        ..offline_account()
    };
    if class.id == DEATH_KNIGHT_CLASS_ID {
        account.character_level = DEATH_KNIGHT_START_LEVEL;
    }
    account
}
