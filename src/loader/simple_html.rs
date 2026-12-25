//! SimpleHTML's direct XML font roles (not child FontString widgets).
use crate::loader::error::LoadError;
use crate::loader::xml_color::widget_color;
use crate::lua_api::LoaderEnv;
use crate::widget::{FontProperties, TextJustify};
use crate::xml::{FrameChildElement, FrameXml};

pub(super) fn apply_simple_html_fonts(
    env: &LoaderEnv<'_>,
    xml: &FrameXml,
    id: u64,
) -> Result<(), LoadError> {
    if !configure_simple_html(env, id, xml.resize_to_fit_contents) {
        return Ok(());
    }
    for child in &xml.children {
        let (role, font) = match child {
            FrameChildElement::FontString(font) => ("p", font),
            FrameChildElement::FontStringHeader1(font) => ("h1", font),
            FrameChildElement::FontStringHeader2(font) => ("h2", font),
            FrameChildElement::FontStringHeader3(font) => ("h3", font),
            _ => continue,
        };
        apply_font_role(env, id, role, font)?;
    }
    Ok(())
}

fn configure_simple_html(env: &LoaderEnv<'_>, id: u64, resize_to_fit: Option<bool>) -> bool {
    let mut sim = env.state().borrow_mut();
    let Some(frame) = sim.widgets.get_mut(id) else {
        return false;
    };
    if frame.widget_type != crate::widget::WidgetType::SimpleHTML {
        return false;
    }
    if let Some(resize_to_fit) = resize_to_fit {
        let html = frame.simple_html.get_or_insert_with(Default::default);
        html.resize_to_fit_contents = resize_to_fit;
    }
    true
}

fn apply_font_role(
    env: &LoaderEnv<'_>,
    id: u64,
    role: &'static str,
    font: &crate::xml::FontStringXml,
) -> Result<(), LoadError> {
    use crate::loader::helpers::escape_lua_string;
    if let Some(inherits) = &font.inherits {
        let mut args = super::xml_lua_args::XmlLuaArgs::default();
        let code = format!(
            "{}:SetFontObject('{role}', \"{}\")",
            args.bind_frame_id(id),
            escape_lua_string(inherits)
        );
        env.exec_with_args(&code, &args.values)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
    }
    apply_role_style(env, id, role, font)
}

fn apply_role_style(
    env: &LoaderEnv<'_>,
    id: u64,
    role: &'static str,
    font: &crate::xml::FontStringXml,
) -> Result<(), LoadError> {
    let mut sim = env.state().borrow_mut();
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return Ok(());
    };
    let data = frame.simple_html.get_or_insert_with(Default::default);
    let style = data.text_styles.entry(role).or_default();
    set_font_style(style, font);
    Ok(())
}

fn set_font_style(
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
        style.explicit.insert(FontProperties::JUSTIFY_H);
    }
    if let Some(justify) = &font.justify_v {
        style.justify_v = TextJustify::from_wow_str(justify);
        style.explicit.insert(FontProperties::JUSTIFY_V);
    }
    if let Some(color) = &font.color {
        style.text_color = widget_color(color, 1.0);
        style.explicit.insert(FontProperties::TEXT_COLOR);
    }
}
