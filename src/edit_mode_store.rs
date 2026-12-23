//! Simulator copies of the Edit Mode state, kept between sessions.
//!
//! A copy wins over the WTF import. Contract: docs/specs/edit-mode-save.md.

use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};
use sim_edit_mode::{EditModeAccountCopy, EditModeCacheState, EditModeCharacterCopy};

use crate::lua_api::SimState;

/// How a session uses the simulator copies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditModeStorage {
    #[default]
    Off,
    ReadOnly,
    ReadWrite,
}

#[derive(Debug)]
pub(crate) struct EditModeCopyPaths {
    pub account: PathBuf,
    pub character: PathBuf,
}

/// One file and the value that it stands for.
#[derive(Debug)]
struct StoredPart<T> {
    path: PathBuf,
    saved: T,
    /// An unreadable file belongs to the user and is not overwritten.
    readable: bool,
}

#[derive(Debug)]
pub(crate) struct EditModeStore {
    account: StoredPart<EditModeAccountCopy>,
    character: StoredPart<EditModeCharacterCopy>,
    startup_settled: bool,
}

impl SimState {
    /// Apply the copies over the imported state. Only `ReadWrite` saves later.
    pub(crate) fn open_edit_mode_store(
        &mut self,
        storage: EditModeStorage,
        paths: EditModeCopyPaths,
    ) {
        self.edit_mode_store = None;
        if storage == EditModeStorage::Off {
            return;
        }
        let (account, account_ok) = read_or_report(&paths.account);
        let (character, character_ok) = read_or_report(&paths.character);
        let cache = &mut self.edit_mode_cache;
        cache.apply_copies(account, character);
        if storage == EditModeStorage::ReadWrite {
            self.edit_mode_store = Some(EditModeStore {
                account: StoredPart::new(paths.account, cache.account_copy(), account_ok),
                character: StoredPart::new(paths.character, cache.character_copy(), character_ok),
                startup_settled: false,
            });
        }
    }

    /// Blizzard's reconcile step can save imported layouts again in the first
    /// layout event. That is not a user change.
    pub(crate) fn settle_edit_mode_startup(&mut self) {
        if let Some(store) = &mut self.edit_mode_store
            && !store.startup_settled
        {
            store.account.saved = self.edit_mode_cache.account_copy();
            store.character.saved = self.edit_mode_cache.character_copy();
            store.startup_settled = true;
        }
    }

    /// Write the changed parts. A failure is reported and does not stop the caller.
    pub(crate) fn save_edit_mode_changes(&mut self) {
        if let Some(store) = &mut self.edit_mode_store {
            store.save(&self.edit_mode_cache);
        }
    }
}

impl EditModeStore {
    fn save(&mut self, cache: &EditModeCacheState) {
        self.account.save(cache.account_copy());
        self.character.save(cache.character_copy());
    }
}

impl<T: PartialEq + Serialize + DeserializeOwned> StoredPart<T> {
    fn new(path: PathBuf, saved: T, readable: bool) -> Self {
        Self {
            path,
            saved,
            readable,
        }
    }

    fn save(&mut self, current: T) {
        if current == self.saved {
            return;
        }
        let result = if self.readable {
            write_copy(&self.path, &current)
        } else {
            Err("the existing file is unreadable and was kept".to_owned())
        };
        match result {
            Ok(()) => self.saved = current,
            Err(error) => crate::logging::eprintln_elapsed(&format!(
                "Edit Mode changes not saved to {}: {error}",
                self.path.display()
            )),
        }
    }
}

fn write_copy<T: Serialize + DeserializeOwned>(path: &Path, copy: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(copy).map_err(|error| error.to_string())?;
    // JSON has no NaN or infinity. Do not replace a good copy with an unreadable one.
    serde_json::from_slice::<T>(&bytes).map_err(|error| error.to_string())?;
    crate::fs_atomic::write_atomic(path, &bytes).map_err(|error| error.to_string())
}

/// The copy, and whether the path may be written later.
fn read_or_report<T: DeserializeOwned>(path: &Path) -> (Option<T>, bool) {
    match read_copy(path) {
        Ok(copy) => (copy, true),
        Err(error) => {
            crate::logging::eprintln_elapsed(&format!(
                "Edit Mode copy {} is unreadable and stays unchanged: {error}",
                path.display()
            ));
            (None, false)
        }
    }
}

fn read_copy<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
