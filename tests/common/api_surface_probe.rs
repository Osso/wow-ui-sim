//! Runtime probe helpers shared by the API-surface audit and its regression tests.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use wow_ui_sim::lua_api::WowLuaEnv;

const TEMPORARY_WORKAROUNDS: &str = "src/lua_api/workarounds/temporary";

/// Raw lookup only: namespace `__index` fallbacks record nil access and must
/// not count. The name of a declared API wrapper has the source of its original Lua function.
/// Simulator-embedded Lua closures are reported as `lua <name>`.
const RUNTIME_PROBE: &str = r#"
local report = {}

local function original_source(value)
    local info = debug.getinfo(value, "Sn")
    local original = info.what == "C" and info.name and info.name:match("^declared_lua_api:(.*)$")
    return original or info.source
end

for _, name in ipairs(__api_surface_names) do
    local namespace, member = name:match("^([^.]+)%.(.+)$")
    local root = __api_surface_secure_names[name] and __secureenv or _G
    local value
    if namespace then
        local container = rawget(root, namespace)
        value = type(container) == "table" and rawget(container, member) or nil
    else
        value = rawget(root, name)
    end
    if type(value) ~= "function" then
        table.insert(report, "missing " .. name)
    elseif original_source(value) == "=(string)" then
        table.insert(report, "lua " .. name)
    end
end
__api_surface_names, __api_surface_secure_names = nil, nil
return table.concat(report, "\n")
"#;

pub fn repo_path(relative: &str) -> PathBuf {
    Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative)
}

pub fn read_text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn files_in(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("directory entry").path())
        .collect()
}

/// Lua definitions (`function X.Name(` / `Name = function`) in temporary workarounds.
fn temporary_workaround_definitions() -> String {
    let crates = files_in(&repo_path("crates"));
    let mut paths: Vec<PathBuf> = std::iter::once(repo_path(""))
        .chain(crates)
        .map(|root| root.join(TEMPORARY_WORKAROUNDS))
        .filter(|dir| dir.is_dir())
        .flat_map(|dir| files_in(&dir))
        .collect();
    paths.sort();
    paths
        .iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext == "rs" || ext == "lua")
        })
        .map(|path| read_text(path))
        .collect::<Vec<_>>()
        .join("\n")
}

fn declares_member(line: &str, member: &str) -> bool {
    line.match_indices("function ").any(|(start, keyword)| {
        let declared = line[start + keyword.len()..]
            .split('(')
            .next()
            .unwrap_or_default();
        declared.rsplit(['.', ':']).next() == Some(member)
    })
}

fn assigns_member(line: &str, member: &str) -> bool {
    let assigned = format!("{member} = function");
    line.match_indices(&assigned).any(|(start, _)| {
        let before = line[..start].chars().next_back();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn defines_lua_function(source: &str, name: &str) -> bool {
    let member = name.rsplit('.').next().expect("member name");
    source
        .lines()
        .any(|line| assigns_member(line, member) || declares_member(line, member))
}

fn lua_string_list(names: &BTreeSet<String>, is_secure: impl Fn(&str) -> bool) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    let secure: Vec<_> = names
        .iter()
        .filter(|name| is_secure(name))
        .map(|name| format!("[{name:?}] = true"))
        .collect();
    format!(
        "__api_surface_names = {{ {} }}; __api_surface_secure_names = {{ {} }}",
        quoted.join(", "),
        secure.join(", "),
    )
}

/// Documented names without a raw runtime function (`false`), plus names whose
/// runtime function is simulator-embedded Lua defined in a temporary workaround
/// (`true`): those stubs do not count as implemented.
pub fn runtime_gaps(
    env: &WowLuaEnv,
    documented: &BTreeSet<String>,
    is_secure: impl Fn(&str) -> bool,
) -> BTreeMap<String, bool> {
    env.exec(&lua_string_list(documented, is_secure))
        .expect("publish probe names");
    let report: String = env.eval(RUNTIME_PROBE).expect("runtime surface probe");
    let workarounds = temporary_workaround_definitions();
    report
        .lines()
        .filter_map(|line| match line.split_once(' ') {
            Some(("missing", name)) => Some((name.to_owned(), false)),
            Some(("lua", name)) if defines_lua_function(&workarounds, name) => {
                Some((name.to_owned(), true))
            }
            Some(("lua", _)) => None,
            _ => panic!("unexpected probe line {line:?}"),
        })
        .collect()
}
