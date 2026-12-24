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
            .filter(|arg| !matches!(arg, GeneratedChunkArg::NativeFunction { .. }))
            .count()
    }

    pub fn bind_region_name(&mut self, name: Option<&str>) -> String {
        name.map_or_else(|| "nil".into(), |name| self.bind_string(name))
    }

    pub fn bind_string(&mut self, value: &str) -> String {
        self.values
            .push(GeneratedChunkArg::String(value.to_string()));
        format!("__args[{}]", self.positional_count())
    }

    pub fn bind_font_string_creator(&mut self) -> String {
        self.bind_native_function("__createFontString", regions::create_font_string_for_xml)
    }

    pub fn bind_texture_creator(&mut self, is_mask: bool, is_line: bool) -> String {
        if is_line {
            self.bind_native_function("__createLine", regions::create_line)
        } else if is_mask {
            self.bind_native_function("__createMaskTexture", regions::create_mask_texture)
        } else {
            self.bind_native_function("__createTexture", regions::create_texture)
        }
    }

    pub fn bind_vector_graphics_creator(&mut self) -> String {
        self.bind_native_function("__createVectorGraphics", regions::create_vector_graphics)
    }

    /// Bind the function behind a public special-texture getter or setter.
    pub fn bind_special_texture_method(&mut self, method: &str) -> String {
        let (key, function) = crate::lua_api::frame::methods::special_texture_method(method);
        self.bind_native_function(key, function)
    }

    pub fn bind_region_publisher(&mut self) -> String {
        self.bind_native_function("__publishRegion", regions::publish_region_for_xml)
    }

    pub fn bind_unresolved_mask_warning(&mut self) -> String {
        self.bind_native_function(
            "__warnUnresolvedMask",
            regions::warn_unresolved_mask_for_xml,
        )
    }

    fn bind_native_function(&mut self, key: &'static str, function: RustFn) -> String {
        let is_bound = self.values.iter().any(
            |arg| matches!(arg, GeneratedChunkArg::NativeFunction { key: bound, .. } if *bound == key),
        );
        if !is_bound {
            self.values
                .push(GeneratedChunkArg::NativeFunction { key, function });
        }
        format!("__args.{key}")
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
            return format!("debug.getregistry().__rilua_frame_refs[__args[{index}]]");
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
        self.set_point_code(anchors, &format!("{target}:SetPoint("), parent_name)
    }

    /// Anchors of a `<Line>`, whose public `SetPoint` refuses it.
    pub fn line_anchor_code(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        target: &str,
        parent_name: &str,
    ) -> String {
        let set_point = self.bind_native_function("__setLinePoint", regions::set_point_for_xml);
        self.set_point_code(anchors, &format!("{set_point}({target}, "), parent_name)
    }

    pub fn bind_line_all_points(&mut self) -> String {
        self.bind_native_function("__setLineAllPoints", regions::set_all_points_for_xml)
    }

    pub fn bind_line_end(&mut self) -> String {
        self.bind_native_function("__finishLineEnd", regions::finish_line_end_for_xml)
    }

    fn set_point_code(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        call: &str,
        parent_name: &str,
    ) -> String {
        generate_set_point_code_with_refs(anchors, call, "parent", parent_name, "parent", |name| {
            self.bind_frame_ref(name)
        })
    }
}
