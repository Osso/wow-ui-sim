use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[test]
fn run_tests_starts_with_demo_party_and_respects_no_party() {
    let root = tempfile::tempdir().expect("create fixture");
    std::fs::create_dir(root.path().join("wtf")).unwrap();
    let addons = root.path().join("AddOns");
    let addon = addons.join("PartyStartupFixture");
    std::fs::create_dir_all(addon.join("tests")).unwrap();
    std::fs::write(
        addon.join("PartyStartupFixture.toc"),
        format!(
            "## Interface: {}\n",
            wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION
        ),
    )
    .unwrap();
    for (disabled, source) in [
        (
            false,
            "test('demo party', function() assertEquals(5, GetNumGroupMembers()); assertEquals('Thrynn', UnitName('party1')); assertTrue(IsInGroup()) end)",
        ),
        (
            true,
            "test('solo', function() assertEquals(0, GetNumGroupMembers()); assertFalse(UnitExists('party1')); assertFalse(IsInGroup()) end)",
        ),
    ] {
        let mut source = source.to_owned();
        if disabled {
            if cfg!(feature = "client-wowforever") {
                // ChatInfoDocumentation.lua:516-531 and ChatConstantsDocumentation.lua:147-159.
                source.push_str("\ntest('solo addon party message', function() assertEquals(Enum.SendAddonMessageResult.NotInGroup, C_ChatInfo.SendAddonMessage('PartyTest', 'message', 'PARTY')) end)");
            }
            source.push_str("\ntest('solo macro group condition', function() assertEquals('solo', SecureCmdOptionParse('[group] grouped; solo')) end)");
        }
        std::fs::write(addon.join("tests/party.lua"), source).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_wow-sim"));
        command
            .args(["--no-addons", "--no-saved-vars", "--addons-path"])
            .arg(&addons)
            .arg("--session-wtf-path")
            .arg(root.path().join("data/wow-sim"))
            .args(["run-tests", "PartyStartupFixture"])
            .env("WOW_SIM_WTF_PATH", root.path().join("wtf"));
        if disabled {
            command.env("WOW_SIM_NO_PARTY", "1");
        } else {
            command.env_remove("WOW_SIM_NO_PARTY");
        }
        let output = bounded_process::output(90, &mut command).expect("run addon test fixture");
        assert!(
            output.status.success(),
            "disabled={disabled}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
