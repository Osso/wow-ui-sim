#[cfg(test)]
pub(crate) use sim_base::edit_mode_store::EditModeCopyPaths;
pub use sim_base::edit_mode_store::EditModeStorage;
#[cfg(test)]
use sim_edit_mode::ImportProblems;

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
