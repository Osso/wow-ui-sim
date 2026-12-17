//! Instance identities passed to generated XML Lua as data, never source text.

use super::helpers::generate_set_point_code_with_refs;
use crate::lua_api::loader_env::GeneratedChunkArg;

#[derive(Default)]
pub(super) struct XmlLuaArgs {
    pub values: Vec<GeneratedChunkArg>,
}

impl XmlLuaArgs {
    fn positional_count(&self) -> usize {
        self.values
            .iter()
            .filter(|arg| !matches!(arg, GeneratedChunkArg::FontStringCreator))
            .count()
    }

    pub fn bind_region_name(&mut self, name: Option<&str>) -> String {
        name.map_or_else(|| "nil".into(), |name| self.bind_string(name))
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

    fn frame_id(name: &str) -> Option<u64> {
        name.strip_prefix("__frame_")?.parse().ok()
    }

    pub fn owner_id(
        env: &crate::lua_api::LoaderEnv<'_>,
        reference: &str,
    ) -> Result<u64, super::LoadError> {
        Self::frame_id(reference)
            .or_else(|| env.state().borrow().widgets.get_id_by_name(reference))
            .ok_or_else(|| super::LoadError::Lua(format!("missing layer owner {reference}")))
    }

    pub fn bind_frame_ref(&mut self, name: &str) -> String {
        if let Some(id) = Self::frame_id(name) {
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
