//! Simulator copies of the Edit Mode state, kept between sessions.
//!
//! A copy wins over the WTF import. Contract: docs/specs/edit-mode-save.md.

use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};
use sim_edit_mode::{
    EditModeAccountCopy, EditModeCacheState, EditModeCharacterCopy, ImportProblems,
};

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
    /// Why this session must not write the file: an unreadable copy belongs to the
    /// user, and a copy of a failed import would hide the WTF data at later starts.
    blocked: Option<String>,
}

#[derive(Debug)]
pub(crate) struct EditModeStore {
    account: StoredPart<EditModeAccountCopy>,
    character: StoredPart<EditModeCharacterCopy>,
    startup_settled: bool,
}

impl SimState {
    /// Apply the copies over the imported state. Only `ReadWrite` saves later. A
    /// part with an import problem and no copy is not saved. The character part names
    /// layouts by index, so it is not saved without the account part.
    pub(crate) fn open_edit_mode_store(
        &mut self,
        storage: EditModeStorage,
        paths: EditModeCopyPaths,
        problems: ImportProblems,
    ) {
        self.edit_mode_store = None;
        let (account, account_block) =
            open_part(storage, &paths.account, "account", problems.account);
        let (character, character_block) =
            open_part(storage, &paths.character, "character", problems.character);
        if storage == EditModeStorage::Off {
            return;
        }
        let character_block = character_block.or_else(|| account_block.clone());
        let cache = &mut self.edit_mode_cache;
        cache.apply_copies(account, character);
        if storage == EditModeStorage::ReadWrite {
            self.edit_mode_store = Some(EditModeStore {
                account: StoredPart::new(paths.account, cache.account_copy(), account_block),
                character: StoredPart::new(
                    paths.character,
                    cache.character_copy(),
                    character_block,
                ),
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

    /// Write the changed parts, none with game rule 14 active (VERIFIED item 70b). A
    /// failure is reported and does not stop the caller.
    pub(crate) fn save_edit_mode_changes(&mut self, rule_14: bool) {
        if let Some(store) = &mut self.edit_mode_store
            && !rule_14
        {
            store.save(&self.edit_mode_cache);
        }
    }
}

impl EditModeStore {
    fn save(&mut self, cache: &EditModeCacheState) {
        // The layout slots of the character part are indexes into the account list.
        let account = self
            .account
            .save(cache.account_copy(), Ok(()))
            .map_err(|error| format!("the account part was not saved: {error}"));
        let _reported = self.character.save(cache.character_copy(), account);
    }
}

impl<T: PartialEq + Serialize + DeserializeOwned> StoredPart<T> {
    fn new(path: PathBuf, saved: T, blocked: Option<String>) -> Self {
        Self {
            path,
            saved,
            blocked,
        }
    }

    /// Write a changed part after the part that it depends on, and report a failure.
    fn save(&mut self, current: T, dependency: Result<(), String>) -> Result<(), String> {
        if current == self.saved {
            return Ok(());
        }
        let result = match &self.blocked {
            None => dependency.and_then(|()| write_copy(&self.path, &current)),
            Some(reason) => Err(reason.clone()),
        };
        match &result {
            Ok(()) => self.saved = current,
            Err(error) => crate::logging::eprintln_elapsed(&format!(
                "Edit Mode changes not saved to {}: {error}",
                self.path.display()
            )),
        }
        result
    }
}

fn write_copy<T: Serialize + DeserializeOwned>(path: &Path, copy: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(copy).map_err(|error| error.to_string())?;
    // JSON has no NaN or infinity. Do not replace a good copy with an unreadable one.
    serde_json::from_slice::<T>(&bytes).map_err(|error| error.to_string())?;
    crate::fs_atomic::write_atomic(path, &bytes).map_err(|error| error.to_string())
}

/// The copy of one part, and why the part must not be saved.
fn open_part<T: DeserializeOwned>(
    storage: EditModeStorage,
    path: &Path,
    part: &str,
    problem: Option<String>,
) -> (Option<T>, Option<String>) {
    let (copy, block) = match storage {
        EditModeStorage::Off => (None, None),
        _ => read_or_report(path),
    };
    let Some(problem) = problem else {
        return (copy, block);
    };
    let consequence = match (&copy, storage) {
        (Some(_), _) => "; the simulator copy is used",
        (None, EditModeStorage::ReadWrite) if part == "account" => {
            "; Edit Mode changes are not saved in this session"
        }
        (None, EditModeStorage::ReadWrite) => {
            "; Edit Mode changes to this part are not saved in this session"
        }
        (None, _) => "",
    };
    let problem = format!("the WTF file edit-mode-cache-{part}.txt was not fully read: {problem}");
    crate::logging::eprintln_elapsed(&format!("Warning: {problem}{consequence}"));
    let block = block.or_else(|| copy.is_none().then_some(problem));
    (copy, block)
}

/// The copy, and why the path must not be written later.
fn read_or_report<T: DeserializeOwned>(path: &Path) -> (Option<T>, Option<String>) {
    match read_copy(path) {
        Ok(copy) => (copy, None),
        Err(error) => {
            crate::logging::eprintln_elapsed(&format!(
                "Edit Mode copy {} is unreadable and stays unchanged: {error}",
                path.display()
            ));
            let reason = format!("{} is unreadable and was kept", path.display());
            (None, Some(reason))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blocked_character_part_names_the_unreadable_account_copy() {
        let root = tempfile::tempdir().unwrap();
        let paths = EditModeCopyPaths {
            account: root.path().join("account.json"),
            character: root.path().join("Hero.json"),
        };
        std::fs::write(&paths.account, b"{ not a copy").unwrap();
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let mut sim = env.state().borrow_mut();
        let storage = EditModeStorage::ReadWrite;
        sim.open_edit_mode_store(storage, paths, ImportProblems::default());
        let reason = sim
            .edit_mode_store
            .as_ref()
            .unwrap()
            .character
            .blocked
            .as_ref();
        assert!(reason.unwrap().contains("account.json"), "{reason:?}");
    }
}
