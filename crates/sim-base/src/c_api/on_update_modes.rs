//! Numeric script-object update modes from SimpleFrameScriptObjectConstants.

use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum OnUpdateMode {
    Disabled = 0,
    #[default]
    RunWhenVisible = 1,
    RunWhenVisibleOnce = 2,
    RunOnce = 3,
    RunAlways = 4,
}

impl OnUpdateMode {
    pub fn from_value(value: Val) -> LuaResult<Self> {
        match value {
            Val::Num(0.0) => Ok(Self::Disabled),
            Val::Num(1.0) => Ok(Self::RunWhenVisible),
            Val::Num(2.0) => Ok(Self::RunWhenVisibleOnce),
            Val::Num(3.0) => Ok(Self::RunOnce),
            Val::Num(4.0) => Ok(Self::RunAlways),
            _ => Err(runtime_error(
                "invalid OnUpdateMode: expected an integer from 0 to 4",
            )),
        }
    }

    pub fn from_stored_value(value: Val) -> LuaResult<Self> {
        if matches!(value, Val::Nil) {
            Ok(Self::default())
        } else {
            Self::from_value(value)
        }
    }

    pub fn from_xml_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "disabled" => Some(Self::Disabled),
            "runwhenvisible" => Some(Self::RunWhenVisible),
            "runwhenvisibleonce" => Some(Self::RunWhenVisibleOnce),
            "runonce" => Some(Self::RunOnce),
            "runalways" => Some(Self::RunAlways),
            _ => None,
        }
    }

    pub fn value(self) -> Val {
        Val::Num(self as u8 as f64)
    }

    pub fn is_one_shot(self) -> bool {
        matches!(self, Self::RunWhenVisibleOnce | Self::RunOnce)
    }

    pub fn requires_visibility(self) -> bool {
        matches!(self, Self::RunWhenVisible | Self::RunWhenVisibleOnce)
    }
}
