//! Patch 12.1.7 TOC regression consumers; original fixture provenance lives beside the bytes.

#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

use std::path::{Path, PathBuf};
use wow_ui_sim::client_profile::{ACTIVE, ACTIVE_INTERFACE_VERSION, ClientProfile};
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

fn write_addon(root: &Path, contents: &str) -> PathBuf {
    let addon = root.join("Blizzard_LoadLocale");
    std::fs::create_dir_all(&addon).unwrap();
    std::fs::write(addon.join("Blizzard_LoadLocale.toc"), contents).unwrap();
    addon
}

#[test]
fn p1217_selected_interface_is_visible_to_addons() {
    let expected = match ACTIVE {
        ClientProfile::Ptr => 120107,
        ClientProfile::WowForever => 16001,
        _ => ACTIVE_INTERFACE_VERSION,
    };
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(
        env.eval::<i64>("return select(4, GetBuildInfo())").unwrap(),
        i64::from(expected)
    );
    assert_eq!(ACTIVE.interface_version(), expected);
}

#[test]
#[cfg(feature = "client-ptr")]
fn p1217_selected_interface_admits_current_addon() {
    use wow_ui_sim::toc::TocFile;

    let expected = 120107;
    let addon = tempfile::tempdir().unwrap();
    let toc = TocFile::parse(addon.path(), &format!("## Interface: {expected}\n"));
    assert!(toc.supports_interface_version(ACTIVE_INTERFACE_VERSION));
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
#[test]
fn secure_dependency_reuses_the_session_text_locale_and_first_parse() {
    let env = WowLuaEnv::new().unwrap();
    let root = tempfile::tempdir().unwrap();
    let dep = write_addon(root.path(), "[TextLocale].lua\n");
    let toc = find_toc_file(&dep).unwrap();
    std::fs::write(dep.join("deDE.lua"), "dependencyLocale = 'deDE'").unwrap();
    std::fs::write(dep.join("enUS.lua"), "dependencyLocale = 'enUS'").unwrap();
    env.state()
        .borrow_mut()
        .set_toc_locale(wow_ui_sim::toc::TocLocale::new("deDE", "EU"));
    let first = load_addon(&env.loader_env(), &toc).unwrap();
    assert!(first.warnings.is_empty(), "{:?}", first.warnings);
    env.exec(
        "assert(dependencyLocale == 'deDE' and rawget(__secureenv, 'dependencyLocale') == nil)",
    )
    .unwrap();
    std::fs::write(&toc, "enUS.lua\n").unwrap();
    let path = write_secure_locale_probe(root.path());
    let second = load_addon(&env.loader_env(), &path).unwrap();
    assert!(second.warnings.is_empty(), "{:?}", second.warnings);
    env.exec("assert(rawget(__secureenv, 'observedLocale') == 'deDE')")
        .unwrap();
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn write_secure_locale_probe(root: &Path) -> PathBuf {
    let consumer = root.join("SecureLocaleProbe");
    std::fs::create_dir(&consumer).unwrap();
    let path = consumer.join("SecureLocaleProbe.toc");
    std::fs::write(
        &path,
        "## UseSecureEnvironment: 1\n## Dependencies: Blizzard_LoadLocale\nRead.lua\n",
    )
    .unwrap();
    std::fs::write(
        consumer.join("Read.lua"),
        "observedLocale = rawget(_G, 'dependencyLocale')",
    )
    .unwrap();
    path
}

const METADATA_TOC: &str = r#"## Title: Original title
## X-Probe: previous
## Dependencies: Stable
## Notes: conditional [AllowLoadGameType mainline]
## X-Conditional: allowed [AllowLoadGameType mainline]
## X-Conditional: excluded [AllowLoadGameType vanilla]
## X-Later: before
## X-Probe: bad[Game]
## Title: bad[Family]
## Dependencies: Phantom[TextLocale]
## OptionalDeps: Phantom[RegionalTextLocale]
## X-OnlyVariable: [RegionalTextLocale]
## X-Later: after [AllowLoadGameType mainline]
[Family]\[Game]\[TextLocale].lua
"#;

fn metadata_dirs() -> (&'static str, &'static str) {
    let family = if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        "Mainline"
    } else {
        "Classic"
    };
    let game = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => "Standard",
        ClientProfile::WowForever => "Camelot",
        ClientProfile::Wrath => "Wrath",
        ClientProfile::Mists => "Mists",
        ClientProfile::Era | ClientProfile::Anniversary => "Vanilla",
    };
    (family, game)
}

fn write_metadata_addon(root: &Path) -> PathBuf {
    let addon = write_addon(root, METADATA_TOC);
    let (family, game) = metadata_dirs();
    let files = addon.join(family).join(game);
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("enUS.lua"), "TOC_FILE_VARIABLES_LOADED = true").unwrap();
    addon
}

type LoadedMetadata = (String, String, String, bool, String);

/// PTR ignores a line with a variable. The other examined clients replace the known variables and
/// keep no dependency keys (clean-room 413). Era, Anniversary and Wrath keep each line as it is.
fn expected_metadata() -> LoadedMetadata {
    let (family, game) = metadata_dirs();
    let (probe, title, dependencies, optional) = if ACTIVE == ClientProfile::Ptr {
        (
            "previous".into(),
            "Original title".into(),
            "Stable",
            "<absent>",
        )
    } else if ACTIVE.is_examined_client() {
        let dependencies = "Stable,PhantomenUS";
        (
            format!("bad{game}"),
            format!("bad{family}"),
            dependencies,
            "<absent>",
        )
    } else {
        let dependencies = "Stable,Phantom[TextLocale]";
        let optional = "Phantom[RegionalTextLocale]";
        (
            "bad[Game]".into(),
            "bad[Family]".into(),
            dependencies,
            optional,
        )
    };
    let ignores_variables = ACTIVE == ClientProfile::Ptr;
    let (dependencies, optional) = (dependencies.into(), optional.into());
    (probe, title, dependencies, ignores_variables, optional)
}

fn assert_loaded_metadata(env: &WowLuaEnv) {
    let metadata: LoadedMetadata = env
        .eval(
            r#"
        local name = "Blizzard_LoadLocale"
        return C_AddOns.GetAddOnMetadata(name, "X-Probe"),
            C_AddOns.GetAddOnMetadata(name, "Title"),
            table.concat({C_AddOns.GetAddOnDependencies(name)}, ","),
            C_AddOns.GetAddOnMetadata(name, "X-OnlyVariable") == nil,
            C_AddOns.GetAddOnMetadata(name, "OptionalDeps") or "<absent>"
    "#,
        )
        .unwrap();
    assert_eq!(metadata, expected_metadata());
}

fn assert_conditional_metadata(env: &WowLuaEnv) {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return;
    }
    let actual: (String, String) = env
        .eval(
            r#"
            return C_AddOns.GetAddOnMetadata("Blizzard_LoadLocale", "X-Conditional"),
                C_AddOns.GetAddOnMetadata("Blizzard_LoadLocale", "X-Later")
        "#,
        )
        .unwrap();
    assert_eq!(actual, ("allowed".into(), "after".into()));
}

#[test]
fn p1217_metadata_variables_are_ignored_only_in_new_epoch() {
    let env = WowLuaEnv::new().unwrap();
    let root = tempfile::tempdir().unwrap();
    let addon = write_metadata_addon(root.path());
    let result = load_addon(&env.loader_env(), &find_toc_file(&addon).unwrap()).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 1);
    assert!(
        env.eval::<bool>("return TOC_FILE_VARIABLES_LOADED")
            .unwrap()
    );
    assert_loaded_metadata(&env);
    assert_conditional_metadata(&env);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn write_localized_file(addon: &Path, relative: &str, contents: &str) {
    let path = addon.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

/// Byte-exact LoadLocale addon with all five regional files; one TOC path
/// is shared by every session so a stale session cache cannot pass.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn write_original_loadlocale(root: &Path) -> PathBuf {
    let addon = write_addon(
        root,
        include_str!("fixtures/p1217-loadlocale/Blizzard_LoadLocale.toc"),
    );
    for locale in ["enUS", "enGB", "ptBR", "ptPT", "deDE"] {
        let bytes: &[u8] = match locale {
            "enUS" => include_bytes!("fixtures/p1217-loadlocale/enUS/LoadLocale.lua"),
            "enGB" => include_bytes!("fixtures/p1217-loadlocale/enGB/LoadLocale.lua"),
            "ptBR" => include_bytes!("fixtures/p1217-loadlocale/ptBR/LoadLocale.lua"),
            "ptPT" => include_bytes!("fixtures/p1217-loadlocale/ptPT/LoadLocale.lua"),
            _ => include_bytes!("fixtures/p1217-loadlocale/deDE/LoadLocale.lua"),
        };
        let bytes = std::str::from_utf8(bytes).unwrap();
        write_localized_file(&addon, &format!("{locale}/LoadLocale.lua"), bytes);
    }
    addon
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn load_in_session(
    addon: &Path,
    text_locale: &str,
    region: &str,
) -> (WowLuaEnv, wow_ui_sim::loader::LoadResult) {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .set_toc_locale(wow_ui_sim::toc::TocLocale::new(text_locale, region));
    let result = load_addon(&env.loader_env(), &find_toc_file(addon).unwrap()).unwrap();
    (env, result)
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn assert_original_loadlocale(
    env: &WowLuaEnv,
    result: &wow_ui_sim::loader::LoadResult,
    expected: &str,
) {
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 1);
    let others: Vec<&str> = ["enUS", "enGB", "ptBR", "ptPT", "deDE"]
        .into_iter()
        .filter(|locale| *locale != expected)
        .collect();
    let absent = others
        .iter()
        .map(|locale| format!("LOCALE_{locale} == nil"))
        .collect::<Vec<_>>()
        .join(" and ");
    let source = format!("return UI_LOCALE, LOCALE_{expected} == true and {absent}");
    assert_eq!(
        env.eval::<(String, bool)>(&source).unwrap(),
        (expected.into(), true)
    );
}

/// Default US selector is preserved: no `set_toc_locale` call at all.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_original_loadlocale_default_us_consumer() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_original_loadlocale(root.path());
    let env = WowLuaEnv::new().unwrap();
    let result = load_addon(&env.loader_env(), &find_toc_file(&addon).unwrap()).unwrap();
    assert_original_loadlocale(&env, &result, "enUS");
}

#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_reload_rereads_toc_with_the_same_locale() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_addon(root.path(), "first.lua\n");
    write_localized_file(&addon, "first.lua", "FIRST_PARSE = true");
    let (mut env, first) = load_in_session(&addon, "ptBR", "EU");
    assert!(first.warnings.is_empty());
    assert!(env.eval::<bool>("return FIRST_PARSE").unwrap());
    let updated = write_original_loadlocale(root.path());
    env.set_reload_loader(move |env, _| {
        let toc = find_toc_file(&updated).unwrap();
        let result = load_addon(&env.loader_env(), &toc).unwrap();
        assert_original_loadlocale(env, &result, "ptPT");
        Ok(())
    });
    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    assert!(
        env.eval::<bool>("return FIRST_PARSE == nil and UI_LOCALE == 'ptPT'")
            .unwrap()
    );
}

/// US/EU x en/pt matrix plus deDE unchanged, each in a distinct session
/// over the same TOC path so a cached parse cannot hide locale selection.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_original_loadlocale_regional_matrix() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_original_loadlocale(root.path());
    let cases: [(&str, &str, &str); 5] = [
        ("enUS", "US", "enUS"),
        ("enUS", "EU", "enGB"),
        ("ptBR", "US", "ptBR"),
        ("ptBR", "EU", "ptPT"),
        ("deDE", "EU", "deDE"),
    ];
    for (text_locale, region, expected) in cases {
        let (env, result) = load_in_session(&addon, text_locale, region);
        assert_original_loadlocale(&env, &result, expected);
    }
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn write_text_vs_regional_addon(root: &Path) -> PathBuf {
    let addon = write_addon(
        root,
        "text\\[TextLocale].lua\nregional\\[RegionalTextLocale].lua\n",
    );
    write_localized_file(&addon, "text/enUS.lua", "REGIONAL_PROBE = 'text-enUS'");
    write_localized_file(
        &addon,
        "regional/enGB.lua",
        "REGIONAL_PROBE = REGIONAL_PROBE .. ',regional-enGB'",
    );
    write_localized_file(
        &addon,
        "regional/enUS.lua",
        "REGIONAL_PROBE = REGIONAL_PROBE .. ',regional-enUS'",
    );
    addon
}

/// Configured `[TextLocale]` stays the configured spelling while
/// `[RegionalTextLocale]` maps enUS/EU to enGB in the same TOC.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_text_and_regional_placeholders_differ_in_toc() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_text_vs_regional_addon(root.path());
    let (env, result) = load_in_session(&addon, "enUS", "EU");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 2);
    assert_eq!(
        env.eval::<String>("return REGIONAL_PROBE").unwrap(),
        "text-enUS,regional-enGB"
    );
    let (env, result) = load_in_session(&addon, "enUS", "US");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 2);
    assert_eq!(
        env.eval::<String>("return REGIONAL_PROBE").unwrap(),
        "text-enUS,regional-enUS"
    );
}

/// deDE configured text loads its own file and retains its spelling as
/// the regional value in both regions (no invented regional variant).
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_text_and_regional_placeholders_keep_dede_spelling() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_addon(
        root.path(),
        "text\\[TextLocale].lua\nregional\\[RegionalTextLocale].lua\n",
    );
    write_localized_file(&addon, "text/deDE.lua", "REGIONAL_PROBE = 'text-deDE'");
    write_localized_file(
        &addon,
        "regional/deDE.lua",
        "REGIONAL_PROBE = REGIONAL_PROBE .. ',regional-deDE'",
    );
    for region in ["US", "EU"] {
        let (env, result) = load_in_session(&addon, "deDE", region);
        assert!(result.warnings.is_empty(), "{:?}", result.warnings);
        assert_eq!(result.lua_files, 2);
        assert_eq!(
            env.eval::<String>("return REGIONAL_PROBE").unwrap(),
            "text-deDE,regional-deDE"
        );
    }
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn write_xml_locale_addon(root: &Path) -> PathBuf {
    let addon = write_addon(root, "Locale.xml\n");
    write_localized_file(
        &addon,
        "Locale.xml",
        r#"<Ui><Script file="enUS.lua [AllowLoadTextLocale enUS]"/><Script file="enGB.lua [AllowLoadTextLocale enGB]"/><Script file="deDE.lua [AllowLoadTextLocale deDE]"/><Include file="enUS.xml [AllowLoadTextLocale enUS]"/><Include file="enGB.xml [AllowLoadTextLocale enGB]"/></Ui>"#,
    );
    write_localized_file(&addon, "enUS.lua", "XML_REGIONAL_PROBE = 'script-enUS'");
    write_localized_file(&addon, "enGB.lua", "XML_REGIONAL_PROBE = 'script-enGB'");
    write_localized_file(&addon, "deDE.lua", "XML_REGIONAL_PROBE = 'script-deDE'");
    write_localized_file(
        &addon,
        "enUS.xml",
        r#"<Ui><Script>XML_REGIONAL_PROBE = XML_REGIONAL_PROBE .. ',include-enUS'</Script></Ui>"#,
    );
    write_localized_file(
        &addon,
        "enGB.xml",
        r#"<Ui><Script>XML_REGIONAL_PROBE = XML_REGIONAL_PROBE .. ',include-enGB'</Script></Ui>"#,
    );
    addon
}

/// XML Include/Script selection follows the configured text locale:
/// enUS/EU still selects enUS XML files, never the regional enGB file.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_xml_locale_gate_uses_configured_text_locale() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_xml_locale_addon(root.path());
    let (env, result) = load_in_session(&addon, "enUS", "EU");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        env.eval::<String>("return XML_REGIONAL_PROBE").unwrap(),
        "script-enUS,include-enUS"
    );
    let (env, result) = load_in_session(&addon, "enGB", "EU");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        env.eval::<String>("return XML_REGIONAL_PROBE").unwrap(),
        "script-enGB,include-enGB"
    );
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn write_annotated_regional_addon(root: &Path) -> PathBuf {
    let addon = write_addon(
        root,
        "annotated\\[TextLocale].lua [AllowLoadTextLocale enUS]\nregional\\[RegionalTextLocale].lua\n",
    );
    write_localized_file(
        &addon,
        "annotated/enUS.lua",
        "ANNOTATED_PROBE = 'annotated-enUS'",
    );
    write_localized_file(
        &addon,
        "regional/enGB.lua",
        "ANNOTATED_PROBE = (ANNOTATED_PROBE and ANNOTATED_PROBE .. ',' or '') .. 'regional-enGB'",
    );
    write_localized_file(
        &addon,
        "regional/enUS.lua",
        "ANNOTATED_PROBE = 'regional-enUS'",
    );
    addon
}

/// TOC file annotations gate on the configured text locale while the
/// regional placeholder in the same TOC maps by region.
#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn p1217_toc_locale_annotation_uses_configured_text_locale() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_annotated_regional_addon(root.path());
    let (env, result) = load_in_session(&addon, "enUS", "EU");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 2);
    assert_eq!(
        env.eval::<String>("return ANNOTATED_PROBE").unwrap(),
        "annotated-enUS,regional-enGB"
    );
    let (env, result) = load_in_session(&addon, "enGB", "EU");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(result.lua_files, 1);
    assert_eq!(
        env.eval::<String>("return ANNOTATED_PROBE").unwrap(),
        "regional-enGB"
    );
}

/// Retail keeps its epoch without the regional capability: the original
/// TOC placeholder stays literal, misses its file, and publishes nothing.
#[test]
#[cfg(feature = "client-retail")]
fn p1217_retail_does_not_expand_regional_text_locale() {
    let root = tempfile::tempdir().unwrap();
    let addon = write_original_loadlocale(root.path());
    let env = WowLuaEnv::new().unwrap();
    // shared_bootstrap.lua initializes UI_LOCALE before any addon runs.
    env.exec("assert(UI_LOCALE == 'enUS'); UI_LOCALE = 'before-load'")
        .unwrap();
    env.state()
        .borrow_mut()
        .set_toc_locale(wow_ui_sim::toc::TocLocale::new("enUS", "EU"));
    let result = load_addon(&env.loader_env(), &find_toc_file(&addon).unwrap()).unwrap();
    assert_eq!(result.lua_files, 0);
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    assert!(
        result.warnings[0].contains("[RegionalTextLocale]"),
        "{:?}",
        result.warnings
    );
    assert_eq!(
        env.eval::<(bool, bool, bool, bool, bool, bool)>(
            "return UI_LOCALE == 'before-load', LOCALE_enUS == nil, LOCALE_enGB == nil, LOCALE_ptBR == nil, LOCALE_ptPT == nil, LOCALE_deDE == nil"
        )
        .unwrap(),
        (true, true, true, true, true, true)
    );
}
