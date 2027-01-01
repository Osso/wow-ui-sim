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
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};
use std::time::Instant;

/// The active macro record of the native client.
#[derive(Default)]
pub struct MacroRun {
    /// `StopMacro` clears it, also while the line that called it still runs.
    active: bool,
    /// One-based index of the macro; `None` for the text of `RunMacroText`.
    macro_id: Option<u32>,
    /// The mouse button that the caller of the macro gave.
    pub(crate) button: Option<String>,
    /// End of the time limit of the outermost macro.
    deadline: Option<Instant>,
}

impl MacroRun {
    pub(crate) fn is_active(&self) -> bool {
        self.active
    }
}

const PET_ACTION_SPELL_OFFSET: u32 = 1_000_000;

fn ensure_namespace_table(state: &mut LuaState, namespace: &'static str) -> GcRef<Table> {
    let key = state.gc.intern_string_static(namespace.as_bytes());
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|table| table.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(table_ref)) = existing {
        return table_ref;
    }

    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), table, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    table_ref
}

fn stack_u32(state: &mut LuaState, index: i32) -> Option<u32> {
    match stack_val(state, index) {
        Val::Num(n) if n >= 0.0 => Some(n as u32),
        _ => None,
    }
}

/// `PickupSpell(spellId)` — cursor = Spell.
fn pickup_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    crate::lua_api::globals::real::cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    Ok(0)
}

/// `PickupTalent(talentId)` — cursor = Talent (pvp=false).
fn pickup_talent(state: &mut LuaState) -> LuaResult<u32> {
    pickup_talent_with_pvp_flag(state, false)
}

/// `PickupPvpTalent(talentId)` — cursor = Talent (pvp=true).
fn pickup_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    pickup_talent_with_pvp_flag(state, true)
}

fn pickup_talent_with_pvp_flag(state: &mut LuaState, pvp: bool) -> LuaResult<u32> {
    let Some(talent_id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let cursor = CursorInfo::Talent { talent_id, pvp };
    crate::lua_api::globals::real::cursor_model::place(state, cursor)?;
    Ok(0)
}

/// Pickup a pet action, or transfer the held source to a destination.
fn pickup_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        return Ok(0);
    };
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        return transfer_pet_action(state, slot);
    }
    let packed_action = borrow_state(state)?
        .pet_actions
        .get((slot as usize).wrapping_sub(1))
        .map_or(0, |action| action.packed_action);
    let cursor = CursorInfo::PetAction {
        slot,
        spell_id: PET_ACTION_SPELL_OFFSET.saturating_add(slot),
        packed_action,
    };
    crate::lua_api::globals::real::cursor_model::place(state, cursor)?;
    Ok(0)
}

fn transfer_pet_action(state: &mut LuaState, slot: u32) -> LuaResult<u32> {
    let index = (slot as usize).wrapping_sub(1);
    let mut sim = borrow_state_mut(state)?;
    let Some(action) = sim.pet_actions.get(index) else {
        return Ok(0);
    };
    if let Some(CursorInfo::PetAction { slot: source, .. }) = sim.cursor_item {
        let source_index = (source as usize).wrapping_sub(1);
        if source_index >= sim.pet_actions.len() {
            return Ok(0);
        }
        sim.pet_actions.swap(source_index, index);
        drop(sim);
        crate::lua_api::globals::real::cursor_model::clear(state)?;
        crate::lua_api::script_helpers::fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
        return Ok(0);
    }
    if !action.has_action {
        return Ok(0);
    }
    let cursor = CursorInfo::PetAction {
        slot,
        spell_id: action.spell_id.unwrap_or_default(),
        packed_action: action.packed_action,
    };
    drop(sim);
    crate::lua_api::globals::real::cursor_model::place(state, cursor)?;
    Ok(0)
}

/// `PickupMacro(index)` — cursor = Macro(index).
fn pickup_macro(state: &mut LuaState) -> LuaResult<u32> {
    let Some(macro_index) = stack_u32(state, 1) else {
        return Ok(0);
    };
    crate::lua_api::globals::real::cursor_model::place(state, CursorInfo::Macro { macro_index })?;
    Ok(0)
}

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

/// `StopMacro()` — clear the active record. The macro ends before its next line, not in the
/// line that runs now (clean room answer 113: VERIFIED on Mists and Retail).
fn stop_macro(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.macro_run.active = false;
    sim.macro_run.macro_id = None;
    sim.macro_run.button = None;
    Ok(0)
}

/// `GetRunningMacro()`: the index of the macro that runs, or nil (clean-room answer 651j; INFERRED on
/// the Classic clients).
fn running_macro(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.macro_run.macro_id;
    state.push(id.map_or(Val::Nil, |id| Val::Num(id.into())));
    Ok(1)
}

/// `GetRunningMacroButton()`: the mouse button of the macro that runs, or nil.
fn running_macro_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = borrow_state(state)?.macro_run.button.clone();
    let value = button.map_or(Val::Nil, |button| create_string(state, &button));
    state.push(value);
    Ok(1)
}

/// `C_Macro.RunMacroText(text [, button])` — execute the supported secure macro
/// slash commands through the same globals SecureTemplates would have called.
#[cfg(feature = "retail-12-0-7")]
fn read_authenticated_macro_text(state: &LuaState) -> LuaResult<(String, Option<String>)> {
    // Authenticate all declared inputs and extras before validating text.
    for value in state.stack.iter().take(state.top).skip(state.base) {
        rilua::table_security::unwrap_secret(state, *value)?;
    }
    let text = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let button = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    // INFERRED: nil button remains accepted for existing cached/host callers.
    let button = match button {
        Val::Nil => None,
        button => Some(read_macro_string(state, button)?),
    };
    Ok((read_macro_string(state, text)?, button))
}

#[cfg(feature = "retail-12-0-7")]
fn read_macro_string(state: &LuaState, value: Val) -> LuaResult<String> {
    if !matches!(value, Val::Str(_)) {
        return Err(rilua::runtime_error(
            "C_Macro.RunMacroText: expected string",
        ));
    }
    crate::lua_api::methods::val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("C_Macro.RunMacroText: expected UTF-8 string"))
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

/// A macro that starts after `StopMacro` in a line keeps the limit of the outermost macro.
fn macro_deadline(state: &LuaState) -> LuaResult<Instant> {
    let Some(deadline) = borrow_state(state)?.macro_run.deadline else {
        return Ok(Instant::now() + crate::lua_api::execution_budget::watchdog_timeout(state)?);
    };
    check_macro_deadline(deadline)?;
    Ok(deadline)
}

fn check_macro_deadline(deadline: Instant) -> LuaResult<()> {
    if Instant::now() >= deadline {
        return Err(rilua::runtime_error("script ran too long"));
    }
    Ok(())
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

/// Bounded numeric /tm dispatch; shares condition parsing and marker state.
#[cfg(feature = "retail-12-0-5")]
fn run_target_marker_command(state: &mut LuaState, argument: &str) -> LuaResult<()> {
    let selected = {
        let sim = borrow_state(state)?;
        super::security::resolve_cmd_option_with_unit(argument, &sim)
            .map(|(marker, unit)| (marker.to_owned(), unit.to_owned()))
    };
    let Some((marker, unit)) = selected else {
        return Ok(());
    };
    // INFERRED: invalid/out-of-range input is an atomic no-op; ! is unmodeled.
    #[cfg(feature = "retail-12-0-7")]
    let (marker, only_unmarked) = match marker.strip_prefix('~') {
        Some(number) => (number, true),
        None => (marker.as_str(), false),
    };
    #[cfg(not(feature = "retail-12-0-7"))]
    let marker = marker.as_str();
    let Ok(marker) = marker.parse::<u8>() else {
        return Ok(());
    };
    if marker > 8 {
        return Ok(());
    }
    #[cfg(feature = "retail-12-0-7")]
    if only_unmarked {
        let sim = borrow_state(state)?;
        let Some(target) = super::targeting_verbs::resolve_unit_snapshot(&sim, &unit) else {
            return Ok(());
        };
        if sim.unit_raid_target_icons.contains_key(&target.guid) {
            return Ok(());
        }
    }
    let function = LuaApiMut::get_global_val(state, "SetRaidTarget");
    let unit = create_string(state, &unit);
    call_function_state(state, function, &[unit, Val::Num(f64::from(marker))])?;
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
fn split_macro_command(line: &str) -> Option<(String, &str)> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let command = parts.next()?.to_ascii_lowercase();
    let argument = parts.next().unwrap_or_default().trim();
    let permits_empty = cfg!(feature = "retail-12-0-5") && command == "/outfit";
    if argument.is_empty() && !permits_empty {
        return None;
    }
    Some((command, argument))
}

#[cfg(not(feature = "client-wrath"))]
fn call_named_global(state: &mut LuaState, name: &str, argument: &str) -> LuaResult<()> {
    let function = LuaApiMut::get_global_val(state, name);
    if !matches!(function, Val::Function(_)) {
        return Ok(());
    }
    let argument = create_string(state, argument);
    call_function_state(state, function, &[argument])?;
    Ok(())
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
