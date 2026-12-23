//! Original Vanilla-style Group Finder tabs on Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// `Blizzard_LFGVanilla_Listing.lua:487-503` reads and writes solo roles and `:163`
/// clears the creation fields.
#[test]
fn classic_group_finder_loads_and_switches_tabs() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            assert(C_AddOns.LoadAddOn("Blizzard_GroupFinder_VanillaStyle"))
            LFGParentFrameTab2:Click()
            assert(LFGBrowseFrame:IsShown() and not LFGListingFrame:IsShown())
            LFGParentFrameTab1:Click()
            assert(LFGListingFrame:IsShown() and not LFGBrowseFrame:IsShown())
            assert(C_LFGListRoles.SetRoles({ tank = true, healer = false, dps = false }))
            assert(C_LFGListRoles.GetRoles().tank)
            C_LFGList.ClearCreationTextFields()
            "#,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors("classic group finder", &stdout, &stderr);
}
