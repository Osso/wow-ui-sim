//! Which frame runs the hyperlink scripts for a link in the text of a frame.

use super::WidgetRegistry;

/// The frame that runs the hyperlink scripts for the text of frame `id`: a
/// frame that propagates hands the link to the receiver of its parent, also
/// when its own links are enabled; any other frame takes it if its own links
/// are enabled. VERIFIED Retail and Mists (clean-room answer 199d).
pub fn hyperlink_receiver(widgets: &WidgetRegistry, id: u64) -> Option<u64> {
    let frame = widgets.get(id)?;
    if frame.propagate_hyperlinks_to_parent {
        return hyperlink_receiver(widgets, frame.parent_id?);
    }
    frame.hyperlinks_enabled.then_some(id)
}

#[cfg(test)]
mod tests {
    use super::hyperlink_receiver;
    use crate::widget::{Frame, WidgetRegistry, WidgetType};

    /// A frame with its `(enabled, propagates)` flags.
    fn add(widgets: &mut WidgetRegistry, parent: Option<u64>, flags: (bool, bool)) -> u64 {
        let mut frame = Frame::new(WidgetType::Frame, None, parent);
        (
            frame.hyperlinks_enabled,
            frame.propagate_hyperlinks_to_parent,
        ) = flags;
        let id = frame.id;
        widgets.register(frame);
        id
    }

    #[test]
    fn a_propagating_frame_redirects_to_the_receiver_of_its_parent() {
        let mut widgets = WidgetRegistry::new();
        let chat = add(&mut widgets, None, (true, false));
        let container = add(&mut widgets, Some(chat), (false, true));
        let inner = add(&mut widgets, Some(container), (true, true));
        assert_eq!(hyperlink_receiver(&widgets, chat), Some(chat));
        assert_eq!(hyperlink_receiver(&widgets, container), Some(chat));
        assert_eq!(hyperlink_receiver(&widgets, inner), Some(chat));
    }

    #[test]
    fn a_failed_redirect_does_not_fall_back_to_the_frame_itself() {
        let mut widgets = WidgetRegistry::new();
        let off = add(&mut widgets, None, (false, false));
        let child = add(&mut widgets, Some(off), (true, true));
        let orphan = add(&mut widgets, None, (true, true));
        let own = add(&mut widgets, Some(off), (true, false));
        assert_eq!(hyperlink_receiver(&widgets, off), None);
        assert_eq!(hyperlink_receiver(&widgets, child), None);
        assert_eq!(hyperlink_receiver(&widgets, orphan), None);
        assert_eq!(hyperlink_receiver(&widgets, own), Some(own));
    }
}
