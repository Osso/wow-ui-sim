//! `C_ChatInfo.ResetDefaultZoneChannels`. Only Retail, PTR and Forever declare it.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{ChatWindow, SimState};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Forever 70707 ChatInfoDocumentation.lua:512.
    table_set_rust_fn_static(state, ns, "ResetDefaultZoneChannels", reset_zone_channels)
}

// INFERRED: the available zone memberships are scenario-supplied. Reset their
// window routing to General without synthesizing regional memberships or
// discarding the player's custom joined channels.
fn reset_zone_channels(state: &mut LuaState) -> LuaResult<u32> {
    restore_zone_routing(&mut *borrow_state_mut(state)?);
    fire_named_event_state(state, "UPDATE_CHAT_WINDOWS", &[]);
    fire_named_event_state(state, "CHANNEL_UI_UPDATE", &[]);
    Ok(0)
}

fn restore_zone_routing(sim: &mut SimState) {
    let zone_names: Vec<_> = sim
        .chat_channels
        .iter()
        .filter(|channel| is_zone(&channel.name))
        .map(|channel| channel.name.clone())
        .collect();
    for window in sim.chat_windows.values_mut() {
        window.channels.retain(|name| !is_zone(name));
        window.channel_names.retain(|name| !is_zone(name));
    }
    let general = sim
        .chat_windows
        .entry(1)
        .or_insert_with(|| ChatWindow::for_index(1));
    general.channel_names.extend(zone_names.iter().cloned());
    general.channels.extend(zone_names);
}

fn is_zone(name: &str) -> bool {
    crate::lua_api::globals::channel_verbs::zone_channel_id(name, 1) != 0.0
}
