//! Console registry: live CVar storage plus epoch-scoped native command names.

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Enum.ConsoleColorType.DefaultColor from the pinned console declarations.
const DEFAULT_OUTPUT_COLOR: f64 = 0.0;
const CONSOLE_CATEGORY_NONE: f64 = 10.0;
const CONSOLE_COMMAND_TYPE_CVAR: f64 = 0.0;
const CONSOLE_COMMAND_TYPE_COMMAND: f64 = 1.0;

pub(crate) fn get_all_commands(state: &mut LuaState) -> LuaResult<u32> {
    let mut records: Vec<_> = borrow_state(state)?
        .cvars
        .console_keys()
        .into_iter()
        .map(|name| (name, CONSOLE_COMMAND_TYPE_CVAR))
        .collect();
    records.extend(
        native_command_names(
            crate::client_profile::ACTIVE,
            crate::client_profile::ACTIVE_INTERFACE_VERSION,
        )
        .map(|name| (name.to_owned(), CONSOLE_COMMAND_TYPE_COMMAND)),
    );
    // INFERRED: stable case-insensitive ordering; native ordering is undocumented.
    records.sort_by_key(|(name, _)| name.to_lowercase());
    let commands = create_table(state);
    for (index, (name, command_type)) in records.iter().enumerate() {
        let entry = create_command_record(state, name, *command_type);
        set_table_array(state, commands, index as i64 + 1, entry);
    }
    state.push(commands);
    Ok(1)
}

// Forever ConsoleDocumentation.lua:43,101. INFERRED: execute only registered
// CVar reads/writes; console scripts and live client commands are not modeled.
pub(crate) fn execute_cvar(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let command = String::from_stack(state, 1)?;
    let _history = Option::<bool>::from_stack(state, 2)?;
    let accepted = execute_cvar_command(state, command.trim())?;
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn execute_cvar_command(state: &mut LuaState, command: &str) -> LuaResult<bool> {
    let (name, value) = command
        .split_once(char::is_whitespace)
        .map_or((command, None), |(name, rest)| {
            (name, Some(rest.trim_start()))
        });
    let Some(current) = borrow_state(state)?.cvars.get(name) else {
        return Ok(false);
    };
    if let Some(value) = value {
        use crate::lua_api::globals::set_cvar_verb::{combat_write_refused, write_user_cvar};
        if combat_write_refused(state, name)? {
            return Ok(false);
        }
        return write_user_cvar(state, name, value);
    }
    print_command_line(state, &format!("{name} {current}"))?;
    Ok(true)
}

/// `ConsoleEcho(command, addToHistory, prefix)`. INFERRED: one line of the console, not executed.
pub(crate) fn echo(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let command = String::from_stack(state, 1)?;
    let _history = Option::<bool>::from_stack(state, 2)?;
    let prefix = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    print_command_line(state, &format!("{prefix}{command}"))?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub(crate) fn print_matching_commands(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let query = String::from_stack(state, 1)?;
    let folded_query = query.to_ascii_lowercase();
    let names = borrow_state(state)?.cvars.all_keys();
    let mut matches = 0;
    for name in names {
        if name.to_ascii_lowercase().contains(&folded_query) {
            print_command_line(state, &format!("'{name}'"))?;
            matches += 1;
        }
    }
    print_command_line(state, &format!("{matches} matches for '{query}'"))?;
    Ok(0)
}

fn print_command_line(state: &mut LuaState, text: &str) -> LuaResult<()> {
    let message = create_string(state, text);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "CONSOLE_MESSAGE",
        &[message, Val::Num(DEFAULT_OUTPUT_COLOR)],
    )
}

fn native_command_names(
    profile: crate::client_profile::ClientProfile,
    version: u32,
) -> impl Iterator<Item = &'static str> {
    // 11.1.7/11.2.7 additions precede all supported retail epochs. These are
    // catalog records only: graphics/neighborhood command execution is unmodeled.
    const BASELINE: &[&str] = &[
        "GxMemReport",
        "GxSimulateEvent",
        "NeighborhoodAddManager",
        "NeighborhoodCancelInvitation",
        "NeighborhoodGetInvites",
        "NeighborhoodInviteResident",
        "NeighborhoodRemoveManager",
        "NeighborhoodSetName",
        "NeighborhoodSetPublic",
        "OfferNeighborhoodOwnership",
        "PlayerDeclineHousingInvitation",
        "PlayerGetHousingInvitation",
    ];
    let retail = profile.uses_retail_model();
    let baseline = if retail && version >= 120000 {
        BASELINE
    } else {
        &[]
    };
    // INFERRED: later additions remain published, not on unmeasured profiles.
    let later: &[&str] = if retail && version >= 120007 {
        &["fetchBleepProxies", "MemUsageStackTrace"]
    } else {
        &[]
    };
    baseline.iter().chain(later).copied()
}

fn create_command_record(state: &mut LuaState, name: &str, command_type: f64) -> Val {
    let entry = create_table(state);
    let command = create_string(state, name);
    table_set(state, entry, "command", command);
    table_set(state, entry, "category", Val::Num(CONSOLE_CATEGORY_NONE));
    table_set(state, entry, "commandType", Val::Num(command_type));
    // INFERRED: absent native metadata uses None category and empty required
    // strings, not fabricated help or script semantics. No macros/scripts modeled.
    let empty = create_string(state, "");
    for field in ["help", "scriptContents", "scriptParameters"] {
        table_set(state, entry, field, empty);
    }
    entry
}
