use crate::common::wowless_loader_fixture::{load_addon, write_addon, write_addon_file};
use wow_ui_sim::lua_api::WowLuaEnv;

const CHUNK_ADDON: &str = "WowlessChunkNames";
const STACK_FILE: &str =
    "-- Capture the filename on the next line.\n_G.capturedStack = debugstack(1, 1, 0)\n";

fn assert_file_chunk(env: &WowLuaEnv, chunk: &str) {
    let actual: String = env.eval("return capturedStack").unwrap();
    assert_eq!(
        actual,
        format!("[Interface/AddOns/{CHUNK_ADDON}/{chunk}]:2: in main chunk\n")
    );
}

#[test]
fn wowless_loader_toc_chunknames_follow_vfs_paths() {
    let root = tempfile::tempdir().unwrap();
    for (on_disk, entry, chunk) in [
        ("Main.lua", "Main.lua", "Main.lua"),
        ("Sub/Back.lua", r"Sub\Back.lua", "Sub/Back.lua"),
        ("Sub/Fwd.lua", "Sub/Fwd.lua", "Sub/Fwd.lua"),
        ("Sub/Dots.lua", r"Sub\..\Sub\Dots.lua", "Sub/Dots.lua"),
        ("Case.lua", "CASE.LUA", "CASE.LUA"),
    ] {
        write_addon(root.path(), CHUNK_ADDON, &format!("{entry}\n"), &[]);
        write_addon_file(root.path(), CHUNK_ADDON, on_disk, STACK_FILE);
        assert_file_chunk(&load_addon(root.path(), CHUNK_ADDON), chunk);
    }
}

#[test]
fn wowless_loader_xml_script_chunknames_follow_declared_paths() {
    let root = tempfile::tempdir().unwrap();
    for (on_disk, script, chunk) in [
        ("Sub/Script.lua", "Script.lua", "Sub/Script.lua"),
        ("Sub/Case.lua", "CASE.lua", "Sub/CASE.lua"),
        ("Sub/Case.lua", "Case.lua", "Sub/Case.lua"),
        ("RootOnly.lua", "RootOnly.lua", "RootOnly.lua"),
        ("Dots.lua", r"..\Dots.lua", "Dots.lua"),
    ] {
        let include = format!(r#"<Ui><Script file="{script}"/></Ui>"#);
        write_addon(
            root.path(),
            CHUNK_ADDON,
            "",
            &[("Main.xml", r#"<Ui><Include file="Sub\Inc.xml"/></Ui>"#)],
        );
        write_addon_file(root.path(), CHUNK_ADDON, "Sub/Inc.xml", &include);
        write_addon_file(root.path(), CHUNK_ADDON, on_disk, STACK_FILE);
        assert_file_chunk(&load_addon(root.path(), CHUNK_ADDON), chunk);
    }
}

const INLINE_SCRIPT_MAIN_XML: &str = r#"<Ui>
  <Script>
    local _marker = true
    firstStack = debugstack(1, 1, 0)
    local nested = function()
      local captured = debugstack(1, 1, 0)
      return captured
    end
    nestedStack = nested()
  </Script>
  <Script>
    secondStack = debugstack(1, 1, 0)
  </Script>
  <Include file="Sub\Inc.xml"/>
</Ui>"#;
const INLINE_SCRIPT_INCLUDE_XML: &str = "<Ui><Script>subStack = debugstack(1, 1, 0)</Script></Ui>";
const ONLOAD_MAIN_XML: &str = r#"<Ui>
  <!-- The script's origin is its declaration line, not its frame line. -->
  <Frame name="ChunkNameFrame">
    <Scripts>
      <OnLoad>
        mainStack = debugstack(1, 1, 0)
      </OnLoad>
    </Scripts>
  </Frame>
  <Include file="Sub/Inc.xml"/>
</Ui>"#;
const ONLOAD_INCLUDE_XML: &str = r#"<Ui>
  <Frame name="ChunkNameSubFrame">
    <Scripts>
      <OnLoad>
        subStack = debugstack(1, 1, 0)
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>"#;

#[test]
fn wowless_loader_inline_xml_chunknames_follow_each_source() {
    let root = tempfile::tempdir().unwrap();
    write_addon(
        root.path(),
        CHUNK_ADDON,
        "",
        &[("Main.xml", INLINE_SCRIPT_MAIN_XML)],
    );
    write_addon_file(
        root.path(),
        CHUNK_ADDON,
        "Sub/Inc.xml",
        INLINE_SCRIPT_INCLUDE_XML,
    );
    let env = load_addon(root.path(), CHUNK_ADDON);
    assert_inline_script_stacks(&env);
    assert_nested_inline_stack(&env);
}

fn assert_inline_script_stacks(env: &WowLuaEnv) {
    for (field, source, line) in [
        ("firstStack", "Main.xml", 2),
        ("secondStack", "Main.xml", 1),
        ("subStack", "Sub/Inc.xml", 1),
    ] {
        let stack: String = env.eval(&format!("return {field}")).unwrap();
        assert_eq!(
            stack,
            format!("[Interface/AddOns/{CHUNK_ADDON}/{source}:<Scripts>]:{line}: in main chunk\n"),
            "{field}"
        );
    }
}

fn assert_nested_inline_stack(env: &WowLuaEnv) {
    let nested: String = env.eval("return nestedStack").unwrap();
    let source = format!("[Interface/AddOns/{CHUNK_ADDON}/Main.xml:<Scripts>]");
    assert!(
        nested.starts_with(&format!("{source}:4: in function ")),
        "{nested}"
    );
    assert!(
        nested.ends_with(&format!("{source}:7: in main chunk\n")),
        "{nested}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn wowless_loader_xml_onload_chunknames_keep_owner_line_numbers() {
    let root = tempfile::tempdir().unwrap();
    write_addon(
        root.path(),
        CHUNK_ADDON,
        "",
        &[("Main.xml", ONLOAD_MAIN_XML)],
    );
    write_addon_file(root.path(), CHUNK_ADDON, "Sub/Inc.xml", ONLOAD_INCLUDE_XML);
    let env = load_addon(root.path(), CHUNK_ADDON);
    for (field, line) in [("mainStack", 5), ("subStack", 4)] {
        let actual: String = env.eval(&format!("return {field}")).unwrap();
        let chunk = format!("*UnknownFile:{line}_OnLoad");
        assert_eq!(
            actual,
            format!("[{chunk}]:1: in function <[string \"{chunk}\"]:1>\n")
        );
    }
}

#[test]
fn wowless_loader_xml_mounted_addon_chunks_use_virtual_root() {
    let root = tempfile::tempdir().unwrap();
    let on_disk = root.path().join("Interface/AddOns");
    let mounted = on_disk.join("mount").join(CHUNK_ADDON);
    std::fs::create_dir_all(mounted.join("Sub")).unwrap();
    for (file, contents) in [
        ("Main.xml", r#"<Ui><Include file="Sub/Inc.xml"/></Ui>"#),
        ("Sub/Inc.xml", r#"<Ui><Script file="Fallback.lua"/></Ui>"#),
        ("Fallback.lua", STACK_FILE),
        ("WowlessChunkNames.toc", "## Interface: 16001\nMain.xml\n"),
    ] {
        std::fs::write(mounted.join(file), contents).unwrap();
    }
    let env = WowLuaEnv::new().unwrap();
    let result =
        wow_ui_sim::loader::load_addon(&env.loader_env(), &mounted.join("WowlessChunkNames.toc"))
            .unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_file_chunk(&env, "Fallback.lua");
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const SOURCE_LINES_XML: &str = r#"<Ui>
  <Frame name="LineTemplate" virtual="true">
    <Frames>
      <Frame name="$parentKid"/>
    </Frames>
    <Scripts>
      <OnLoad>_G[self:GetName() .. 'OnLoadSource'] = self:GetSourceLocation()</OnLoad>
    </Scripts>
  </Frame>
  <!-- A comment
       of two lines -->
  <Button name="LineXml"
    inherits="LineTemplate"/>
  <ScrollFrame name="LineScroll">
    <ScrollChild>
      <Frame name="LineScrollChild"/>
    </ScrollChild>
  </ScrollFrame>
</Ui>"#;

/// docs/specs/addon-load-phases.md, source locations of XML frames.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn xml_frames_keep_the_line_of_their_element() {
    let root = tempfile::tempdir().unwrap();
    write_addon(
        root.path(),
        CHUNK_ADDON,
        "",
        &[
            (
                "Off.lua",
                "C_CVar.SetCVar('enableSourceLocationLookup', '0')",
            ),
            ("Main.xml", SOURCE_LINES_XML),
            (
                "Late.lua",
                "CreateFrame('Frame', 'LineLua', nil, 'LineTemplate')",
            ),
        ],
    );
    let env = load_addon(root.path(), CHUNK_ADDON);
    for (name, line) in [
        ("LineXml", 12),
        ("LineXmlKid", 4),
        ("LineScroll", 14),
        ("LineScrollChild", 16),
        ("LineLua", 0),
        ("LineLuaKid", 4),
    ] {
        let location: String = env
            .eval(&format!("return {name}:GetSourceLocation()"))
            .unwrap();
        assert_eq!(location, format!("UnknownFile:{line}"), "{name}");
    }
    let in_on_load: String = env.eval("return LineXmlOnLoadSource").unwrap();
    assert_eq!(in_on_load, "UnknownFile:12");
}
