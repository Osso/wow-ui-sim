//! `GetFileIDFromPath`. Contract: `docs/specs/file-id-from-path.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
fn assert_file_id(env: &WowLuaEnv, path: &str, expected: &str) {
    let result: String = env
        .eval(&format!(
            "return select('#', GetFileIDFromPath([[{path}]])) .. ' ' .. tostring(GetFileIDFromPath([[{path}]]))"
        ))
        .unwrap();
    assert_eq!(result, format!("1 {expected}"), "{path}");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_extension_case_and_slashes_do_not_matter() {
    let env = WowLuaEnv::new().unwrap();
    for path in [
        "Interface/Icons/INV_Misc_QuestionMark",
        "Interface\\Icons\\INV_Misc_QuestionMark",
        "interface/icons/inv_misc_questionmark.blp",
        "Interface/Icons/INV_Misc_QuestionMark.tga",
    ] {
        assert_file_id(&env, path, "134400");
    }
    assert_file_id(&env, "Interface/Icons/Temp", "136235");
}

/// `inv_belt_57.blp` and `inv_belt_57.tga.blp` are two files. A model path gives the texture.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn blp_replaces_only_the_last_extension() {
    let env = WowLuaEnv::new().unwrap();
    assert_file_id(&env, "Interface/Icons/INV_Belt_57.tga", "323402");
    assert_file_id(&env, "Interface/Icons/INV_Belt_57.tga.blp", "323403");
    assert_file_id(&env, "Interface/Minimap/MinimapArrow.m2", "136431");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_path_without_a_blp_file_returns_one_nil() {
    let env = WowLuaEnv::new().unwrap();
    assert!(wow_ui_sim::limited_listfile::lookup_path("Fonts/FRIZQT__.TTF").is_some());
    for path in [
        "Interface/AddOns/MyAddon/Logo.png",
        "hello/test.jpg",
        "Fonts/FRIZQT__.TTF",
        "",
    ] {
        assert_file_id(&env, path, "nil");
    }
    let number: String = env
        .eval("return tostring(GetFileIDFromPath(134400))")
        .unwrap();
    assert_eq!(number, "nil");
}

/// Lua takes the function name from the call, so the call is direct and not through `pcall`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_missing_or_wrong_path_raises_the_usage_error() {
    let env = WowLuaEnv::new().unwrap();
    for argument in ["", "nil", "true", "{}"] {
        let message: String = env
            .eval(&format!(
                "local ok, message = pcall(function() local id = GetFileIDFromPath({argument}) end) \
                 return tostring(ok) .. ' ' .. tostring(message)"
            ))
            .unwrap();
        assert!(message.starts_with("false "), "{argument}: {message}");
        assert!(
            message.ends_with(
                "bad argument #1 to 'GetFileIDFromPath' (Usage: local fileID = GetFileIDFromPath(filePath))"
            ),
            "{argument}: {message}"
        );
    }
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_has_no_file_id_from_path() {
    let env = WowLuaEnv::new().unwrap();
    assert!(env.eval::<bool>("return GetFileIDFromPath == nil").unwrap());
}
