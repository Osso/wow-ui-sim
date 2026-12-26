//! Setters of the quest reward rows for the clients without Retail tooltip data.
//! Each reads the row that the quest getters of the same client read.

use super::content::{lua_number, replace_with_spell_then_show};
use super::merchant_loot::{position, row_argument, show_currency, show_item, show_row};
use crate::c_api::quest_objectives::required_item;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::{QuestLogEntry, QuestRewardCurrency, QuestRewardItem, SimState};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn};

/// The native messages of Mists 5.5.4 (clean room answer 195).
const INVALID_ITEM: &str = r#"Invalid quest item in SetQuestItem("type", index)"#;
const INVALID_LOG_ITEM: &str =
    r#"Invalid quest item in SetQuestLogItem("type", index [, questID])"#;

const ITEM_METHODS: &[(&str, RustFn)] = &[
    ("SetQuestItem", set_quest_item),
    ("SetQuestLogItem", set_quest_log_item),
];

/// Only the 3.3.5a quest frames call these.
const SPELL_METHODS: &[(&str, RustFn)] = &[
    ("SetQuestRewardSpell", set_quest_reward_spell),
    ("SetQuestLogRewardSpell", set_quest_log_reward_spell),
];

/// The 3.3.5a quest frames have no currency rewards.
const CURRENCY_METHODS: &[(&str, RustFn)] = &[
    ("SetQuestCurrency", set_quest_currency),
    ("SetQuestLogCurrency", set_quest_log_currency),
];

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in ITEM_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    let by_client = if ACTIVE == ClientProfile::Wrath {
        SPELL_METHODS
    } else {
        CURRENCY_METHODS
    };
    for (name, func) in by_client {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    // The vanilla clients load no watch frame with a quest item button.
    if !ACTIVE.is_vanilla_client() {
        let name = "SetQuestLogSpecialItem";
        table_set_rust_fn(state, metatable, name, set_quest_log_special_item)?;
    }
    Ok(())
}

/// The quest of the NPC dialog rows: the one that `GetQuestItemInfo` reads.
#[cfg(feature = "client-wrath")]
fn dialog_entry(sim: &SimState) -> Option<&QuestLogEntry> {
    crate::lua_api::globals::real::wrath_quest_dialog::current_entry(sim)
}

/// The quest of the NPC dialog rows: the one that `GetQuestItemInfo` reads.
#[cfg(not(feature = "client-wrath"))]
fn dialog_entry(sim: &SimState) -> Option<&QuestLogEntry> {
    log_entry(sim, None)
}

/// The quest of the quest log rows: `quest_id`, or the selected quest.
fn log_entry(sim: &SimState, quest_id: Option<i64>) -> Option<&QuestLogEntry> {
    let id = quest_id.or_else(|| sim.selected_quest_log_id.map(i64::from))?;
    sim.quest_log_entries
        .entries
        .iter()
        .find(|entry| i64::from(entry.quest_id) == id)
}

fn item_row<'a>(entry: &'a QuestLogEntry, kind: &str, index: i64) -> Option<&'a QuestRewardItem> {
    entry.reward_row(kind, usize::try_from(index).ok()?)
}

/// The item ID of an NPC dialog row, if the row exists. `"required"` rows are those of the open
/// progress dialog.
fn dialog_item_id(sim: &SimState, kind: &str, index: i64) -> Option<Option<u32>> {
    if kind == "required" {
        let index = usize::try_from(index).ok()?;
        return required_item(sim, index).map(|item| item.item_id);
    }
    let entry = dialog_entry(sim)?;
    item_row(entry, kind, index).map(|item| item.item_id)
}

fn currency_row<'a>(
    sim: &'a SimState,
    entry: &'a QuestLogEntry,
    kind: &str,
    index: i64,
) -> Option<&'a QuestRewardCurrency> {
    match kind {
        "reward" => entry.currency_rewards.get(position(index)?),
        "choice" => {
            let slot = u32::try_from(index).ok()?;
            let choices = &sim.quest_log_entries.currency_reward_choices;
            choices.get(&(entry.quest_id, slot))
        }
        _ => None,
    }
}

/// The `type, index` arguments after the tooltip.
fn reward_arguments(state: &LuaState) -> LuaResult<(String, i64)> {
    Ok((String::from_stack(state, 2)?, row_argument(state, 3)?))
}

/// The optional `questID` of the quest log setters.
fn quest_id_argument(state: &LuaState) -> Option<i64> {
    lua_number(state, stack_val(state, 4)).map(|number| number as i64)
}

/// `row` is the item ID of a reward row, if the row exists.
fn show_reward_item(
    state: &mut LuaState,
    row: Option<Option<u32>>,
    invalid: &str,
) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    match row {
        Some(Some(item_id)) => show_item(state, tooltip_id, item_id)?,
        // The simulator does not know the item of this row.
        Some(None) => {}
        // VERIFIED for Mists, INFERRED for Era and Anniversary; Wrath was not examined.
        None if ACTIVE.follows_mists_tooltip_rules() => {
            return Err(rilua::runtime_error(invalid));
        }
        None => {}
    }
    Ok(0)
}

fn set_quest_item(state: &mut LuaState) -> LuaResult<u32> {
    let (kind, index) = reward_arguments(state)?;
    let row = dialog_item_id(&*borrow_state(state)?, &kind, index);
    show_reward_item(state, row, INVALID_ITEM)
}

fn set_quest_log_item(state: &mut LuaState) -> LuaResult<u32> {
    let (kind, index) = reward_arguments(state)?;
    let quest_id = quest_id_argument(state);
    let row = log_entry(&*borrow_state(state)?, quest_id)
        .and_then(|entry| item_row(entry, &kind, index))
        .map(|item| item.item_id);
    show_reward_item(state, row, INVALID_LOG_ITEM)
}

/// Shows a currency reward. An unknown row keeps the old content.
fn show_reward_currency(state: &mut LuaState, row: Option<(i32, i32)>) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if let Some((currency_id, quantity)) = row {
        show_currency(state, tooltip_id, f64::from(currency_id), Some(quantity))?;
    }
    Ok(0)
}

fn set_quest_currency(state: &mut LuaState) -> LuaResult<u32> {
    let (kind, index) = reward_arguments(state)?;
    let row = {
        let sim = borrow_state(state)?;
        dialog_entry(&sim)
            .and_then(|entry| currency_row(&sim, entry, &kind, index))
            .map(|row| (row.currency_id, row.total_reward_amount))
    };
    show_reward_currency(state, row)
}

fn set_quest_log_currency(state: &mut LuaState) -> LuaResult<u32> {
    let (kind, index) = reward_arguments(state)?;
    let quest_id = quest_id_argument(state);
    let row = {
        let sim = borrow_state(state)?;
        log_entry(&sim, quest_id)
            .and_then(|entry| currency_row(&sim, entry, &kind, index))
            .map(|row| (row.currency_id, row.total_reward_amount))
    };
    show_reward_currency(state, row)
}

/// Shows the reward spell. A quest without one keeps the old content.
fn show_reward_spell(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if let Some(spell_id) = spell_id {
        replace_with_spell_then_show(state, tooltip_id, spell_id)?;
    }
    Ok(0)
}

fn reward_spell_id(entry: Option<&QuestLogEntry>) -> Option<u32> {
    Some(entry?.reward_spell.as_ref()?.spell_id)
}

fn set_quest_reward_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = reward_spell_id(dialog_entry(&*borrow_state(state)?));
    show_reward_spell(state, spell_id)
}

fn set_quest_log_reward_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = reward_spell_id(log_entry(&*borrow_state(state)?, None));
    show_reward_spell(state, spell_id)
}

/// `SetQuestLogSpecialItem(logIndex)`: the usable item of a watched quest.
fn set_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        let index = i32::try_from(row).ok()?;
        let inputs = &sim.quest_log_entries.quest_special_item_inputs;
        inputs.special_item_ids_by_log_index.get(&index).copied()
    })
}
