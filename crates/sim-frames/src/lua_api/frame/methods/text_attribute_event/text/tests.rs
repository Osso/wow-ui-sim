use super::prepare_stripped_text;
use crate::widget::WidgetType;

#[test]
fn prepare_stripped_text_uses_html_stripping_for_simple_html() {
    let stripped = prepare_stripped_text(
        WidgetType::SimpleHTML,
        Some("<p>Hello <b>World</b></p>".to_string()),
    );
    assert_eq!(stripped.as_deref(), Some("Hello World"));
}

#[test]
fn prepare_stripped_text_uses_wow_markup_stripping_for_font_strings() {
    let stripped = prepare_stripped_text(
        WidgetType::FontString,
        Some("|cff00ff00Hello|r".to_string()),
    );
    assert_eq!(stripped.as_deref(), Some("Hello"));
}

#[test]
fn stripped_text_preserves_nil_empty_unicode_and_embedded_nul() {
    for widget_type in [WidgetType::FontString, WidgetType::SimpleHTML] {
        assert_eq!(prepare_stripped_text(widget_type, None), None);
        assert_eq!(
            prepare_stripped_text(widget_type, Some(String::new())),
            Some(String::new())
        );
        let original = "|cff00ff00é猫|r\0tail".to_string();
        let stripped = prepare_stripped_text(widget_type, Some(original.clone()));
        assert_eq!(stripped.as_deref(), Some("é猫\0tail"));
        assert_eq!(original, "|cff00ff00é猫|r\0tail");
    }
}
