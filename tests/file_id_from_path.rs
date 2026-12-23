//! `GetFileIDFromPath`. Contract: `docs/specs/file-id-from-path.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
fn file_id(env: &WowLuaEnv, path: &str) -> i64 {
    env.eval::<f64>(&format!("return GetFileIDFromPath([[{path}]])"))
        .unwrap() as i64
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn interface_paths_return_the_catalog_id() {
    let env = WowLuaEnv::new().unwrap();
    for path in [
        "Interface/Icons/INV_Misc_QuestionMark",
        "Interface\\Icons\\INV_Misc_QuestionMark",
        "interface/icons/inv_misc_questionmark.blp",
        "Interface/Icons/INV_Misc_QuestionMark.tga",
    ] {
        assert_eq!(file_id(&env, path), 134400, "{path}");
    }
    assert_eq!(file_id(&env, "Interface/Icons/Temp"), 136235);
}

/// `inv_belt_57.blp` (323402) and `inv_belt_57.tga.blp` (323403) are two files.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_dot_in_the_name_is_not_an_extension() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(file_id(&env, "Interface/Icons/INV_Belt_57"), 323402);
    assert_eq!(file_id(&env, "Interface/Icons/INV_Belt_57.tga"), 323403);
}

/// The catalog has `minimaparrow.blp`, but not the model of the same name.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_model_path_does_not_return_the_texture_of_the_same_name() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(file_id(&env, "Interface/Minimap/MinimapArrow"), 136431);
    assert!(file_id(&env, "Interface/Minimap/MinimapArrow.m2") < 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn paths_outside_the_catalog_return_a_stable_negative_id() {
    let env = WowLuaEnv::new().unwrap();
    let addon_file = file_id(&env, "Interface/AddOns/MyAddon/Logo.png");
    let other_file = file_id(&env, "hello/test.jpg");
    assert!(addon_file < 0 && other_file < 0);
    assert_ne!(addon_file, other_file);
    assert_eq!(
        file_id(&env, "interface\\addons\\myaddon\\logo.png"),
        addon_file
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_catalog_file_outside_interface_does_not_return_its_id() {
    let env = WowLuaEnv::new().unwrap();
    assert!(wow_ui_sim::limited_listfile::lookup_path("Fonts/FRIZQT__.TTF").is_some());
    assert!(file_id(&env, "Fonts/FRIZQT__.TTF") < 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_missing_or_wrong_path_raises_the_usage_error() {
    let env = WowLuaEnv::new().unwrap();
    for argument in ["", "nil", "true", "{}"] {
        let message: String = env
            .eval(&format!(
                "local ok, message = pcall(GetFileIDFromPath{}) return tostring(ok) .. message",
                if argument.is_empty() {
                    String::new()
                } else {
                    format!(", {argument}")
                }
            ))
            .unwrap();
        assert!(message.starts_with("false"), "{argument}: {message}");
        assert!(message.contains("GetFileIDFromPath(filePath)"), "{message}");
    }
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_has_no_file_id_from_path() {
    let env = WowLuaEnv::new().unwrap();
    assert!(env.eval::<bool>("return GetFileIDFromPath == nil").unwrap());
}
