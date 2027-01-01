//! Original Wrath available-gossip projection and shared index selection.

use crate::c_api::c_gossip_dialog::submit_selection;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::sim_substates::GossipOption;
use crate::lua_bridge::FromStack;
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

pub(super) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.register_function("GetGossipAvailableQuests", get_available_quests)?;
    lua.register_function("GetGossipText", get_text)?;
    lua.register_function("CloseGossip", close_gossip)?;
    lua.register_function("GetGossipActiveQuests", get_active_quests)?;
    lua.register_function(
        "GetNumGossipAvailableQuests",
        super::legacy_globals::get_num_available_quests,
    )?;
    lua.register_function(
        "GetNumGossipActiveQuests",
        super::legacy_globals::get_num_active_quests,
    )?;
    lua.register_function("GetNumGossipOptions", get_num_options)?;
    lua.register_function("GetGossipOptions", get_options)?;
    lua.register_function("SelectGossipOption", select_option)?;
    lua.register_function("ForceGossip", force_gossip)?;
    lua.register_function(
        "SelectGossipAvailableQuest",
        super::legacy_globals::select_available_quest,
    )?;
    Ok(())
}

fn close_gossip(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.gossip.active = false;
        sim.end_gossip_npc();
        sim.gossip.options.clear();
        sim.gossip.active_quests.clear();
        sim.gossip.available_quests.clear();
        sim.gossip.num_options = 0;
        sim.gossip.num_active_quests = 0;
        sim.gossip.num_available_quests = 0;
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, "GOSSIP_CLOSED", &[])?;
    Ok(0)
}

fn get_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = borrow_state(state)?.gossip.text.clone();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

fn get_active_quests(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.gossip.active_quests.clone();
    let result_count = rows.len() * 4;
    for row in rows {
        let title = create_string(state, &row.title);
        state.push(title);
        state.push(Val::Num(row.quest_level as f64));
        state.push(if row.is_trivial {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
        state.push(if row.is_complete == Some(true) {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
    }
    Ok(result_count as u32)
}

fn get_num_options(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.gossip.options.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_available_quests(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.gossip.available_quests.clone();
    let result_count = rows.len() * 5;
    for row in rows {
        let title = create_string(state, &row.title);
        state.push(title);
        state.push(Val::Num(row.quest_level as f64));
        state.push(if row.is_trivial {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
        // No supplied isDaily field: frequency classification is outside this slice.
        state.push(Val::Nil);
        state.push(if row.repeatable == Some(true) {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
    }
    Ok(result_count as u32)
}

/// Gossip icon file IDs of `Interface\\GossipFrame\\<type>GossipIcon` in the community listfile.
fn option_type(icon: u32) -> &'static str {
    match icon {
        132050 => "banker",
        132051 => "battlemaster",
        132052 => "binder",
        132054 => "healer",
        132055 => "petition",
        132056 => "tabard",
        132057 => "taxi",
        132058 => "trainer",
        132059 => "unlearn",
        132060 => "vendor",
        _ => "gossip",
    }
}

/// name, type for each option.
fn get_options(state: &mut LuaState) -> LuaResult<u32> {
    let options = borrow_state(state)?.gossip.options.clone();
    for option in &options {
        let name = create_string(state, &option.name);
        state.push(name);
        let kind = create_string(state, option_type(option.icon));
        state.push(kind);
    }
    Ok(options.len() as u32 * 2)
}

fn option_at(state: &LuaState, position: u32) -> LuaResult<Option<GossipOption>> {
    let index = (position as usize).wrapping_sub(1);
    Ok(borrow_state(state)?.gossip.options.get(index).cloned())
}

/// Wrath selects by list position, and `GOSSIP_CONFIRM` gives that position back.
fn select_option(state: &mut LuaState) -> LuaResult<u32> {
    let position = u32::from_stack(state, 1)?;
    let text = Option::<String>::from_stack(state, 2)?;
    let confirmed = Option::<bool>::from_stack(state, 3)?;
    let Some(option) = option_at(state, position)? else {
        return Ok(0);
    };
    let key: fn(&GossipOption) -> u32 = |option| option.order_index;
    let prompt = submit_selection(state, option.order_index, key, text, confirmed)?;
    if let Some((_, prompt)) = prompt {
        let text = create_string(state, &prompt.text);
        let args = [
            Val::Num(f64::from(position)),
            text,
            Val::Num(f64::from(prompt.cost)),
        ];
        dispatch_event_now(state, "GOSSIP_CONFIRM", &args)?;
    }
    Ok(0)
}

/// 1 when the dialog must show even with one option.
fn force_gossip(state: &mut LuaState) -> LuaResult<u32> {
    let force = borrow_state(state)?.gossip.presentation.force;
    state.push(if force { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}
