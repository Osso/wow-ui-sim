use std::process::Command;

// Wrath has no Edit Mode.
#[cfg(not(feature = "client-wrath"))]
fn run_with_cache(temp: &tempfile::TempDir, wtf_path: &std::path::Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_wow-sim"))
        .arg("--session-wtf-path")
        .arg(temp.path().join("data/wow-sim"))
        .arg("--no-saved-vars")
        .arg("--no-addons")
        .arg("--exec-lua")
        .arg(
            r#"local layout = C_EditMode.GetLayouts().layouts[1]
error("CACHE_LAYOUT=" .. tostring(layout and layout.layoutName))"#,
        )
        .arg("dump-tree")
        .arg("--filter")
        .arg("NoSuchFrame")
        .env("WOW_SIM_WTF_PATH", wtf_path)
        .env("WOW_SIM_WTF_ACCOUNT", "TestAccount")
        .env("WOW_SIM_WTF_REALM", "Test Realm")
        .env("WOW_SIM_WTF_CHARACTER", "Testchar")
        .output()
        .expect("run wow-sim")
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn no_saved_vars_still_loads_edit_mode_cache() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    let cache = "2 0 5 Saved 1 15 0 0 4 4 UIParent 0.0 0.0 -1 #\0";
    std::fs::write(account_path.join("edit-mode-cache-account.txt"), cache)
        .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "2 1 1 1 1 1\0",
    )
    .expect("write character edit mode cache");
    let output = run_with_cache(&temp, &wtf_path);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("CACHE_LAYOUT=Saved"),
        "--no-saved-vars should still import the non-Lua EditMode cache: {stderr}"
    );
}

/// An explicit folder that does not exist must not give the settings of another WTF folder.
#[test]
fn a_missing_wtf_path_stops_the_start_and_names_the_path() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let missing = temp.path().join("NoSuchWTF");
    for extra in [&["--no-saved-vars"][..], &[]] {
        let output = Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(temp.path().join("data/wow-sim"))
            .args(extra)
            .args(["--no-addons", "dump-tree", "--filter", "NoSuchFrame"])
            .env("XDG_DATA_HOME", temp.path().join("data"))
            .env("WOW_SIM_WTF_PATH", &missing)
            .env_remove("WOW_SIM_WTF_CHARACTER")
            .env_remove("WOW_SIM_NO_SAVED_VARS")
            .output()
            .expect("run wow-sim");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{extra:?}: {stderr}");
        assert!(
            stderr.contains("selected WTF root") && stderr.contains("NoSuchWTF"),
            "{extra:?}: {stderr}"
        );
    }
    assert!(!missing.exists(), "the start must not create the folder");
}
