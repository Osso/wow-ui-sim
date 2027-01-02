//! Spell / talent / macro pickup verbs. Routes through
//! `SimState.cursor_item` and the macro table.
//!
//! Migrates 8 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `PickupSpell(spellId)`        — cursor = Spell(spellId)
//! - `PickupTalent(talentId)`      — cursor = Talent(talentId, pvp=false)
//! - `PickupPvpTalent(talentId)`   — cursor = Talent(talentId, pvp=true)
//! - `PickupPetAction(slot)`       — Retail transfers supplied pet action records.
//! - `PickupMacro(index)`          — cursor = Macro(macro_index)
//! - `RunMacro(index_or_name [, button])` — run the body. Silent no-op for unknown.
//! - `StopMacro()`                 — skip the later lines of the active macro.
//! - `EditMacro(index_or_name, name?, icon?, body?)` — update macro
//!                                     name / icon / body in-place. Auto-
//!                                     grows the macro table when passing
//!                                     an index beyond current length.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::globals::real::macro_mutations::{
    create_macro, delete_macro, edit_macro, get_macro_index_by_name, resolve_macro_slot,
    stack_string,
};
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(feature = "client-wrath")]
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::lua_api::globals::spell_macro_verbs::MacroRun;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::spell_macro_verbs::call_named_global;
use sim_combat::lua_api::globals::spell_macro_verbs::check_macro_deadline;
use sim_combat::lua_api::globals::spell_macro_verbs::ensure_namespace_table;
use sim_combat::lua_api::globals::spell_macro_verbs::macro_deadline;
use sim_combat::lua_api::globals::spell_macro_verbs::pickup_macro;
use sim_combat::lua_api::globals::spell_macro_verbs::pickup_pet_action;
use sim_combat::lua_api::globals::spell_macro_verbs::pickup_pvp_talent;
use sim_combat::lua_api::globals::spell_macro_verbs::pickup_spell;
use sim_combat::lua_api::globals::spell_macro_verbs::pickup_talent;
#[cfg(feature = "retail-12-0-7")]
use sim_combat::lua_api::globals::spell_macro_verbs::read_authenticated_macro_text;
#[cfg(feature = "retail-12-0-5")]
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::spell_macro_verbs::run_target_marker_command;
use sim_combat::lua_api::globals::spell_macro_verbs::running_macro;
use sim_combat::lua_api::globals::spell_macro_verbs::running_macro_button;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::spell_macro_verbs::split_macro_command;
use sim_combat::lua_api::globals::spell_macro_verbs::stop_macro;
use std::time::Instant;

/// `RunMacro(index_or_name)` — run the body of the resolved slot. `RunMacroText` uses the same
/// executor (WM47, VERIFIED on Retail). A tainted caller is refused only for a macro that exists
/// (clean room request 105, VERIFIED on Mists), so the body starts without taint.
fn run_macro(state: &mut LuaState) -> LuaResult<u32> {
    let macros = borrow_state(state)?.macros.clone();
    let Some(zero_based) = resolve_macro_slot(state, 1, &macros) else {
        return Ok(0);
    };
    let Some(entry) = macros
        .get(zero_based)
        .filter(|entry| !entry.name.is_empty())
    else {
        return Ok(0);
    };
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let button = stack_string(state, 2);
    execute_macro_text(state, &entry.body, Some(zero_based as u32 + 1), button)?;
    Ok(0)
}

fn run_macro_text(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let (text, button) = read_authenticated_macro_text(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let Some(text) = stack_string(state, 1) else {
        return Ok(0);
    };
    #[cfg(not(feature = "retail-12-0-7"))]
    let button = stack_string(state, 2);

    execute_macro_text(state, &text, None, button)?;
    Ok(0)
}

/// Run each line until `StopMacro`. While a macro is active, a second macro is refused without
/// an error (clean room answer 113: VERIFIED on Mists and Retail, INFERRED on the other clients
/// and for a macro on an action slot). `StopMacro` lifts this guard, so one time limit covers
/// the outermost macro and all macros that its lines start.
pub(crate) fn execute_macro_text(
    state: &mut LuaState,
    text: &str,
    macro_id: Option<u32>,
    button: Option<String>,
) -> LuaResult<()> {
    if borrow_state(state)?.macro_run.active {
        return Ok(());
    }
    let deadline = macro_deadline(state)?;
    let run = MacroRun {
        active: true,
        macro_id,
        button,
        deadline: Some(deadline),
        global_cooldown_used: false,
    };
    let outer = std::mem::replace(&mut borrow_state_mut(state)?.macro_run, run);
    let result = crate::lua_api::execution_budget::with_macro_watchdog(
        state,
        deadline.saturating_duration_since(Instant::now()),
        |state| run_macro_lines(state, text, deadline),
    );
    borrow_state_mut(state)?.macro_run = outer;
    result
}

/// INFERRED (clean room answer 113): an error in one line does not stop the later lines.
fn run_macro_lines(state: &mut LuaState, text: &str, deadline: Instant) -> LuaResult<()> {
    for line in text.split(['\r', '\n']).filter(|line| !line.is_empty()) {
        check_macro_deadline(deadline)?;
        if let Err(error) = run_macro_text_line(state, line) {
            call_error_handler_state(state, &error.to_string());
        }
        if !borrow_state(state)?.macro_run.active {
            break;
        }
    }
    Ok(())
}

/// Wrath `FrameXML/ChatFrame.lua:2467-2480` gives each line of this event to its command
/// parser. INFERRED: the native handler of 3.3.5a was not read. The skipped lines are those
/// of Retail (W24); the original parser would send them to the chat.
#[cfg(feature = "client-wrath")]
fn run_macro_text_line(state: &mut LuaState, line: &str) -> LuaResult<()> {
    if line.starts_with(['#', '-']) {
        return Ok(());
    }
    let line = create_string(state, line);
    super::state_backed_queries::dispatch_event_now(state, "EXECUTE_CHAT_LINE", &[line])
}

#[cfg(not(feature = "client-wrath"))]
fn run_macro_text_line(state: &mut LuaState, line: &str) -> LuaResult<()> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    if crate::c_api::c_macro::line_callback::dispatch_if_installed(state, line)? {
        return Ok(());
    }
    run_macro_text_line_native(state, line)
}

#[cfg(not(feature = "client-wrath"))]
fn run_macro_text_line_native(state: &mut LuaState, line: &str) -> LuaResult<()> {
    let trimmed = line.trim();
    if trimmed.is_empty() || !trimmed.starts_with('/') {
        return Ok(());
    }

    let Some((command, argument)) = split_macro_command(trimmed) else {
        return Ok(());
    };
    match command.as_str() {
        "/target" | "/tar" => call_named_global(state, "TargetUnit", argument),
        "/focus" => call_named_global(state, "FocusUnit", argument),
        "/cast" | "/spell" => call_named_global(state, "CastSpellByName", argument),
        #[cfg(feature = "retail-12-0-5")]
        "/tm" => run_target_marker_command(state, argument),
        #[cfg(feature = "retail-12-0-5")]
        "/outfit" => crate::c_api::c_transmog_outfit_info::run_outfit_command(state, argument),
        #[cfg(feature = "retail-12-0-5")]
        "/equipset" => {
            crate::c_api::equipment_set_command::run_equipment_set_command(state, argument)
        }
        _ => Ok(()),
    }
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetMacroIndexByName", get_macro_index_by_name)?;
    LuaApiMut::register_function(lua, "CreateMacro", create_macro)?;
    LuaApiMut::register_function(lua, "DeleteMacro", delete_macro)?;
    LuaApiMut::register_function(lua, "PickupSpell", pickup_spell)?;
    // INFERRED: the cursor holds the same spell as after a drag from the pet book.
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "PickupPetSpell", pickup_spell)?;
    LuaApiMut::register_function(lua, "PickupTalent", pickup_talent)?;
    LuaApiMut::register_function(lua, "PickupPvpTalent", pickup_pvp_talent)?;
    LuaApiMut::register_function(lua, "PickupPetAction", pickup_pet_action)?;
    LuaApiMut::register_function(lua, "PickupMacro", pickup_macro)?;
    LuaApiMut::register_function(lua, "RunMacro", run_macro)?;
    LuaApiMut::register_function(lua, "GetRunningMacro", running_macro)?;
    LuaApiMut::register_function(lua, "GetRunningMacroButton", running_macro_button)?;
    // Wrath FrameXML/SecureTemplates.lua:378 calls the global form.
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "RunMacroText", run_macro_text)?;
    LuaApiMut::register_function(lua, "StopMacro", stop_macro)?;
    LuaApiMut::register_function(lua, "EditMacro", edit_macro)?;
    let c_macro = ensure_namespace_table(lua.state_mut(), "C_Macro");
    table_set_rust_fn_static(lua.state_mut(), c_macro, "RunMacroText", run_macro_text)?;
    Ok(())
}
