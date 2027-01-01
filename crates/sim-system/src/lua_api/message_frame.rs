pub(crate) use sim_base::lua_api::message_frame::uses_wrath_row_lifecycle;
pub fn update_wrath_message_frames(sim: &mut crate::lua_api::SimState, elapsed: f64) {
    for (&id, data) in &mut sim.message_frames {
        if sim.widgets.get(id).is_some_and(uses_wrath_row_lifecycle) {
            data.update_wrath_rows(elapsed);
            sim.widgets.mark_visual_dirty(id);
        }
    }
}
