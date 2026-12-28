use wow_ui_sim::lua_api::SimState;
use wow_ui_sim::widget::WidgetRegistry;

/// The regions of a test after one layout pass. Draw and mouse use only what a
/// layout stored.
pub(super) fn laid_out(registry: WidgetRegistry) -> WidgetRegistry {
    let mut state = SimState::default();
    state.widgets = registry;
    let ids: Vec<u64> = state.widgets.iter_ids().collect();
    for id in ids {
        state.widgets.mark_rect_dirty(id);
    }
    state.ensure_layout_rects();
    std::mem::take(&mut state.widgets)
}
