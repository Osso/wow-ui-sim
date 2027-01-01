//! Which scripts an object takes, and the errors for all other names
//! (clean-room answers 187, 251 and 254).

pub mod wrath;

use crate::client_profile::{ACTIVE, ClientProfile};
use sim_data_profile::native_widget::NativeWidget;

/// Whether the client has a script of this name for any object type.
pub(crate) fn client_has_script(name: &str) -> bool {
    if ACTIVE == ClientProfile::Wrath {
        return wrath::client_has_script(name);
    }
    NativeWidget::any_script(name).is_some()
}

/// Whether every frame takes this XML script, so that no frame needs the test
/// of [`accept_xml_script`]: each frame type inherits the scripts of `Frame`.
pub fn every_frame_accepts_xml_script(name: &str) -> bool {
    if ACTIVE == ClientProfile::Wrath {
        return !wrath::judges_xml_script(name);
    }
    NativeWidget::find("Frame").is_some_and(|frame| frame.script(name).is_some())
}
