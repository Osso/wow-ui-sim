//! The original Retail GroupFinder rejects selected roles that the host locks.
#![cfg(feature = "client-retail")]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};

#[test]
fn selected_lfd_role_check_reads_per_dungeon_locks() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_GroupFinder"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
    env.exec(r#"
        A_Admin.SetGlobalObservations([[{"lfdRoleRestrictions":{"1203":[true,false,false],"2748":[false,true,true]}}]])
        assert(LFDCheckRolesRestricted(1203, true, false, false))
        assert(not LFDCheckRolesRestricted(1203, false, true, true))
        assert(not LFDCheckRolesRestricted(2748, true, false, false))
        assert(LFDCheckRolesRestricted(2748, false, true, true))
        A_Admin.SetGlobalObservations('{}')
        assert(not LFDCheckRolesRestricted(1203, true, false, false))
    "#).unwrap();
}
