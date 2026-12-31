//! `GetAddOnMetadata` results for a parsed fixture TOC, by addon name and by index.
//!
//! Only the fields of clean-room answer 413 (part 4) have a value.

use std::path::Path;
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE_TOC: &str = "## Title: Metadata Fixture
## Title-deDE: Metadaten-Fixture
## Notes: Fixture notes
## Notes-frFR: Notes de test
## Version: 1.2.3
## X-Local: every locale
## X-Local-enUS: English
## X-Local-koKR: Korean
## X-Website: https://example.invalid/addon
## X-Dup: first
## X-Dup: second
## X-Mixed-Case: mixed value
## Interface: 120105
## SavedVariables: MetadataFixtureDB
## OptionalDeps: OptA
## OptionalDeps: OptB
## X-Empty:
##   X-Spaced  :   spaced value   
## X-Version-Like: @project-version@
";

const FIXTURE_FIELDS: &[&str] = &[
    "Title",
    "TITLE",
    "Title-deDE",
    "title-dede",
    "Notes",
    "notes",
    "Notes-frFR",
    "Version",
    "VERSION",
    "Group",
    "X-Local",
    "X-Local-enUS",
    "X-Local-koKR",
    "X-Website",
    "x-website",
    "X-Dup",
    "X-Mixed-Case",
    "x-mixed-case",
    "X-MIXED-CASE",
    "OptionalDeps",
    "Interface",
    "SavedVariables",
    "X-Empty",
    "X-Spaced",
    "X-Version-Like",
    "X-Missing",
    "",
    "X-Dup ",
];

const FIXTURE_EXPECTED: &[&str] = &[
    "Metadata Fixture",
    "Metadata Fixture",
    "<nil>",
    "<nil>",
    "Fixture notes",
    "Fixture notes",
    "<nil>",
    "1.2.3",
    "1.2.3",
    "MetadataFixture",
    "English",
    "<nil>",
    "<nil>",
    "https://example.invalid/addon",
    "https://example.invalid/addon",
    "second",
    "mixed value",
    "mixed value",
    "mixed value",
    "<nil>",
    "<nil>",
    "<nil>",
    "",
    "spaced value",
    "dev",
    "<nil>",
    "<nil>",
    "<nil>",
];

const BARE_FIELDS: &[&str] = &["Title", "Notes", "Version", "version", "X-Website"];
const BARE_EXPECTED: &[&str] = &["Bare Fixture", "<nil>", "<nil>", "<nil>", "<nil>"];

const QUERY_LUA: &str = r#"
local function render(value)
    if value == nil then return "<nil>" end
    return value
end
local function addon_index(name)
    for index = 1, C_AddOns.GetNumAddOns() do
        if C_AddOns.GetAddOnInfo(index) == name then return index end
    end
end
function MetadataRows(addon, fields)
    local rows, index = {}, addon_index(addon)
    for _, field in ipairs(fields) do
        local by_name = render(C_AddOns.GetAddOnMetadata(addon, field))
        local by_index = render(C_AddOns.GetAddOnMetadata(index, field))
        rows[#rows + 1] = field .. "=" .. by_name .. "|" .. by_index
    end
    return table.concat(rows, "\n")
end
"#;

fn write_addon(root: &Path, name: &str, toc: &str) {
    let addon = root.join(name);
    std::fs::create_dir_all(&addon).unwrap();
    std::fs::write(addon.join(format!("{name}.toc")), toc).unwrap();
}

fn load_fixture_addon(env: &WowLuaEnv, root: &Path, name: &str, toc: &str) {
    write_addon(root, name, toc);
    let toc_path = find_toc_file(&root.join(name)).unwrap();
    let result = load_addon(&env.loader_env(), &toc_path).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
}

fn lua_string_list(items: &[&str]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("{item:?}")).collect();
    format!("{{{}}}", quoted.join(", "))
}

fn metadata_rows(env: &WowLuaEnv, addon: &str, fields: &[&str]) -> String {
    let fields = lua_string_list(fields);
    env.eval(&format!("return MetadataRows({addon:?}, {fields})"))
        .unwrap()
}

fn expected_rows(fields: &[&str], values: &[&str]) -> String {
    assert_eq!(fields.len(), values.len());
    let rows: Vec<String> = fields
        .iter()
        .zip(values)
        .map(|(field, value)| format!("{field}={value}|{value}"))
        .collect();
    rows.join("\n")
}

fn fixture_env(root: &Path) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    load_fixture_addon(&env, root, "MetadataFixture", FIXTURE_TOC);
    load_fixture_addon(&env, root, "MetadataBare", "## Title: Bare Fixture\n");
    env.exec(QUERY_LUA).unwrap();
    env
}

#[test]
fn metadata_lookup_matches_fields_case_insensitively_by_name_and_index() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    assert_eq!(
        metadata_rows(&env, "MetadataFixture", FIXTURE_FIELDS),
        expected_rows(FIXTURE_FIELDS, FIXTURE_EXPECTED)
    );
}

#[test]
fn a_missing_field_is_nil() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    assert_eq!(
        metadata_rows(&env, "MetadataBare", BARE_FIELDS),
        expected_rows(BARE_FIELDS, BARE_EXPECTED)
    );
}

#[test]
fn an_unknown_addon_has_no_metadata() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    env.exec(
        r#"
        for _, addon in ipairs({ "NoSuchAddon", 9999 }) do
            for _, field in ipairs({ "Title", "title", "X-Website" }) do
                assert(C_AddOns.GetAddOnMetadata(addon, field) == nil, field)
            end
        end
        "#,
    )
    .unwrap();
}

/// `AddonList.lua:450`: a group of the TOC replaces the name of the addon.
#[test]
fn a_toc_can_replace_the_group_of_its_addon() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    let toc = "## Group: Suite\n## Category: Bags\n## Author: Me\n## IconAtlas: icon\n";
    load_fixture_addon(&env, root.path(), "MetadataKept", toc);
    let fields = &["Group", "group", "Category", "Author", "IconAtlas", "Title"];
    assert_eq!(
        metadata_rows(&env, "MetadataKept", fields),
        expected_rows(
            fields,
            &["Suite", "Suite", "Bags", "Me", "icon", "MetadataKept"]
        )
    );
}

#[test]
fn a_metadata_call_without_both_arguments_is_a_usage_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local get = C_AddOns.GetAddOnMetadata
        local usage = "Usage: local value = C_AddOns.GetAddOnMetadata(name, variable)"
        for _, call in ipairs({
            function() get() end,
            function() get("MetadataFixture") end,
            function() get({}, "Title") end,
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find(usage, 1, true), message)
        end
        "#,
    )
    .unwrap();
}

/// The previous scan iterated a `HashMap`, so case-variant duplicates such as
/// `X-Case` and `x-case` returned whichever spelling the per-map random hash
/// order visited first. The index resolves them like exact duplicates: the
/// last TOC line wins.
#[test]
fn metadata_lookup_resolves_case_variant_duplicates_to_last_toc_line() {
    let root = tempfile::tempdir().unwrap();
    let env = WowLuaEnv::new().unwrap();
    let toc = "## X-Case: upper\n## x-case: lower\n## X-CASE-ORDER: first\n## x-Case-Order: last\n";
    let names: Vec<String> = (1..=16).map(|n| format!("CaseFixture{n}")).collect();
    for name in &names {
        load_fixture_addon(&env, root.path(), name, toc);
    }
    let lookups: Vec<String> = names
        .iter()
        .map(|name| {
            env.eval::<String>(&format!(
                "return C_AddOns.GetAddOnMetadata({name:?}, 'X-Case') .. ',' .. \
                 C_AddOns.GetAddOnMetadata({name:?}, 'x-case-order')"
            ))
            .unwrap()
        })
        .collect();
    assert_eq!(lookups, vec!["lower,last".to_string(); names.len()]);
}
