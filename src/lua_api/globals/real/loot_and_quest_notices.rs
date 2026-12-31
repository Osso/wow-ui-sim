//! Old globals of the modern clients around loot, quests and item targets. VERIFIED (clean-room 541)
//! unless noted. See `docs/specs/shared-classic-globals.md`.

use super::stdlib_arguments::coerce_number;
use crate::c_api::global_val;
use crate::c_api::item_spell::coin_text;
use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::globals::channel_verbs::publish_chat_list_message;
use crate::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;
use crate::lua_api::methods::{borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "DoMasterLootRoll", do_master_loot_roll)?;
    LuaApiMut::register_function(lua, "LootMoneyNotify", loot_money_notify)?;
    LuaApiMut::register_function(lua, "PlayAutoAcceptQuestSound", play_auto_accept_sound)?;
    LuaApiMut::register_function(lua, "SpellTargetItem", spell_target_item)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetAutoAcceptQuestSound", supply_quest_sound)
}

fn usage_integer(state: &LuaState, usage: &str) -> LuaResult<i32> {
    let number = coerce_number(state, stack_val(state, 1)).ok_or_else(|| runtime_error(usage))?;
    truncated_integer(number)
}

/// The chat line of looted money. The line of a trial character at its money limit is not modeled.
fn loot_money_notify(state: &mut LuaState) -> LuaResult<u32> {
    let amount = usage_integer(state, "Usage: LootMoneyNotify(money, soleLooter)")?;
    if amount == 0 && cfg!(feature = "client-wowforever") {
        return Ok(0);
    }
    let alone = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let key = if alone {
        "YOU_LOOT_MONEY"
    } else {
        "LOOT_MONEY_SPLIT"
    };
    // INFERRED: a negative amount has no coins.
    let coins = coin_text(state, u64::try_from(amount).unwrap_or(0), ", ");
    let format = global_val(state, key);
    let format = val_to_string(state, format).unwrap_or_default();
    let line = create_string(state, &format.replacen("%s", &coins, 1));
    publish_chat_list_message(state, "CHAT_MSG_MONEY", line, 0, "")?;
    Ok(0)
}

/// The sound belongs to the quest, and the client plays it once.
fn play_auto_accept_sound(state: &mut LuaState) -> LuaResult<u32> {
    let kit = borrow_state_mut(state)?.auto_accept_quest_sound.take();
    match kit {
        Some(kit) => crate::c_api::c_sound::request_sound_kit(state, kit),
        None => Ok(0),
    }
}

/// `A_Admin.SetAutoAcceptQuestSound(soundKitID)`: the sound of the quest that was accepted.
fn supply_quest_sound(state: &mut LuaState) -> LuaResult<u32> {
    let kit = Option::<u32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.auto_accept_quest_sound = kit;
    Ok(0)
}

/// The request needs a slot that the player distributes as the master looter. The modern clients
/// have no such slot here (see `group_loot::is_master_loot`), so only the argument is checked.
fn do_master_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: DoMasterLootRoll(slot)")?;
    Ok(0)
}

/// Without a spell that waits for its target, the client does not look at the argument.
/// The simulator has no spell that waits for an item, so the waiting spell keeps waiting.
fn spell_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let names_item = matches!(stack_val(state, 1), Val::Num(_) | Val::Str(_));
    if waiting_spell(state)?.is_some() && !names_item {
        let usage = r#"Usage: SpellTargetItem(itemID|"name"|"itemlink")"#;
        return Err(runtime_error(usage));
    }
    Ok(0)
}
