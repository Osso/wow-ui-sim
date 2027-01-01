//! R88h165 §6: VERIFIED Retail 70688 window routing. Colors: `chat_colors`.

use crate::lua_api::SimState;
pub(super) use sim_base::lua_api::globals::chat_window_verbs::layout::retail_defaults::default_message_groups;

pub(super) fn restore_routing(sim: &mut SimState) {
    for (&index, window) in &mut sim.chat_windows {
        window.messages = default_message_groups(index);
    }
}
