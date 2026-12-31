//! MessageFrame XML lifetime, fading and insertion attributes, applied base-to-derived.

use crate::lua_api::SimState;
use crate::lua_api::message_frame::MessageFrameData;
use crate::widget::WidgetType;
use crate::xml::FrameXml;
use std::cell::RefCell;
use std::rc::Rc;

pub fn apply_xml_message_frame_attributes(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut sim = state.borrow_mut();
    let widget = sim.widgets.get(frame_id);
    if !widget.is_some_and(|widget| widget.widget_type == WidgetType::MessageFrame) {
        return;
    }
    let data = sim.message_frames.entry(frame_id).or_default();
    for entry in crate::xml::get_template_chain(inherits).iter() {
        apply_declared_attributes(data, &entry.frame);
    }
    apply_declared_attributes(data, frame);
}

fn apply_declared_attributes(data: &mut MessageFrameData, frame: &FrameXml) {
    if let Some(fades) = frame.fade {
        data.fading = fades;
    }
    if let Some(duration) = frame.display_duration {
        data.time_visible = duration;
    }
    if let Some(duration) = frame.fade_duration {
        data.fade_duration = duration;
    }
    if let Some(power) = frame.fade_power {
        data.fade_power = power;
    }
    if let Some(mode) = frame.insert_mode.as_deref() {
        data.insert_mode = mode.to_ascii_uppercase();
    }
}
