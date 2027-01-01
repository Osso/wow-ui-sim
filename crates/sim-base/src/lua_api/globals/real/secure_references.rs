use crate::lua_api::state::SimState;
use std::collections::HashMap;

/// The first frame of each name. Lua cannot read it.
#[derive(Default)]
pub struct SecureReferences(HashMap<String, u64>);

impl SecureReferences {
    pub fn store(&mut self, name: &str, frame: u64) {
        self.0.entry(name.to_string()).or_insert(frame);
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

impl SimState {
    /// The edit box with the name, if Blizzard code stored one.
    pub fn secure_edit_box(&self, name: &str) -> Option<u64> {
        let id = self.secure_references.0.get(name).copied()?;
        let frame = self.widgets.get(id)?;
        (frame.widget_type == crate::widget::WidgetType::EditBox).then_some(id)
    }
}
