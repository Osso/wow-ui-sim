//! Full cached Game UI checks for the bounded 10.2.7 stable migration.
#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

prefork_full_ui_case! {
    fn patch_10_2_7_cached_stable_migration(env: &WowLuaEnv) {
        let errors_before = env.state().borrow().lua_errors.len();
        env.exec(crate::patch_10_2_7_publication_fixes::RETIREMENT_ASSERTIONS).unwrap();
        env.state().borrow_mut().pet_stables_open = true;
        env.state().borrow_mut().events.drain();
        event_log::install(env);
        env.exec("C_StableInfo.ClosePetStables(); assert(not C_StableInfo.IsAtStableMaster())").unwrap();
        env.process_timers().unwrap();
        let delivered = event_log::take(env);
        let closed = delivered.iter().filter(|line| *line == "PET_STABLE_CLOSED").count();
        assert_eq!(closed, 1, "{delivered:?}");
        assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
    }
}
