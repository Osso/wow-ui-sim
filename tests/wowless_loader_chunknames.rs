use crate::common::wowless_loader_fixture::{addon_dir, write_addon_file};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn wowless_loader_chunknames_follow_vfs_paths() {
    let root = tempfile::tempdir().unwrap();
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "WowlessChunkNames.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['toc_plain'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Sub/Back.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['toc_backslash'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Sub/Fwd.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['toc_forwardslash'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Sub/Dots.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['toc_dots'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Case.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['toc_case'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "XmlScript.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['xml_scriptfile'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "XmlCase.lua",
        "-- Loaded twice from Xml.xml, under two spellings.\n_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames.xml_case = _G.WowlessChunkNames.xml_case or {}\ntable.insert(_G.WowlessChunkNames.xml_case, _G.debugstack(1, 1, 0))\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "XmlDots.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['xml_dots'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "RootOnly.lua",
        "_G.WowlessChunkNames = _G.WowlessChunkNames or {}\n_G.WowlessChunkNames['xml_rootfallback'] = _G.debugstack(1, 1, 0)\n",
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Xml.xml",
        r#"<Ui>
  <Script file="XmlScript.lua"/>
  <Script>
    _G.WowlessChunkNames = _G.WowlessChunkNames or {}
    _G.WowlessChunkNames['xml_inline'] = debugstack(1, 1, 0)
    local __inline = function()
      local s = debugstack(1, 1, 0)
      return s
    end
    _G.WowlessChunkNames['xml_inline_fn'] = __inline()
  </Script>
  <Script>
    _G.WowlessChunkNames['xml_inline2'] = debugstack(1, 1, 0)
  </Script>
  <Frame name="WowlessChunkNamesFrame">
    <Scripts>
      <OnLoad>
        _G.WowlessChunkNames = _G.WowlessChunkNames or {}
        _G.WowlessChunkNames['xml_onload'] = debugstack(1, 1, 0)
      </OnLoad>
    </Scripts>
  </Frame>
  <Script file="XMLCASE.lua"/>
  <Script file="XmlCase.lua"/>
  <Include file="Sub\Inc.xml"/>
</Ui>
"#,
    );
    write_addon_file(
        root.path(),
        "WowlessChunkNames",
        "Sub/Inc.xml",
        r#"<Ui>
  <Script file="RootOnly.lua"/>
  <Script file="..\XmlDots.lua"/>
  <Script>
    _G.WowlessChunkNames['xml_sub_inline'] = debugstack(1, 1, 0)
  </Script>
  <Frame name="WowlessChunkNamesSubFrame">
    <Scripts>
      <OnLoad>
        _G.WowlessChunkNames['xml_sub_onload'] = debugstack(1, 1, 0)
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>
"#,
    );
    let toc = addon_dir(root.path(), "WowlessChunkNames").join("WowlessChunkNames.toc");
    std::fs::write(
        &toc,
        "## Interface: 16001\nWowlessChunkNames.lua\nSub\\Back.lua\nSub/Fwd.lua\nSub\\..\\Sub\\Dots.lua\nCASE.LUA\nXml.xml\n",
    )
    .unwrap();

    let env = WowLuaEnv::new().unwrap();
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);

    let expected_file =
        |file: &str| format!("[Interface/AddOns/WowlessChunkNames/{file}]:2: in main chunk\n");
    let checks = [
        ("toc_plain", expected_file("WowlessChunkNames.lua")),
        ("toc_backslash", expected_file("Sub/Back.lua")),
        ("toc_forwardslash", expected_file("Sub/Fwd.lua")),
        ("toc_dots", expected_file("Sub/Dots.lua")),
        ("toc_case", expected_file("CASE.LUA")),
        ("xml_scriptfile", expected_file("XmlScript.lua")),
        ("xml_dots", expected_file("XmlDots.lua")),
        ("xml_rootfallback", expected_file("RootOnly.lua")),
        (
            "xml_inline",
            "[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:2: in main chunk\n"
                .to_string(),
        ),
        (
            "xml_inline2",
            "[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:1: in main chunk\n"
                .to_string(),
        ),
        (
            "xml_inline_fn",
            "[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:4: in function <[string \"Interface/AddOns/WowlessChunkNames/Xml.xml:...\"]:3>\n[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:7: in main chunk\n".to_string(),
        ),
        (
            "xml_sub_inline",
            "[Interface/AddOns/WowlessChunkNames/Sub/Inc.xml:<Scripts>]:1: in main chunk\n"
                .to_string(),
        ),
    ];
    for (key, expected) in checks {
        let actual: String = env
            .eval(&format!("return _G.WowlessChunkNames['{key}']"))
            .unwrap();
        if key == "xml_inline_fn" {
            assert!(
                actual.starts_with(
                    "[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:4: in function "
                ),
                "chunknames.{key}: {actual}"
            );
            assert!(
                actual.ends_with(
                    "[Interface/AddOns/WowlessChunkNames/Xml.xml:<Scripts>]:7: in main chunk\n"
                ),
                "chunknames.{key}: {actual}"
            );
        } else {
            assert_eq!(actual, expected, "chunknames.{key}");
        }
    }
    let case0: String = env.eval("return _G.WowlessChunkNames.xml_case[1]").unwrap();
    let case1: String = env.eval("return _G.WowlessChunkNames.xml_case[2]").unwrap();
    assert_eq!(
        case0,
        "[Interface/AddOns/WowlessChunkNames/XMLCASE.lua]:4: in main chunk\n"
    );
    assert_eq!(
        case1,
        "[Interface/AddOns/WowlessChunkNames/XmlCase.lua]:4: in main chunk\n"
    );

    let mount_root = tempfile::tempdir().unwrap();
    let mounted = mount_root
        .path()
        .join("Interface/AddOns/mount/WowlessMountedPaths");
    std::fs::create_dir_all(mounted.join("Sub")).unwrap();
    std::fs::write(
        mounted.join("Fallback.lua"),
        "_G.WowlessMountedPath = debugstack(1, 1, 0)\n",
    )
    .unwrap();
    std::fs::write(
        mounted.join("Sub/Inc.xml"),
        "<Ui><Script file=\"Fallback.lua\"/></Ui>\n",
    )
    .unwrap();
    std::fs::write(
        mounted.join("Main.xml"),
        "<Ui><Include file=\"Sub/Inc.xml\"/></Ui>\n",
    )
    .unwrap();
    let mounted_toc = mounted.join("WowlessMountedPaths.toc");
    std::fs::write(&mounted_toc, "## Interface: 16001\nMain.xml\n").unwrap();
    let mounted_env = WowLuaEnv::new().unwrap();
    let mounted_result =
        wow_ui_sim::loader::load_addon(&mounted_env.loader_env(), &mounted_toc).unwrap();
    assert!(
        mounted_result.warnings.is_empty(),
        "{:?}",
        mounted_result.warnings
    );
    let mounted_stack: String = mounted_env.eval("return _G.WowlessMountedPath").unwrap();
    assert_eq!(
        mounted_stack,
        "[Interface/AddOns/WowlessMountedPaths/Fallback.lua]:1: in main chunk\n"
    );

    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        let onload: String = env
            .eval("return _G.WowlessChunkNames['xml_onload']")
            .unwrap();
        assert_eq!(
            onload,
            "[*UnknownFile:17_OnLoad]:2: in function <[string \"*UnknownFile:17_OnLoad\"]:1>\n"
        );
        let sub_onload: String = env
            .eval("return _G.WowlessChunkNames['xml_sub_onload']")
            .unwrap();
        assert_eq!(
            sub_onload,
            "[*UnknownFile:9_OnLoad]:1: in function <[string \"*UnknownFile:9_OnLoad\"]:1>\n"
        );
    }
}
