use crate::loader::xml_color::widget_color;
use crate::widget::{FontProperties, TextJustify};

pub fn set_font_style(
    style: &mut crate::lua_api::simple_html::TextStyle,
    font: &crate::xml::FontStringXml,
) {
    if let Some(path) = &font.font {
        style.font = Some(path.clone());
        style.explicit.insert(FontProperties::FONT);
    }
    if let Some(height) = font.font_height.as_ref().and_then(|height| height.value()) {
        style.font_size = height;
        style.explicit.insert(FontProperties::FONT);
    }
    if let Some(spacing) = font.spacing {
        style.spacing = spacing;
        style.explicit.insert(FontProperties::SPACING);
    }
    if let Some(justify) = &font.justify_h {
        style.justify_h = TextJustify::from_wow_str(justify);
        style.explicit.insert(FontProperties::JUSTIFICATION);
    }
    if let Some(justify) = &font.justify_v {
        style.justify_v = TextJustify::from_wow_str(justify);
        style.explicit.insert(FontProperties::JUSTIFICATION);
    }
    if let Some(color) = &font.color {
        style.text_color = widget_color(color, 1.0);
        style.explicit.insert(FontProperties::TEXT_COLOR);
    }
}
