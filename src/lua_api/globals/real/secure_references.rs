//! `StoreSecureReference`: the private names of frames that native group finder code reads.
//! See `docs/specs/secure-references.md`.

use crate::lua_api::methods::{borrow_state_mut, extract_frame_id};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::HashMap;

/// The first frame of each name. Lua cannot read it.
#[derive(Default)]
pub(crate) struct SecureReferences(HashMap<String, u64>);

impl SecureReferences {
    pub(crate) fn store(&mut self, name: &str, frame: u64) {
        self.0.entry(name.to_string()).or_insert(frame);
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

impl SimState {
    /// The edit box with the name, if Blizzard code stored one.
    pub(crate) fn secure_edit_box(&self, name: &str) -> Option<u64> {
        let id = self.secure_references.0.get(name).copied()?;
        let frame = self.widgets.get(id)?;
        (frame.widget_type == crate::widget::WidgetType::EditBox).then_some(id)
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "StoreSecureReference", store_secure_reference)?;
    Ok(())
}

fn store_secure_reference(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Str(_) | Val::Num(_)) {
        return Err(runtime_error(
            "Usage: StoreSecureReference(\"name\", obj)".to_string(),
        ));
    }
    let name = String::from_stack(state, 1)?;
    // UNKNOWN: the native result for a value that is not a frame. It names nothing here.
    if let Some(frame) = extract_frame_id(state, stack_val(state, 2)) {
        borrow_state_mut(state)?
            .secure_references
            .store(&name, frame);
    }
    Ok(0)
}
