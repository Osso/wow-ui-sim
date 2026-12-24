//! The channel settings change the joined-channel model, not UI rows.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // ChatInfoDocumentation.lua: Forever 70707 :579, Mists, Era and Anniversary :417.
    table_set_rust_fn_static(state, ns, "SwapChatChannelsByChannelIndex", swap_channels)
}

fn swap_channels(state: &mut LuaState) -> LuaResult<u32> {
    let first = u32::from_stack(state, 1)?;
    let second = u32::from_stack(state, 2)?;
    if swap_joined_channels(&mut *borrow_state_mut(state)?, first, second) {
        fire_named_event_state(state, "CHANNEL_UI_UPDATE", &[]);
        fire_named_event_state(state, "UPDATE_CHAT_WINDOWS", &[]);
    }
    Ok(0)
}

fn swap_joined_channels(sim: &mut SimState, first: u32, second: u32) -> bool {
    let count = sim.chat_channels.len() as u32;
    if first == second || first == 0 || second == 0 || first > count || second > count {
        return false;
    }
    sim.chat_channels
        .swap((first - 1) as usize, (second - 1) as usize);
    swap_channel_colors(sim, first, second);
    true
}

fn swap_channel_colors(sim: &mut SimState, first: u32, second: u32) {
    let first_key = format!("CHANNEL{first}");
    let second_key = format!("CHANNEL{second}");
    let first_color = sim.chat_type_colors.remove(&first_key);
    let second_color = sim.chat_type_colors.remove(&second_key);
    if let Some(color) = first_color {
        sim.chat_type_colors.insert(second_key.clone(), color);
    }
    if let Some(color) = second_color {
        sim.chat_type_colors.insert(first_key.clone(), color);
    }
    swap_class_color_flags(sim, first_key, second_key);
}

fn swap_class_color_flags(sim: &mut SimState, first_key: String, second_key: String) {
    let flags = &mut sim.chat_type_class_colors;
    let first_flag = flags.remove(&first_key);
    let second_flag = flags.remove(&second_key);
    if first_flag {
        flags.insert(second_key);
    }
    if second_flag {
        flags.insert(first_key);
    }
}
