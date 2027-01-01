#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
//! Documented API surface against the runtime-registered surface after full
//! Blizzard UI startup. Contract: `docs/specs/api-surface-audit.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::common::api_surface_probe::{read_text, repo_path, runtime_gaps};
use rilua::LuaApiMut;
use sim_data_profile::api_profile::API_NAMES;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const SECURE_PUBLICATION_CSV: &str = "data/secure-publication/retail-12-1-5-70688.csv";
const CATEGORIES: [&str; 3] = ["intentionally-unsupported", "not-yet", NOT_IN_CLIENT];
/// A clean-room answer shows that the examined client does not have the name. Never register it.
const NOT_IN_CLIENT: &str = "documented by Blizzard, not in the client";
/// Publication flags of a name that the client registers in the secure environment only.
const SECURE_ONLY_FLAGS: [&str; 2] = ["2", "6"];
const WORKAROUND: &str = "not-yet: temporary Lua workaround";
/// Reason text of a name that only the wowless table of the later Forever build 71427 has.
/// The documentation of the pinned build 70707 does not prove it.
const WOWLESS_ONLY: &str = "wowless 71427 only";
/// Documented namespaces that are only in the secure environment and that EnvironmentCleanup.lua
/// does not list. The audit reads their members there.
const SECURE_NAMESPACES: &[&str] = &["C_CombatLogSecure", "C_PingSecure", "C_UnitAurasPrivate"];

/// The census rows of these `C_CombatLog` names are wrong: only `C_CombatLogSecure` has them
/// (clean room answer 311, C).
const SECURE_COMBAT_LOG_MEMBERS: &[&str] = &[
    "AddEventFilter",
    "ClearEventFilters",
    "GetCurrentEntryInfo",
    "GetCurrentEventInfo",
    "GetEntryCount",
    "SeekToNewestEntry",
    "SeekToPreviousEntry",
    "ShouldShowCurrentEntry",
];

/// Functions that the stock startup code removes from `_G` after it takes them. The client has them
/// nowhere after that, so the audit reads them before the addons load.
const STARTUP_FUNCTIONS: [&str; 2] = [
    "C_Macro.SetMacroExecuteLineCallback",
    "loadstring_untainted",
];

/// Functions that only the Glue screens have. The audit reads them on Character Select.
const GLUE_FUNCTIONS: &[&str] = &[
    #[cfg(feature = "client-wowforever")]
    "C_GameRules.AutoConnectToGameModeRealm",
    #[cfg(feature = "client-wowforever")]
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
APIDocumentation = { names = {}, secure = {} }
function APIDocumentation:AddDocumentationTable(doc)
    if doc.Type ~= "System" then return end
    for _, entry in ipairs(doc.Functions or {}) do
        if entry.Type == "Function" then
            -- A function can have another namespace than its system; an empty one is `_G`.
            local namespace = entry.Namespace or doc.Namespace or ""
            local name = (namespace ~= "" and namespace .. "." or "") .. entry.Name
            table.insert(self.names, name)
            if (entry.Environment or doc.Environment) == "SecureOnly" then
                table.insert(self.secure, name)
            end
        end
    end
end
"#;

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

/// The documented names, and those of them that only the secure environment has.
fn documented_functions() -> (BTreeSet<String>, BTreeSet<String>) {
    let mut lua = rilua::Lua::new().expect("documentation sandbox");
    lua.exec(DOC_COLLECTOR).expect("documentation collector");
    for path in documentation_files() {
        let source = std::fs::read(&path).expect("documentation file");
        let chunk = format!("@{}", path.display());
        lua.exec_bytes(&source, &chunk)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    }
    let mut names_of = |list: &str| -> BTreeSet<String> {
        lua.exec(&format!(
            "ApiSurfaceNames = table.concat(APIDocumentation.{list}, '\\n')"
        ))
        .expect("join documented names");
        let joined: String = lua
            .global("ApiSurfaceNames")
            .expect("documented names string");
        joined.lines().map(str::to_owned).collect()
    };
    (names_of("names"), names_of("secure"))
}

/// Retail only: `_G`/namespace rows published to the native Game environment.
/// Glue-only rows do not exist in the Game environment this test inspects.
/// The second set has the rows with a flag that publishes to the secure environment only.
fn secure_publication_functions() -> (BTreeSet<String>, BTreeSet<String>) {
    let text = read_text(&repo_path(SECURE_PUBLICATION_CSV));
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("namespace,member,flag,context,evidence"));
    let mut secure = BTreeSet::new();
    let names = lines
        .map(|line| line.split(',').collect::<Vec<_>>())
        .filter(|fields| fields[3] != "Glue")
        .filter(|fields| {
            fields[0] != "C_CombatLog" || !SECURE_COMBAT_LOG_MEMBERS.contains(&fields[1])
        })
        .map(|fields| {
            let name = match fields[0] {
                "_G" => fields[1].to_owned(),
                namespace => format!("{namespace}.{}", fields[1]),
            };
            if SECURE_ONLY_FLAGS.contains(&fields[2]) {
                secure.insert(name.clone());
            }
            name
        })
        .collect();
    (names, secure)
}

/// The names to check, those of them that only the secure environment has, and those that only
/// the wowless table has.
struct AuditedSurface {
    names: BTreeSet<String>,
    secure: BTreeSet<String>,
    wowless_only: BTreeSet<String>,
}

fn audited_surface() -> AuditedSurface {
    let (mut names, mut secure) = documented_functions();
    let mut wowless_only = BTreeSet::new();
    match ACTIVE {
        ClientProfile::Retail => {
            let (published, secure_only) = secure_publication_functions();
            names.extend(published);
            secure.extend(secure_only);
        }
        ClientProfile::WowForever => {
            let table = API_NAMES.iter().map(|name| (*name).to_owned());
            wowless_only = table.filter(|name| !names.contains(name)).collect();
            names.extend(wowless_only.iter().cloned());
        }
        _ => {}
    }
    AuditedSurface {
        names,
        secure,
        wowless_only,
    }
}

/// Globals and namespaces that the stock `EnvironmentCleanup.lua` of this client sets to nil in
/// `_G`. After startup the client has them only in the secure environment.
fn cleanup_removed_names() -> BTreeSet<String> {
    let addon = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("profile Blizzard UI cache")
        .join("Blizzard_EnvironmentCleanup");
    let toc = wow_ui_sim::loader::find_toc_file(&addon).expect("EnvironmentCleanup TOC");
    let toc = wow_ui_sim::toc::TocFile::from_file(&toc).expect("parse EnvironmentCleanup TOC");
    let removed: BTreeSet<String> = toc
        .file_paths()
        .iter()
        .flat_map(|path| removed_names(&read_text(path)))
        .collect();
    assert!(!removed.is_empty(), "no names in {}", addon.display());
    removed
}

/// The names of a file that has only comments and `name = nil;` lines.
fn removed_names(source: &str) -> Vec<String> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("--"))
        .map(|line| {
            line.trim_end_matches(';')
                .strip_suffix(" = nil")
                .unwrap_or_else(|| panic!("not a removal: {line}"))
                .to_owned()
        })
        .collect()
}

fn is_audited_secure_name(removed: &BTreeSet<String>, name: &str) -> bool {
    let root = name.split('.').next().expect("root of the name");
    let secure_namespaces = match ACTIVE {
        ClientProfile::Retail | ClientProfile::WowForever => SECURE_NAMESPACES,
        _ => &[],
    };
    removed.contains(root) || secure_namespaces.contains(&root)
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

fn suggested_entry(name: &str, workaround: bool, wowless_only: bool) -> String {
    match (workaround, wowless_only) {
        (true, true) => format!("{name} # {WORKAROUND}; {WOWLESS_ONLY}"),
        (true, false) => format!("{name} # {WORKAROUND}"),
        (false, true) => format!("{name} # not-yet: {WOWLESS_ONLY}"),
        (false, false) => format!("{name} # not-yet"),
    }
}

/// Gap names whose allowlist label disagrees with the runtime workaround flag or the source.
fn mislabelled(
    gaps: &BTreeMap<String, bool>,
    wowless_only: &BTreeSet<String>,
    allowlist: &BTreeMap<String, String>,
) -> Vec<String> {
    gaps.iter()
        .filter(|(name, workaround)| {
            let label = allowlist.get(*name);
            label.is_some_and(|label| {
                if label.starts_with(NOT_IN_CLIENT) {
                    return false;
                }
                label.starts_with(WORKAROUND) != **workaround
                    || label.ends_with(WOWLESS_ONLY) != wowless_only.contains(*name)
            })
        })
        .map(|(name, workaround)| suggested_entry(name, *workaround, wowless_only.contains(name)))
        .collect()
}

fn assert_allowlist_matches(
    gaps: &BTreeMap<String, bool>,
    wowless_only: &BTreeSet<String>,
    path: &Path,
) {
    let allowlist = read_allowlist(path);
    let unlisted: Vec<String> = gaps
        .iter()
        .filter(|(name, _)| !allowlist.contains_key(*name))
        .map(|(name, workaround)| suggested_entry(name, *workaround, wowless_only.contains(name)))
        .collect();
    let stale: Vec<&str> = allowlist
        .keys()
        .filter(|name| !gaps.contains_key(*name))
        .map(String::as_str)
        .collect();
    let relabel = mislabelled(gaps, wowless_only, &allowlist);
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
    let surface = audited_surface();
    let gaps = audit_screen_surfaces(env, &surface);
    assert_allowlist_matches(&gaps, &surface.wowless_only, &allowlist_path());
}
}

/// The stock file decides which names the audit reads in the secure environment.
#[test]
fn names_that_the_client_removes_from_the_public_environment_are_secure() {
    let removed = cleanup_removed_names();
    let is_secure = |name| is_audited_secure_name(&removed, name);
    assert!(is_secure("C_StoreSecure.GetProductList"));
    assert!(is_secure("C_WowTokenSecure.RedeemToken"));
    assert!(is_secure("CreateForbiddenFrame"));
    assert!(!is_secure("C_Timer.After"));
    assert!(!is_secure("CreateFrame"));
}

/// A list reader must see which rows the pinned build does not prove.
#[test]
fn a_row_without_its_source_text_is_relabelled() {
    let gaps = BTreeMap::from([("Proven".to_owned(), false), ("Question".to_owned(), false)]);
    let wowless_only = BTreeSet::from(["Question".to_owned()]);
    let rows = |proven: &str, question: &str| {
        BTreeMap::from([
            ("Proven".to_owned(), proven.to_owned()),
            ("Question".to_owned(), question.to_owned()),
        ])
    };
    let right = rows("not-yet", "not-yet: wowless 71427 only");
    assert!(mislabelled(&gaps, &wowless_only, &right).is_empty());
    let swapped = rows("not-yet: wowless 71427 only", "not-yet");
    assert_eq!(
        mislabelled(&gaps, &wowless_only, &swapped),
        ["Proven # not-yet", "Question # not-yet: wowless 71427 only"]
    );
    let answered = rows(
        "not-yet",
        "documented by Blizzard, not in the client (answer 434)",
    );
    assert!(mislabelled(&gaps, &wowless_only, &answered).is_empty());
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

fn audit_screen_surfaces(env: &WowLuaEnv, surface: &AuditedSurface) -> BTreeMap<String, bool> {
    use wow_ui_sim::screen::ScreenKind;
    let mut documented = surface.names.clone();
    let startup: BTreeSet<_> = STARTUP_FUNCTIONS
        .iter()
        .map(|name| documented.take(*name).expect("documented startup function"))
        .collect();
    let glue: BTreeSet<_> = GLUE_FUNCTIONS
        .iter()
        .filter_map(|name| documented.take(*name))
        .collect();
    let removed = cleanup_removed_names();
    let is_secure =
        |name: &str| surface.secure.contains(name) || is_audited_secure_name(&removed, name);
    let mut gaps = runtime_gaps(env, &documented, is_secure);
    env.set_screen_mode(ScreenKind::CharacterSelect);
    gaps.extend(runtime_gaps(env, &glue, is_secure));
    env.set_screen_mode(ScreenKind::Game);
    let boot = WowLuaEnv::new().expect("create environment before addon load");
    gaps.extend(runtime_gaps(&boot, &startup, |_| false));
    gaps
}
