//! Instance identities passed to generated XML Lua as data, never source text.

use super::helpers::generate_set_point_code_with_refs;
use crate::lua_api::loader_env::GeneratedChunkArg;

#[derive(Default)]
pub(super) struct XmlLuaArgs {
    pub values: Vec<GeneratedChunkArg>,
}

impl XmlLuaArgs {
    /// Seed the XML-wrapper evaluate slot so script-bearing chunks bind
    /// it as a local (scoped fenvs have no `debug`). No-op on non-native
    /// profiles, where the prelude is empty and no slot is needed.
    pub fn seed_xml_wrapper_evaluate(&mut self) {
        if crate::loader::helpers::uses_native_xml_wrapper_text() {
            self.values.push(GeneratedChunkArg::XmlWrapperEvaluate);
        }
    }

    fn positional_count(&self) -> usize {
        self.values
            .iter()
            .filter(|arg| !matches!(arg, GeneratedChunkArg::FontStringCreator))
            .count()
    }

    pub fn bind_string(&mut self, value: &str) -> String {
        self.values
            .push(GeneratedChunkArg::String(value.to_string()));
        format!("(...)[{}]", self.positional_count())
    }

    pub fn bind_font_string_creator(&mut self) -> String {
        self.values.push(GeneratedChunkArg::FontStringCreator);
        "(...).__createFontString".to_string()
    }

    pub fn bind_frame_ref(&mut self, name: &str) -> String {
        if let Some(id) = name
            .strip_prefix("__frame_")
            .and_then(|suffix| suffix.parse::<u64>().ok())
        {
            self.values.push(GeneratedChunkArg::Number(id as f64));
            let index = self.positional_count();
            return format!("debug.getregistry().__rilua_frame_refs[(...)[{index}]]");
        }
        let argument = self.bind_string(name);
        format!("_G[{argument}]")
    }

    pub fn anchor_code(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        target: &str,
        parent_name: &str,
    ) -> String {
        generate_set_point_code_with_refs(
            anchors,
            target,
            "parent",
            parent_name,
            "parent",
            |name| self.bind_frame_ref(name),
        )
    }
}
