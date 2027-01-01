//! Host roster slots and the R45 selection/candidate distinction.

use crate::lua_api::SimState;
pub use sim_base::c_api::c_login::character_roster::CharacterRecord;
pub use sim_base::c_api::c_login::character_roster::CharacterSlot;
pub(crate) use sim_base::c_api::c_login::character_roster::edit_roster;
pub(crate) use sim_base::c_api::c_login::character_roster::slots_for_sim;

/// Characters on the realm; holes in the roster do not count.
pub(crate) fn character_count(sim: &SimState) -> usize {
    slots_for_sim(sim)
        .iter()
        .filter(|slot| !slot.character_id.is_empty())
        .count()
}

/// R45 clamp/search rule. The host input/output are zero-based; neither is a
/// native saved setting or the selected character. Unset host input starts at
/// slot zero, without claiming a native initial candidate value.
pub fn resolve_saved_candidate(slots: &[CharacterSlot], saved: Option<i64>) -> Option<usize> {
    if slots.is_empty() {
        return None;
    }
    let start = saved
        .and_then(|index| usize::try_from(index).ok())
        .filter(|index| *index < slots.len())
        .unwrap_or(0);
    (start..slots.len())
        .chain(0..start)
        .find(|index| slots[*index].resolved_record().is_some())
        .or(Some(0))
}

/// The boost tutorial shows its control popup to an account with few characters at `limit`
/// (clean room answer 345, part 7a). Before the first character list: false (INFERRED).
pub(crate) fn needs_control_popup(sim: &SimState, limit: i32) -> bool {
    let login = &sim.glue_login;
    let list_arrived = if login.submitted {
        login.connected_to_wow && login.pending_step == 0
    } else {
        sim.screen_kind != crate::screen::ScreenKind::Login
    };
    let slots = slots_for_sim(sim);
    let levels = || {
        let records = slots.iter().filter_map(CharacterSlot::resolved_record);
        records.map(|record| record.account.character_level)
    };
    list_arrived
        && levels().all(|level| level <= limit)
        && levels().filter(|level| *level == limit).count() < 2
}
