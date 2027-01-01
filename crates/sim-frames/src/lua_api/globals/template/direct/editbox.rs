//! EditBox XML attributes applied base-to-derived before lifecycle scripts.

use crate::client_profile::{ACTIVE, ClientProfile};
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
    let is_edit_box = widget.widget_type == WidgetType::EditBox;
    let inherited = chain.iter().rev().map(|entry| &entry.frame);
    let declared = std::iter::once(frame).chain(inherited);
    let reference = declared
        .filter(|_| is_edit_box)
        .find_map(|frame| frame.secure_reference_key.as_deref());
    if let Some(reference) = reference {
        sim.secure_references.store(reference, frame_id);
    }
}

fn apply_declared_editbox_attributes(widget: &mut Frame, frame: &FrameXml) {
    if let Some(value) = frame.letters {
        widget.editbox_max_letters = value;
    }
    if let Some(value) = frame.bytes {
        widget.editbox_max_bytes = value;
    }
    if widget.widget_type != WidgetType::EditBox {
        return;
    }
    if let Some(value) = frame.multi_line {
        widget.editbox_multi_line = value;
    }
    apply_security_disable_attributes(widget, frame);
    apply_text_filter_attributes(widget, frame);
    // The flag that `SetPassword` sets (VERIFIED on Retail, Forever and Mists, answer 620).
    if let Some(value) = frame.password.as_deref() {
        widget.editbox_password = value == "1";
    }
    // Only a positive value changes the capacity (answer 623). On Wrath the others clear it.
    if let Some(value) = frame.history_lines
        && (value > 0 || ACTIVE == ClientProfile::Wrath)
    {
        widget.resize_editbox_history(value.max(0) as usize);
    }
    if let Some(value) = frame.ignore_arrows {
        widget.editbox_alt_arrow_key_mode = value;
    }
}

/// As `SetNumeric`, `SetAlphabeticOnly`, `SetCountInvisibleLetters` and `SetVisibleTextByteLimit`.
fn apply_text_filter_attributes(widget: &mut Frame, frame: &FrameXml) {
    if let Some(value) = frame.numeric {
        widget.editbox_numeric = value;
    }
    if let Some(value) = frame.alphabetic_only {
        widget.editbox_alphabetic_only = value;
    }
    if let Some(value) = frame.count_invisible_letters {
        widget.editbox_count_invisible_letters = value;
    }
    if let Some(value) = frame.visible_bytes {
        widget.editbox_visible_text_byte_limit = value;
    }
    if let Some(value) = frame.invisible_bytes {
        widget.editbox_invisible_text_byte_limit = value;
    }
}

/// A true value sets the flag; false neither sets nor clears it (VERIFIED for
/// `securityDisableSetText`, clean-room 266; INFERRED for `securityDisablePaste`).
fn apply_security_disable_attributes(widget: &mut Frame, frame: &FrameXml) {
    widget.editbox_security_disable_set_text |= frame.security_disable_set_text == Some(true);
    widget.editbox_security_disable_paste |= frame.security_disable_paste == Some(true);
}
