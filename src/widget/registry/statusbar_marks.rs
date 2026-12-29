//! StatusBars that must place their fill again. Setters only mark; the frame update of a
//! visible bar places the fill.

use super::WidgetRegistry;
use crate::widget::WidgetType;

impl WidgetRegistry {
    pub(crate) fn mark_statusbar_fill(&mut self, id: u64) {
        if self
            .get(id)
            .is_some_and(|frame| frame.widget_type == WidgetType::StatusBar)
        {
            self.marked_statusbars.insert(id);
        }
    }

    /// Mark the bar that `texture` fills, if it fills one.
    pub(crate) fn mark_statusbar_of_fill(&mut self, texture: u64) {
        let bar = self.get(texture).and_then(|frame| frame.parent_id);
        if let Some(bar) = bar
            && self
                .get(bar)
                .is_some_and(|frame| frame.statusbar_bar_id == Some(texture))
        {
            self.mark_statusbar_fill(bar);
        }
    }

    /// Take the marks of the visible bars, in id order. A hidden bar keeps its mark.
    pub(crate) fn take_visible_marked_statusbars(&mut self) -> Vec<u64> {
        if self.marked_statusbars.is_empty() {
            return Vec::new();
        }
        let mut marked = std::mem::take(&mut self.marked_statusbars);
        marked.retain(|id| self.get(*id).is_some());
        let mut visible: Vec<u64> = marked
            .iter()
            .copied()
            .filter(|id| self.is_ancestor_visible(*id))
            .collect();
        for id in &visible {
            marked.remove(id);
        }
        self.marked_statusbars = marked;
        visible.sort_unstable();
        visible
    }
}
