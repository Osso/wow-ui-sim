/// Sleep for the given number of milliseconds (if specified).
pub fn apply_delay(delay: Option<u64>) {
    if let Some(ms) = delay {
        crate::logging::eprintln_elapsed(&format!("[delay] sleeping {ms}ms"));
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

pub fn frame_sleep(
    remaining: std::time::Duration,
    tick: std::time::Duration,
    spent: std::time::Duration,
) -> std::time::Duration {
    remaining.min(tick.saturating_sub(spent))
}

pub fn resize_party_state(state: &mut crate::lua_api::SimState, size: usize) {
    let clamped_size = size.min(4);
    let defaults = crate::lua_api::game_data::default_party(state.player.level);
    while state.party_members.len() < clamped_size {
        let next_idx = state.party_members.len();
        let Some(member) = defaults.get(next_idx).cloned() else {
            break;
        };
        state.party_members.push(member);
    }
    crate::lua_api::globals::targeting_verbs::keep_selected_members(state);
    state.party_members.truncate(clamped_size);
    state.party_group_active = !state.party_members.is_empty();
    state.party_leader_index = None;
}
