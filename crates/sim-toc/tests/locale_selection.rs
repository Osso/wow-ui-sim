use sim_toc::{Selection, TocFile, TocLocale, selected_file_path};
use std::path::{Path, PathBuf};

macro_rules! profile {
    ($name:ident, $expands:expr) => {
        #[derive(Clone, Debug)]
        struct $name;
        impl Selection for $name {
            type Screen = ();
            fn game_types() -> &'static [&'static str] {
                &["mainline", "standard"]
            }
            fn recognizes_camelot() -> bool {
                false
            }
            fn family_subdir() -> &'static str {
                "Mainline"
            }
            fn game_subdir() -> &'static str {
                "Standard"
            }
            fn is_variable_metadata(_: &str) -> bool {
                false
            }
            fn is_mists_game_menu_shared_file(_: &Path, _: &str) -> bool {
                false
            }
            fn expands_regional_text_locale() -> bool {
                $expands
            }
            fn permits_ptr_only() -> bool {
                false
            }
            fn is_mists() -> bool {
                false
            }
            fn is_game(_: ()) -> bool {
                true
            }
            fn is_glue(_: ()) -> bool {
                false
            }
            fn find_case_insensitive(_: &Path, _: &str) -> Option<PathBuf> {
                None
            }
            fn is_builtin_addon_folder(_: &str) -> bool {
                false
            }
        }
    };
}
profile!(Regional, true);
profile!(Plain, false);

#[test]
fn configured_text_locale_differs_from_regional_selection() {
    let contents = "locale\\[TextLocale].lua\n[RegionalTextLocale]\\LoadLocale.lua\n";
    // Portuguese on an EU region: the configured locale stays ptBR while the
    // regional placeholder resolves to ptPT.
    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        contents,
        &TocLocale::new("ptBR", "EU"),
    );
    assert_eq!(
        toc.files,
        vec![
            PathBuf::from("locale/ptBR.lua"),
            PathBuf::from("ptPT/LoadLocale.lua")
        ]
    );
    assert_eq!(toc.locale().text_locale(), "ptBR");
    assert_eq!(toc.locale().region(), "EU");
    assert_eq!(toc.locale().regional_text_locale(), "ptPT");

    // English keeps enUS as the configured locale but selects enGB in EU.
    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        contents,
        &TocLocale::new("enUS", "EU"),
    );
    assert_eq!(
        toc.files,
        vec![
            PathBuf::from("locale/enUS.lua"),
            PathBuf::from("enGB/LoadLocale.lua")
        ]
    );

    // US region: both Portuguese and English regional placeholders select the
    // US spelling, so configured and regional values coincide there.
    for (text, expected) in [("enUS", "enUS"), ("ptBR", "ptBR")] {
        let toc = TocFile::<Regional>::parse_with_locale(
            Path::new("/addons/LocaleProbe"),
            contents,
            &TocLocale::new(text, "US"),
        );
        assert_eq!(
            toc.files,
            vec![
                PathBuf::from(format!("locale/{text}.lua")),
                PathBuf::from(format!("{expected}/LoadLocale.lua"))
            ],
            "{text}/US"
        );
    }

    // Locales without a regional variant retain their configured spelling.
    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        contents,
        &TocLocale::new("frFR", "EU"),
    );
    assert_eq!(
        toc.files,
        vec![
            PathBuf::from("locale/frFR.lua"),
            PathBuf::from("frFR/LoadLocale.lua")
        ]
    );
}

#[test]
fn unsupported_regional_expansion_keeps_placeholder_unchanged() {
    let contents = "locale\\[TextLocale].lua\n[RegionalTextLocale]\\LoadLocale.lua\n";
    let toc = TocFile::<Plain>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        contents,
        &TocLocale::new("ptBR", "EU"),
    );
    // [TextLocale] still uses the configured locale; [RegionalTextLocale] is
    // not expanded by a profile without the capability.
    assert_eq!(
        toc.files,
        vec![
            PathBuf::from("locale/ptBR.lua"),
            PathBuf::from("[RegionalTextLocale]/LoadLocale.lua")
        ]
    );
}

#[test]
fn allow_load_text_locale_uses_configured_locale() {
    let contents = "Regional.lua [AllowLoadTextLocale enUS]\nPortuguese.lua [AllowLoadTextLocale ptBR, frFR]\nCore.lua\n";
    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        contents,
        &TocLocale::new("ptBR", "EU"),
    );
    assert_eq!(
        toc.files,
        vec![PathBuf::from("Portuguese.lua"), PathBuf::from("Core.lua")]
    );

    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        "## AllowLoadTextLocale: ptBR\nCore.lua\n",
        &TocLocale::new("ptBR", "EU"),
    );
    assert!(toc.allows_text_locale());
    let toc = TocFile::<Regional>::parse_with_locale(
        Path::new("/addons/LocaleProbe"),
        "## AllowLoadTextLocale: enUS\nCore.lua\n",
        &TocLocale::new("ptBR", "EU"),
    );
    assert!(!toc.allows_text_locale());
}

#[test]
fn default_locale_and_free_selection_stay_enus() {
    let default_locale = TocLocale::default();
    assert_eq!(default_locale.text_locale(), "enUS");
    assert_eq!(default_locale.region(), "US");
    assert_eq!(default_locale.regional_text_locale(), "enUS");
    assert_eq!(
        selected_file_path("core.lua [AllowLoadTextLocale enUS]"),
        Some("core.lua")
    );
    assert_eq!(
        selected_file_path("core.lua [AllowLoadTextLocale ptBR]"),
        None
    );
    let portuguese = TocLocale::new("ptBR", "US");
    assert_eq!(
        portuguese.selected_file_path("core.lua [AllowLoadTextLocale ptBR] [Bootstrap]"),
        Some("core.lua")
    );
    let toc = TocFile::<Regional>::parse(
        Path::new("/addons/LocaleProbe"),
        "[RegionalTextLocale]\\LoadLocale.lua\n",
    );
    assert_eq!(toc.files, vec![PathBuf::from("enUS/LoadLocale.lua")]);
    assert!(toc.allows_text_locale());
}
