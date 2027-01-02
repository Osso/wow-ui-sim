//! Explicit pending prompts only; lifecycle policy is inferred, not native-verified.
//! See docs/specs/spell-confirmation-prompts.md.

#[cfg(modern_retail_api)]
use crate::c_api::number_argument::truncated_integer;
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(modern_retail_api)]
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set_num;
use crate::lua_api::methods::table_set_static;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::spell_confirmation_prompts::SpellConfirmationPrompt;
use sim_base::lua_api::globals::real::spell_confirmation_prompts::require_number;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

/// Finite numeric identity without truncation; Lua equates signed zero.
fn spell_key(spell_id: f64) -> u64 {
    if spell_id == 0.0 {
        0
    } else {
        spell_id.to_bits()
    }
}

pub(crate) fn queue_prompt(state: &mut LuaState) -> LuaResult<u32> {
    let prompt = SpellConfirmationPrompt::parse(state)?;
    let text = create_string(state, &prompt.text);
    let saved_top = state.top;
    state.push(text);
    let args = prompt.event_args(text);
    borrow_state_mut(state)?
        .pending_spell_confirmation_prompts
        .insert(spell_key(prompt.spell_id), prompt);
    let result = dispatch_event_now(state, "SPELL_CONFIRMATION_PROMPT", &args);
    state.top = saved_top;
    result?;
    Ok(0)
}

fn get_prompts(state: &mut LuaState) -> LuaResult<u32> {
    let prompts: Vec<_> = borrow_state(state)?
        .pending_spell_confirmation_prompts
        .values()
        .cloned()
        .collect();
    let sequence = create_table(state);
    state.push(sequence);
    let Val::Table(sequence_ref) = sequence else {
        unreachable!()
    };
    for (index, prompt) in prompts.iter().enumerate() {
        let row = push_prompt_snapshot(state, prompt);
        table_set_num(state, sequence_ref, (index + 1) as f64, row);
        state.top -= 1;
    }
    Ok(1)
}

fn push_prompt_snapshot(state: &mut LuaState, prompt: &SpellConfirmationPrompt) -> Val {
    let row = create_table(state);
    state.push(row);
    for (field, number) in prompt.numeric_fields() {
        table_set_static(state, row, field, Val::Num(number));
    }
    let text = create_string(state, &prompt.text);
    table_set_static(state, row, "text", text);
    row
}

fn remove_prompt(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = require_number(stack_val(state, 1), "spellID")?;
    borrow_state_mut(state)?
        .pending_spell_confirmation_prompts
        .remove(&spell_key(spell_id));
    Ok(0)
}

/// The argument and the two values are VERIFIED on Retail and Forever (answer 543): they come from the
/// spell effects of the client data, not from an open prompt. We do not have those effects, so the
/// host supplies the pair. INFERRED: another spell gives no value.
#[cfg(modern_retail_api)]
fn journal_info(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let number = coerce_number(state, value).ok_or_else(|| {
        plain_usage_error(state, "Usage: GetJournalInfoForSpellConfirmation(spellID)")
    })?;
    let spell_id = truncated_integer(number)?;
    let row = borrow_state(state)?
        .spell_journal_info
        .get(&spell_id)
        .copied();
    let Some((instance_id, encounter_id)) = row else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(instance_id)));
    state.push(Val::Num(f64::from(encounter_id)));
    Ok(2)
}

/// `A_Admin.SetSpellJournalInfo(spellID, instanceID, encounterID)`.
#[cfg(modern_retail_api)]
fn supply_journal_info(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    let pair = (i32::from_stack(state, 2)?, i32::from_stack(state, 3)?);
    borrow_state_mut(state)?
        .spell_journal_info
        .insert(spell_id, pair);
    Ok(0)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(modern_retail_api)]
    let builder = builder.set_function("SetSpellJournalInfo", supply_journal_info)?;
    builder.set_function("QueueSpellConfirmationPrompt", queue_prompt)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(lua, "GetJournalInfoForSpellConfirmation", journal_info)?;
    LuaApiMut::register_function(lua, "GetSpellConfirmationPromptsInfo", get_prompts)?;
    LuaApiMut::register_function(lua, "AcceptSpellConfirmationPrompt", remove_prompt)?;
    LuaApiMut::register_function(lua, "DeclineSpellConfirmationPrompt", remove_prompt)
}
