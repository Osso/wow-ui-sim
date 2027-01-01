use super::state::LuaErrorRecord;
use crate::{Error, Result};
use std::collections::BTreeMap;

/// How the UI environment ends.
#[derive(Clone, Copy, PartialEq)]
pub enum SessionEnd {
    Reload,
    /// Return to the character selection.
    Logout,
    ClientClose,
}

/// Addons that a closing environment does not save, with the reason.
pub type SaveExclusions = BTreeMap<String, String>;

/// Result of one save of a closing environment.
pub struct SessionSave {
    /// The addons and files that were not saved, with the reason.
    pub unsaved: Option<String>,
    pub layout_saved: bool,
}

pub struct ShutdownState {
    pub in_world: bool,
    #[cfg(feature = "client-wrath")]
    pub protected_actions: bool,
    #[cfg(feature = "client-wrath")]
    pub mirror_timers: Vec<super::state::MirrorTimer>,
}

pub fn completed_result(unsaved: Option<String>) -> Result<()> {
    match unsaved {
        Some(unsaved) => Err(Error::Other(format!("SavedVariables not saved: {unsaved}"))),
        None => Ok(()),
    }
}

/// The addons whose callbacks failed, or `None` when a failure has no addon owner.
pub fn callback_owners(records: &[LuaErrorRecord]) -> Option<SaveExclusions> {
    if records.is_empty() {
        return None;
    }
    records
        .iter()
        .map(|record| match &record.addon_name {
            Some(owner) if owner != "__BuiltIn" => Some((owner.clone(), record.message.clone())),
            _ => None,
        })
        .collect()
}

pub fn log_session_save(saved: &[String], unsaved: Option<&str>) {
    let saved = saved.join(", ");
    crate::logging::eprintln_elapsed(&format!("[wow-sim] SavedVariables saved: {saved}"));
    if let Some(unsaved) = unsaved {
        crate::logging::eprintln_elapsed(&format!("[wow-sim] SavedVariables not saved: {unsaved}"));
    }
}
