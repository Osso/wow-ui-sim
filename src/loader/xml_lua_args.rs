//! Instance identities passed to generated XML Lua as data, never source text.

use super::helpers::generate_set_point_code_with_refs;
use crate::lua_api::frame::methods::button_anchor_hierarchy as regions;
use crate::lua_api::loader_env::GeneratedChunkArg;
use rilua::vm::closure::RustFn;

#[derive(Default)]
pub(super) struct XmlLuaArgs {
    pub values: Vec<GeneratedChunkArg>,
}

impl XmlLuaArgs {
    fn positional_count(&self) -> usize {
        self.values
            .iter()
            .filter(|arg| !matches!(arg, GeneratedChunkArg::RegionCreator { .. }))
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
        self.bind_region_creator("__createFontString", regions::create_font_string_for_xml)
    }

    pub fn bind_texture_creator(&mut self, is_mask: bool, is_line: bool) -> String {
        if is_line {
            self.bind_region_creator("__createLine", regions::create_line)
        } else if is_mask {
            self.bind_region_creator("__createMaskTexture", regions::create_mask_texture)
        } else {
            self.bind_region_creator("__createTexture", regions::create_texture)
        }
    }

    pub fn bind_vector_graphics_creator(&mut self) -> String {
        self.bind_region_creator("__createVectorGraphics", regions::create_vector_graphics)
    }

    fn bind_region_creator(&mut self, key: &'static str, create: RustFn) -> String {
        let is_bound = self.values.iter().any(
            |arg| matches!(arg, GeneratedChunkArg::RegionCreator { key: bound, .. } if *bound == key),
        );
        if !is_bound {
            self.values
                .push(GeneratedChunkArg::RegionCreator { key, create });
        }
        format!("(...).{key}")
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
