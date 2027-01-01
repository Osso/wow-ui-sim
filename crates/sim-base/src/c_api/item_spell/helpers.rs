use crate::lua_api::SimState;

/// The running cooldown of the item, or zeros.
pub fn item_cooldown_pair(sim: &SimState, item_id: Option<u32>) -> (f64, f64) {
    item_id
        .and_then(|id| super::item_cast::running_item_cooldown(sim, id))
        .unwrap_or_default()
}

pub fn unit_is_reachable(state: &SimState, unit: &str) -> bool {
    use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
    match canonical_unit(state, unit) {
        "" => false,
        "player" | "pet" | "vehicle" => true,
        "target" => state.current_target.is_some(),
        "focus" => state.current_focus.is_some(),
        other => active_group_member_index(state, other).is_some(),
    }
}
