//! EditBox XML attributes applied base-to-derived before lifecycle scripts.

use crate::lua_api::SimState;
use crate::widget::{Frame, WidgetType};
use crate::xml::FrameXml;
use std::cell::RefCell;
use std::rc::Rc;

pub fn apply_xml_editbox_attributes(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let chain = crate::xml::get_template_chain(inherits);
    let mut sim = state.borrow_mut();
    let Some(widget) = sim.widgets.get_mut_visual(frame_id) else {
        return;
    };
    for entry in chain.iter() {
        apply_declared_editbox_attributes(widget, &entry.frame);
    }
    apply_declared_editbox_attributes(widget, frame);
}

fn apply_declared_editbox_attributes(widget: &mut Frame, frame: &FrameXml) {
    if let Some(value) = frame.letters {
        widget.editbox_max_letters = value;
    }
    if let Some(value) = frame.bytes {
        widget.editbox_max_bytes = value;
    }
    if widget.widget_type == WidgetType::EditBox
        && let Some(reference) = &frame.secure_reference_key
    {
        widget.editbox_secure_reference_key = Some(reference.clone());
    }
    if widget.widget_type == WidgetType::EditBox
        && let Some(value) = frame.multi_line
    {
        widget.editbox_multi_line = value;
    }
    if widget.widget_type == WidgetType::EditBox {
        apply_security_disable_attributes(widget, frame);
        apply_password_attribute(widget, frame);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        apply_wrath_editbox_attributes(widget, frame);
    }
}

/// A true value sets the flag; false neither sets nor clears it (VERIFIED for
/// `securityDisableSetText`, clean-room 266; INFERRED for `securityDisablePaste`).
fn apply_security_disable_attributes(widget: &mut Frame, frame: &FrameXml) {
    widget.editbox_security_disable_set_text |= frame.security_disable_set_text == Some(true);
    widget.editbox_security_disable_paste |= frame.security_disable_paste == Some(true);
}

/// The flag that `SetPassword` sets (VERIFIED on Retail, Forever and Mists, answer 620).
fn apply_password_attribute(widget: &mut Frame, frame: &FrameXml) {
    if let Some(value) = frame.password.as_deref() {
        widget.editbox_password = value == "1";
    }
}

fn apply_wrath_editbox_attributes(widget: &mut Frame, frame: &FrameXml) {
    if widget.widget_type != WidgetType::EditBox {
        return;
    }
    if let Some(value) = frame.history_lines {
        widget.resize_wrath_history(value.max(0) as usize);
    }
    if let Some(value) = frame.ignore_arrows {
        widget.editbox_alt_arrow_key_mode = value;
    }
}
