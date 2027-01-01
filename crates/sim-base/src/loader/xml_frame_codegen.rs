use super::helpers::escape_lua_string;
use crate::xml::values::{self, XmlValue};

/// Append SetAttribute calls for `<Attributes>` XML elements.
pub fn append_xml_attributes_code(
    lua_code: &mut String,
    frame: &crate::xml::FrameXml,
    method: &str,
) {
    let Some(attributes) = frame.xml_attributes() else {
        return;
    };
    for entry in &attributes.entries {
        if let Some(value) = values::attribute(entry) {
            lua_code.push_str(&format!(
                "\n        frame:{method}(\"{}\", {})",
                escape_lua_string(&entry.name),
                lua_expression(&value)
            ));
        }
    }
}

pub fn lua_expression(value: &XmlValue<'_>) -> String {
    let quoted = |text: &str| format!("\"{}\"", escape_lua_string(text));
    match value {
        XmlValue::Nil => "nil".to_string(),
        XmlValue::Number(number) => number.to_string(),
        XmlValue::Boolean(boolean) => boolean.to_string(),
        XmlValue::Text(text) => quoted(text),
        XmlValue::Global(path) => format!("__wow_xml_global({})", quoted(path)),
        XmlValue::Local(path) => format!("__wow_xml_lookup_local({})", quoted(path)),
    }
}
