use sim_toc::{TocLocale, selected_file_path};

#[test]
fn region_only_changes_the_regional_placeholder() {
    for (text, region, expected) in [
        ("enUS", "US", "enUS"),
        ("enUS", "EU", "enGB"),
        ("ptBR", "US", "ptBR"),
        ("ptBR", "EU", "ptPT"),
        ("frFR", "EU", "frFR"),
    ] {
        let locale = TocLocale::new(text, region);
        assert_eq!(locale.regional_text_locale(), expected);
        let file = format!("Core.lua [AllowLoadTextLocale {text}] [Bootstrap]");
        assert_eq!(locale.selected_file_path(&file), Some("Core.lua"));
    }
}

#[test]
fn file_gates_use_the_configured_language() {
    let portuguese = TocLocale::new("ptBR", "EU");
    let allowed = "Core.lua [AllowLoadTextLocale ptBR, frFR]";
    assert_eq!(portuguese.selected_file_path(allowed), Some("Core.lua"));
    assert_eq!(
        portuguese.selected_file_path("EU.lua [AllowLoadTextLocale ptPT]"),
        None
    );
    assert_eq!(selected_file_path(allowed), None);
    assert_eq!(
        selected_file_path("US.lua [AllowLoadTextLocale enUS]"),
        Some("US.lua")
    );
}
