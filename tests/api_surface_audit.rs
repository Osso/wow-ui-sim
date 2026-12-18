#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
//! Documented API surface against the runtime-registered surface after full
//! Blizzard UI startup. Contract: `docs/specs/api-surface-audit.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rilua::LuaApiMut;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const SECURE_PUBLICATION_CSV: &str = "data/secure-publication/retail-12-1-5-70688.csv";
const TEMPORARY_WORKAROUNDS: &str = "src/lua_api/workarounds/temporary";
const CATEGORIES: [&str; 2] = ["intentionally-unsupported", "not-yet"];
const WORKAROUND: &str = "not-yet: temporary Lua workaround";
// Keep secure behavior gaps listed until their original consumers have RED/GREEN proof.
const RETAIL_SECURE_CONSUMER_PROOFS: &[&str] = &[
    "C_CombatLogSecure.GetEntryCount",
    "C_PingSecure.DisplayError",
    "C_PingSecure.SendHitTestPing",
    "C_PingSecure.SendUnitPing",
    "C_SecureTransfer.AcceptTrade",
    "C_SecureTransfer.Cancel",
    "C_SecureTransfer.GetMailInfo",
    "C_SecureTransfer.GetTradePartner",
    "C_SecureTransfer.SendMail",
    "C_SecureTransfer.ShouldShowTradeOfferWarning",
    "C_WowTokenSecure.CancelRedeem",
    "C_WowTokenSecure.ConfirmBuyToken",
    "C_WowTokenSecure.ConfirmSellToken",
    "C_WowTokenSecure.GetGameTimeRedemptionInfo",
    "C_WowTokenSecure.GetPriceLockDuration",
    "C_WowTokenSecure.GetTokenCount",
    "C_WowTokenSecure.IsRedemptionStillValid",
    "C_WowTokenSecure.RedeemToken",
    "C_WowTokenSecure.RedeemTokenConfirm",
    "C_WowTokenSecure.WillKickFromWorld",
];

#[cfg(feature = "client-wowforever")]
const FOREVER_GLUE_FUNCTIONS: &[&str] = &[
    "C_GameRules.AutoConnectToGameModeRealm",
    "C_GameRules.GetGameModePromoGlobalString",
    "C_LiveEvent.OnLiveEventBannerClicked",
    "C_LiveEvent.OnLiveEventPopupClicked",
];

/// Sandbox for `Blizzard_APIDocumentationGenerated/*.lua`: each file only
/// builds a local table and passes it to `APIDocumentation:AddDocumentationTable`.
/// Value references such as `Enum.X.Y` resolve to an inert placeholder.
/// `ScriptObject` tables document widget methods, not global functions.
const DOC_COLLECTOR: &str = r#"
local placeholder, inert = {}, {}
for _, event in ipairs({ "index", "add", "sub", "mul", "div", "mod", "pow", "unm", "concat" }) do
    inert["__" .. event] = function() return placeholder end
end
setmetatable(placeholder, inert)
setmetatable(_G, { __index = function() return placeholder end })
APIDocumentation = { names = {} }
function APIDocumentation:AddDocumentationTable(doc)
    if doc.Type ~= "System" then return end
    local prefix = doc.Namespace and (doc.Namespace .. ".") or ""
    for _, entry in ipairs(doc.Functions or {}) do
        if entry.Type == "Function" then
            table.insert(self.names, prefix .. entry.Name)
        end
    end
end
"#;

/// Raw lookup only: namespace `__index` fallbacks record nil access and must
/// not count. Simulator-embedded Lua closures are reported as `lua <name>`.
const RUNTIME_PROBE: &str = r#"
local report = {}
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
    elseif debug.getinfo(value, "S").source == "=(string)" then
        table.insert(report, "lua " .. name)
    end
end
__api_surface_names, __api_surface_secure_names = nil, nil
return table.concat(report, "\n")
"#;

fn repo_path(relative: &str) -> PathBuf {
    Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative)
}

fn read_text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn documentation_files() -> Vec<PathBuf> {
    let dir = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("profile Blizzard UI cache")
        .join("Blizzard_APIDocumentationGenerated");
    let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.expect("documentation entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "lua"))
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no documentation files in {}",
        dir.display()
    );
    files
}

fn documented_functions() -> BTreeSet<String> {
    let mut lua = rilua::Lua::new().expect("documentation sandbox");
    lua.exec(DOC_COLLECTOR).expect("documentation collector");
    for path in documentation_files() {
        let source = std::fs::read(&path).expect("documentation file");
        let chunk = format!("@{}", path.display());
        lua.exec_bytes(&source, &chunk)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    }
    lua.exec("ApiSurfaceNames = table.concat(APIDocumentation.names, '\\n')")
        .expect("join documented names");
    let joined: String = lua
        .global("ApiSurfaceNames")
        .expect("documented names string");
    joined.lines().map(str::to_owned).collect()
}

/// Retail only: `_G`/namespace rows published to the native Game environment.
/// Glue-only rows do not exist in the Game environment this test inspects.
fn secure_publication_functions() -> BTreeSet<String> {
    let text = read_text(&repo_path(SECURE_PUBLICATION_CSV));
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("namespace,member,flag,context,evidence"));
    lines
        .map(|line| line.split(',').collect::<Vec<_>>())
        .filter(|fields| fields[3] != "Glue")
        .map(|fields| match fields[0] {
            "_G" => fields[1].to_owned(),
            namespace => format!("{namespace}.{}", fields[1]),
        })
        .collect()
}

fn documented_surface() -> BTreeSet<String> {
    let mut names = documented_functions();
    if ACTIVE == ClientProfile::Retail {
        names.extend(secure_publication_functions());
    }
    names
}

fn lua_string_list(names: &BTreeSet<String>) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    let secure: Vec<_> = names
        .iter()
        .filter(|name| is_audited_secure_name(name))
        .map(|name| format!("[{name:?}] = true"))
        .collect();
    format!(
        "__api_surface_names = {{ {} }}; __api_surface_secure_names = {{ {} }}",
        quoted.join(", "),
        secure.join(", "),
    )
}

fn is_audited_secure_name(name: &str) -> bool {
    match ACTIVE {
        ClientProfile::Retail => RETAIL_SECURE_CONSUMER_PROOFS.contains(&name),
        // Forever's entire PingManagerSecureDocumentation namespace is SecureOnly.
        ClientProfile::WowForever => name.starts_with("C_PingSecure."),
        _ => false,
    }
}

/// Lua definitions (`function X.Name(` / `Name = function`) in temporary workarounds.
fn temporary_workaround_definitions() -> String {
    let dir = repo_path(TEMPORARY_WORKAROUNDS);
    let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.expect("workaround").path())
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

/// Documented names without a raw runtime function (`false`), plus names whose
/// runtime function is simulator-embedded Lua defined in a temporary workaround
/// (`true`): those stubs do not count as implemented.
fn runtime_gaps(env: &WowLuaEnv, documented: &BTreeSet<String>) -> BTreeMap<String, bool> {
    env.exec(&lua_string_list(documented))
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

fn allowlist_path() -> PathBuf {
    repo_path(&format!(
        "tests/data/api_surface/{}-missing.txt",
        ACTIVE.cache_subdir()
    ))
}

/// `name # category: reason` lines, sorted and unique; `#` lines are comments.
fn read_allowlist(path: &Path) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    let mut previous = String::new();
    for line in read_text(path)
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let (name, category) = line
            .split_once(" # ")
            .unwrap_or_else(|| panic!("no category: {line}"));
        let known = CATEGORIES.iter().any(|known| category.starts_with(known));
        assert!(
            known,
            "unknown category in {line:?}; use one of {CATEGORIES:?}"
        );
        assert!(
            previous.as_str() < name,
            "{} is not sorted/unique at {name}",
            path.display()
        );
        previous = name.to_owned();
        entries.insert(name.to_owned(), category.to_owned());
    }
    entries
}

fn suggested_entry(name: &str, workaround: bool) -> String {
    let category = if workaround { WORKAROUND } else { "not-yet" };
    format!("{name} # {category}")
}

/// Gap names whose allowlist label disagrees with the runtime workaround flag.
fn mislabelled(gaps: &BTreeMap<String, bool>, allowlist: &BTreeMap<String, String>) -> Vec<String> {
    gaps.iter()
        .filter(|(name, workaround)| {
            let label = allowlist.get(*name);
            label.is_some_and(|label| label.starts_with(WORKAROUND) != **workaround)
        })
        .map(|(name, workaround)| suggested_entry(name, *workaround))
        .collect()
}

fn assert_allowlist_matches(gaps: &BTreeMap<String, bool>, path: &Path) {
    let allowlist = read_allowlist(path);
    let unlisted: Vec<String> = gaps
        .iter()
        .filter(|(name, _)| !allowlist.contains_key(*name))
        .map(|(name, workaround)| suggested_entry(name, *workaround))
        .collect();
    let stale: Vec<&str> = allowlist
        .keys()
        .filter(|name| !gaps.contains_key(*name))
        .map(String::as_str)
        .collect();
    let relabel = mislabelled(gaps, &allowlist);
    assert!(
        unlisted.is_empty() && stale.is_empty() && relabel.is_empty(),
        "{}\n{} documented names missing and not allowlisted:\n{}\n{} stale entries (now present or undocumented):\n{}\n{} entries to relabel:\n{}",
        path.display(),
        unlisted.len(),
        unlisted.join("\n"),
        stale.len(),
        stale.join("\n"),
        relabel.len(),
        relabel.join("\n"),
    );
}

prefork_full_ui_case! {
fn documented_api_surface_matches_allowlist(env: &WowLuaEnv) {
    let gaps = audit_screen_surfaces(env, documented_surface());
    assert_allowlist_matches(&gaps, &allowlist_path());
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_documented_api_surface_matches_allowlist() {
    crate::common::with_timeout(120, || {
        let env = WowLuaEnv::new().expect("create Forever Lua environment");
        crate::common::load_game_startup_inventory(&env);
        env.sync_addon_names_to_lua();
        env.apply_post_load_workarounds();
        let game = wow_ui_sim::screen::ScreenKind::Game;
        wow_ui_sim::startup::fire_startup_events_for_screen(&env, game);
        documented_api_surface_matches_allowlist::run(&env);
    });
}

#[cfg(feature = "client-wowforever")]
fn audit_screen_surfaces(
    env: &WowLuaEnv,
    mut documented: BTreeSet<String>,
) -> BTreeMap<String, bool> {
    use wow_ui_sim::screen::ScreenKind;
    let glue: BTreeSet<_> = FOREVER_GLUE_FUNCTIONS
        .iter()
        .filter_map(|name| documented.take(*name))
        .collect();
    let mut gaps = runtime_gaps(env, &documented);
    env.set_screen_mode(ScreenKind::CharacterSelect);
    gaps.extend(runtime_gaps(env, &glue));
    env.set_screen_mode(ScreenKind::Game);
    gaps
}

#[cfg(not(feature = "client-wowforever"))]
fn audit_screen_surfaces(
    env: &WowLuaEnv,
    mut documented: BTreeSet<String>,
) -> BTreeMap<String, bool> {
    // MacroExecutionManager captures and removes this function before world entry.
    let setter = documented
        .take("C_Macro.SetMacroExecuteLineCallback")
        .expect("documented boot setter");
    let mut gaps = runtime_gaps(env, &documented);
    let boot = WowLuaEnv::new().expect("create Retail environment before addon load");
    gaps.extend(runtime_gaps(&boot, &BTreeSet::from([setter])));
    gaps
}
