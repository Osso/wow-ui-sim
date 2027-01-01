#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::stack_val;
#[cfg(any(feature = "retail-12-0-5", not(feature = "client-wrath")))]
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use std::time::Instant;

const PET_ACTION_SPELL_OFFSET: u32 = 1_000_000;

pub fn ensure_namespace_table(state: &mut LuaState, namespace: &'static str) -> GcRef<Table> {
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
pub fn pickup_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    crate::lua_api::globals::real::cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    Ok(0)
}

/// `PickupTalent(talentId)` — cursor = Talent (pvp=false).
pub fn pickup_talent(state: &mut LuaState) -> LuaResult<u32> {
    pickup_talent_with_pvp_flag(state, false)
}

/// `PickupPvpTalent(talentId)` — cursor = Talent (pvp=true).
pub fn pickup_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn pickup_pet_action(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn pickup_macro(state: &mut LuaState) -> LuaResult<u32> {
    let Some(macro_index) = stack_u32(state, 1) else {
        return Ok(0);
    };
    crate::lua_api::globals::real::cursor_model::place(state, CursorInfo::Macro { macro_index })?;
    Ok(0)
}

/// `StopMacro()` — clear the active record. The macro ends before its next line, not in the
/// line that runs now (clean room answer 113: VERIFIED on Mists and Retail).
pub fn stop_macro(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.macro_run.active = false;
    sim.macro_run.macro_id = None;
    sim.macro_run.button = None;
    Ok(0)
}

/// `GetRunningMacro()`: the index of the macro that runs, or nil (clean-room answer 651j; INFERRED on
/// the Classic clients).
pub fn running_macro(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.macro_run.macro_id;
    state.push(id.map_or(Val::Nil, |id| Val::Num(id.into())));
    Ok(1)
}

/// `GetRunningMacroButton()`: the mouse button of the macro that runs, or nil.
pub fn running_macro_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = borrow_state(state)?.macro_run.button.clone();
    let value = button.map_or(Val::Nil, |button| create_string(state, &button));
    state.push(value);
    Ok(1)
}

/// `C_Macro.RunMacroText(text [, button])` — execute the supported secure macro
/// slash commands through the same globals SecureTemplates would have called.
#[cfg(feature = "retail-12-0-7")]
pub fn read_authenticated_macro_text(state: &LuaState) -> LuaResult<(String, Option<String>)> {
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

/// A macro that starts after `StopMacro` in a line keeps the limit of the outermost macro.
pub fn macro_deadline(state: &LuaState) -> LuaResult<Instant> {
    let Some(deadline) = borrow_state(state)?.macro_run.deadline else {
        return Ok(Instant::now() + crate::lua_api::execution_budget::watchdog_timeout(state)?);
    };
    check_macro_deadline(deadline)?;
    Ok(deadline)
}

pub fn check_macro_deadline(deadline: Instant) -> LuaResult<()> {
    if Instant::now() >= deadline {
        return Err(rilua::runtime_error("script ran too long"));
    }
    Ok(())
}

/// Bounded numeric /tm dispatch; shares condition parsing and marker state.
#[cfg(feature = "retail-12-0-5")]
pub fn run_target_marker_command(state: &mut LuaState, argument: &str) -> LuaResult<()> {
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
pub fn split_macro_command(line: &str) -> Option<(String, &str)> {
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
pub fn call_named_global(state: &mut LuaState, name: &str, argument: &str) -> LuaResult<()> {
    let function = LuaApiMut::get_global_val(state, name);
    if !matches!(function, Val::Function(_)) {
        return Ok(());
    }
    let argument = create_string(state, argument);
    call_function_state(state, function, &[argument])?;
    Ok(())
}
