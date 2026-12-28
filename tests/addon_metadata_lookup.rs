//! `GetAddOnMetadata` results for a parsed fixture TOC, by addon name and by index.
//!
//! The examined clients keep some TOC keys only (clean-room 413). The rows of the other clients
//! are the results of the previous linear `eq_ignore_ascii_case` scan.

use std::path::Path;
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE_TOC: &str = "## Title: Metadata Fixture
## Title-deDE: Metadaten-Fixture
## Notes: Fixture notes
## Notes-frFR: Notes de test
## Version: 1.2.3
## X-Website: https://example.invalid/addon
## X-Dup: first
## X-Dup: second
## X-Mixed-Case: mixed value
## OptionalDeps: OptA
## OptionalDeps: OptB
## X-Empty:
##   X-Spaced  :   spaced value   
## X-Version-Like: @project-version@
## LoadOnDemand: 0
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
    "X-Website",
    "x-website",
    "X-Dup",
    "X-Mixed-Case",
    "x-mixed-case",
    "X-MIXED-CASE",
    "OptionalDeps",
    "optionaldeps",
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
    "Metadaten-Fixture",
    "Metadaten-Fixture",
    "Fixture notes",
    "Fixture notes",
    "Notes de test",
    "1.2.3",
    "1.2.3",
    "MetadataFixture",
    "https://example.invalid/addon",
    "https://example.invalid/addon",
    "second",
    "mixed value",
    "mixed value",
    "mixed value",
    "OptA,OptB",
    "OptA,OptB",
    "",
    "spaced value",
    "dev",
    "<nil>",
    "<nil>",
    "<nil>",
];

/// Fields that only the clients without an examination give.
const DROPPED_FIELDS: &[&str] = &[
    "Title-deDE",
    "title-dede",
    "Notes-frFR",
    "OptionalDeps",
    "optionaldeps",
];

const BARE_FIELDS: &[&str] = &["Title", "Notes", "Version", "version", "X-Website"];

fn fixture_expected() -> Vec<&'static str> {
    let is_dropped = |field: &&str| ACTIVE.is_examined_client() && DROPPED_FIELDS.contains(field);
    FIXTURE_FIELDS
        .iter()
        .zip(FIXTURE_EXPECTED)
        .map(|(field, value)| if is_dropped(field) { "<nil>" } else { *value })
        .collect()
}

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
        expected_rows(FIXTURE_FIELDS, &fixture_expected())
    );
}

#[test]
fn metadata_lookup_keeps_notes_and_version_miss_results() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    let version = if ACTIVE.is_examined_client() {
        "<nil>"
    } else {
        "@project-version@"
    };
    assert_eq!(
        metadata_rows(&env, "MetadataBare", BARE_FIELDS),
        expected_rows(
            BARE_FIELDS,
            &["Bare Fixture", "<nil>", version, version, "<nil>"]
        )
    );
}

#[test]
fn metadata_lookup_for_unknown_addons_gives_no_field() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    env.exec(
        r#"for _, addon in ipairs({"NoSuchAddon", 9999}) do
            assert(C_AddOns.GetAddOnMetadata(addon, "title") == nil)
            assert(C_AddOns.GetAddOnMetadata(addon, "X-Website") == nil)
        end"#,
    )
    .unwrap();
    let has_no_title: bool = env
        .eval("return C_AddOns.GetAddOnMetadata('NoSuchAddon', 'Title') == nil")
        .unwrap();
    assert_eq!(has_no_title, ACTIVE.is_examined_client());
}

/// Clean-room 413: Retail, PTR, Forever and Mists.
#[test]
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
fn metadata_lookup_keeps_the_public_keys_only() {
    let root = tempfile::tempdir().unwrap();
    let env = fixture_env(root.path());
    let toc = "## Group: Suite\n## Category: Bags\n## Author: Me\n## IconAtlas: icon\n\
        ## Title-enUS: English\n## X-Locale-enUS: here\n## X-Other-deDE: there\n\
        ## Interface: 1\n## SavedVariables: MetadataSaved\n## LoadManagers: Nobody\n";
    load_fixture_addon(&env, root.path(), "MetadataKept", toc);
    load_fixture_addon(&env, root.path(), "MetadataNoTitle", "## X-Only: 1\n");
    env.exec(
        r#"
        local get = C_AddOns.GetAddOnMetadata
        for field, value in pairs({Group = "Suite", group = "Suite", Category = "Bags",
            Author = "Me", IconAtlas = "icon", Title = "English", ["X-Locale"] = "here"}) do
            assert(get("MetadataKept", field) == value, field)
        end
        for _, field in ipairs({"Interface", "SavedVariables", "LoadManagers", "X-Other",
            "X-Other-deDE", "Title-enUS", "Version"}) do
            assert(get("MetadataKept", field) == nil, field)
        end
        assert(get("MetadataNoTitle", "Title") == "MetadataNoTitle")
        local usage = "Usage: local value = C_AddOns.GetAddOnMetadata(name, variable)"
        for _, call in ipairs({function() get() end, function() get("MetadataKept") end}) do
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
