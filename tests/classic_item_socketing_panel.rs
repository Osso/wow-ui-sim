//! Original Wrath `Blizzard_ItemSocketingUI` loads and opens.
#![cfg(feature = "client-wrath")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// `Blizzard_ItemSocketingUI.xml:271-275` removes the tooltip backdrop in `OnLoad`.
#[test]
fn wrath_item_socketing_loads_opens_and_closes() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            ItemSocketingFrame_LoadUI()
            assert(ItemSocketingFrame, "socketing frame missing")
            ShowUIPanel(ItemSocketingFrame)
            assert(ItemSocketingFrame:IsShown())
            ItemSocketingCloseButton:Click()
            assert(not ItemSocketingFrame:IsShown())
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
    lua_error_output::assert_no_lua_errors("wrath item socketing", &stdout, &stderr);
}

/// `Blizzard_ItemSocketingUI.xml:134-149` places the held gem and `:414` accepts it.
#[test]
fn wrath_item_socketing_places_and_accepts_a_gem() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            A_Admin.EquipItem(11, 249920) -- one prismatic socket
            A_Admin.AddBagItem(0, 1, 23095) -- Bold Blood Garnet
            SocketInventoryItem(11)
            assert(ItemSocketingFrame:IsShown(), "panel did not open")
            assert(GetNumSockets() == 1 and GetSocketTypes(1) == "Socket")
            assert(GetExistingSocketInfo(1) == nil)
            PickupContainerItem(0, 1)
            ItemSocketingSocket1:Click()
            assert(GetNewSocketInfo(1) == "Bold Blood Garnet", tostring(GetNewSocketInfo(1)))
            assert(GetContainerItemID(0, 1) == 23095, "gem left the bag early")
            ItemSocketingSocketButton:Click()
            assert(GetExistingSocketInfo(1) == "Bold Blood Garnet")
            assert(GetNewSocketInfo(1) == nil)
            assert(GetContainerItemID(0, 1) == nil, "gem was not used")
            ItemSocketingCloseButton:Click()
            assert(not ItemSocketingFrame:IsShown())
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
    lua_error_output::assert_no_lua_errors("wrath gem socketing", &stdout, &stderr);
}
