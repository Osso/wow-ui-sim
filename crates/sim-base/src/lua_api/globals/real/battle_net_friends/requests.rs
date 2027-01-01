use crate::lua_api::state::SimState;

/// Records one outgoing request for each recipient.
pub fn record_invite(sim: &mut SimState, recipient: &str, message: String) {
    let recipient = recipient.trim();
    let sent = sim
        .bnet_outgoing_friend_requests
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case(recipient));
    if !recipient.is_empty() && !sent {
        sim.bnet_outgoing_friend_requests
            .push((recipient.to_string(), message));
    }
}
