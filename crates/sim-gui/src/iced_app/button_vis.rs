//! Frame visibility resolution for rendering.
//!
//! The shown flag decides, also for the state textures of a button: the simulator sets it when
//! the state changes. Only the highlight has its own rule: regions of the HIGHLIGHT layer are
//! visible when the parent is hovered.

use rustc_hash::FxHashSet;

use wow_ui_sim::widget::{DrawLayer, WidgetRegistry, WidgetType, frame_is_button};

/// Decide whether a frame should be skipped during rendering.
///
/// Checks: subtree filter, zero alpha, the highlight rules and the shown flags.
pub fn should_skip_frame(
    f: &wow_ui_sim::widget::Frame,
    id: u64,
    eff_alpha: f32,
    visible_ids: &Option<FxHashSet<u64>>,
    registry: &WidgetRegistry,
    hovered_frame: Option<u64>,
) -> bool {
    if let Some(ids) = visible_ids {
        if !ids.contains(&id) {
            return true;
        }
    }
    if eff_alpha <= 0.0 {
        return true;
    }
    if parent_draw_layer_is_disabled(f, registry) {
        return true;
    }
    if highlight_is_off(f, registry, hovered_frame) {
        return true;
    }
    !registry.is_ancestor_visible(id)
}

/// The highlight texture of a button is drawn here only while the highlight is locked: the hover
/// pass `append_hover_highlight` controls its timing and blend mode, and two passes would add it
/// twice. Other regions of the HIGHLIGHT layer need the mouse on their enabled parent.
fn highlight_is_off(
    f: &wow_ui_sim::widget::Frame,
    registry: &WidgetRegistry,
    hovered_frame: Option<u64>,
) -> bool {
    let parent = f.parent_id.and_then(|id| registry.get(id));
    let button = parent.filter(|parent| frame_is_button(parent));
    if let Some(button) = button
        && registry.button_slot(button.id, "HighlightTexture") == Some(f.id)
    {
        return !button.highlight_locked || !button.is_enabled();
    }
    let hovered = parent.is_some_and(|parent| hovered_frame == Some(parent.id));
    f.draw_layer == DrawLayer::Highlight
        && (!hovered || button.is_some_and(|button| !button.is_enabled()))
}

fn parent_draw_layer_is_disabled(f: &wow_ui_sim::widget::Frame, registry: &WidgetRegistry) -> bool {
    if !matches!(
        f.widget_type,
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line
    ) {
        return false;
    }
    let Some(parent_id) = f.parent_id else {
        return false;
    };
    let Some(parent) = registry.get(parent_id) else {
        return false;
    };
    !parent.is_draw_layer_enabled(f.draw_layer)
}

pub(super) fn should_append_hover_highlight(
    registry: &WidgetRegistry,
    button: &wow_ui_sim::widget::Frame,
) -> bool {
    !button.highlight_locked && button.is_enabled() && registry.is_ancestor_visible(button.id)
}

#[cfg(test)]
mod tests {
    use super::should_skip_frame;
    use wow_ui_sim::widget::{AttributeValue, DrawLayer, Frame, WidgetRegistry, WidgetType};

    #[test]
    fn disabled_parent_draw_layer_hides_child_region() {
        let mut registry = WidgetRegistry::new();

        let mut parent = Frame::new(WidgetType::Frame, Some("Parent".to_string()), None);
        parent.set_draw_layer_enabled(DrawLayer::Border, false);
        let parent_id = parent.id;
        registry.register(parent);

        let mut child = Frame::new(
            WidgetType::Texture,
            Some("Child".to_string()),
            Some(parent_id),
        );
        child.draw_layer = DrawLayer::Border;
        let child_id = child.id;
        registry.register(child);
        registry.add_child(parent_id, child_id);

        let child = registry.get(child_id).unwrap();
        let skipped = should_skip_frame(child, child_id, 1.0, &None, &registry, None);
        assert!(
            skipped,
            "child region should be skipped when its parent draw layer is disabled",
        );
    }

    #[test]
    fn disabled_button_suppresses_hover_draw_layer_child() {
        let mut registry = WidgetRegistry::new();

        let mut parent = Frame::new(WidgetType::Button, Some("Parent".to_string()), None);
        parent
            .attributes
            .insert("__enabled".to_string(), AttributeValue::Boolean(false));
        let parent_id = parent.id;
        registry.register(parent);

        let mut child = Frame::new(
            WidgetType::Texture,
            Some("HighlightChild".to_string()),
            Some(parent_id),
        );
        child.draw_layer = DrawLayer::Highlight;
        let child_id = child.id;
        registry.register(child);
        registry.add_child(parent_id, child_id);

        let child = registry.get(child_id).unwrap();
        let skipped = should_skip_frame(child, child_id, 1.0, &None, &registry, Some(parent_id));
        assert!(
            skipped,
            "disabled button should not render HIGHLIGHT draw-layer children on hover",
        );
    }

    #[test]
    fn hidden_button_suppresses_state_texture_child() {
        let mut registry = WidgetRegistry::new();

        let mut parent = Frame::new(WidgetType::Button, Some("Parent".to_string()), None);
        parent.visible = false;
        let parent_id = parent.id;
        registry.register(parent);

        let child = Frame::new(
            WidgetType::Texture,
            Some("NormalTexture".to_string()),
            Some(parent_id),
        );
        let child_id = child.id;
        registry.register(child);
        registry.add_child(parent_id, child_id);
        registry
            .get_mut(parent_id)
            .unwrap()
            .children_keys
            .insert("NormalTexture".to_string(), child_id);

        let child = registry.get(child_id).unwrap();
        let skipped = should_skip_frame(child, child_id, 1.0, &None, &registry, None);
        assert!(
            skipped,
            "state texture child should stay hidden when its button parent is hidden",
        );
    }
}
