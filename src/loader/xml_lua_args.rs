//! Instance identities passed to generated XML Lua as data, never source text.

use super::helpers::{XML_HELPER_LOCALS, escape_lua_string, resolve_anchor_offset};
use crate::lua_api::frame::methods::button_anchor_hierarchy as regions;
use crate::lua_api::globals::template::direct;
use crate::lua_api::loader_env::GeneratedChunkArg;
use crate::xml::AnchorXml;
use rilua::vm::closure::RustFn;

#[derive(Default)]
pub(super) struct XmlLuaArgs {
    pub values: Vec<GeneratedChunkArg>,
    uses_helpers: bool,
}

impl XmlLuaArgs {
    /// Note that a region chunk contains `code`, which calls the XML helpers unless it is empty.
    pub fn with_helpers(&mut self, code: String) -> String {
        self.uses_helpers |= !code.is_empty();
        code
    }

    /// The helper locals that a region chunk declares.
    pub fn helper_locals(&self) -> &'static str {
        if self.uses_helpers {
            XML_HELPER_LOCALS
        } else {
            ""
        }
    }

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

    pub fn bind_xml_wrap_modes(&mut self) -> String {
        self.bind_native_function(
            "__setXmlWrapModes",
            crate::lua_api::frame::methods::set_wrap_modes_for_xml,
        )
    }

    /// The setter of XML `smoothScaling`, which has a Lua method only in some
    /// profiles.
    pub fn bind_smooth_scaling_setter(&mut self) -> String {
        self.bind_native_function(
            "__setSmoothScaling",
            crate::lua_api::frame::methods::text_attribute_event::set_smooth_scaling,
        )
    }

    /// The setter of XML `bytes` on a FontString, which has no Lua method.
    pub fn bind_text_byte_limit_setter(&mut self) -> String {
        self.bind_native_function(
            "__setTextByteLimit",
            crate::lua_api::frame::methods::text_attribute_event::set_text_byte_limit,
        )
    }

    /// The mask function of XML. The Lua method is only on textures, and an addon
    /// can replace it.
    pub fn bind_texture_masker(&mut self) -> String {
        self.bind_native_function("__maskTexture", regions::mask_texture_for_xml)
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
            return self.bind_frame_id(id);
        }
        let argument = self.bind_string(name);
        format!("_G[{argument}]")
    }

    /// Lua expression for the frame `id`. Each use looks the frame up again.
    /// The secure environment has no `debug`.
    pub fn bind_frame_id(&mut self, id: u64) -> String {
        self.values.push(GeneratedChunkArg::Number(id as f64));
        let index = self.positional_count();
        format!("GetGlobalEnvironment().debug.getregistry().__rilua_frame_refs[__args[{index}]]")
    }

    /// `SetPoint` calls for the anchors of a region. The chunk must hold the
    /// parent in a local `parent`. An anchor without a target is dropped.
    pub fn anchor_code(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        target: &str,
        parent_name: &str,
    ) -> String {
        let call = format!("{target}:SetPoint(");
        self.set_point_codes(anchors, target, &call, parent_name)
    }

    /// Anchors of a `<Line>`, whose public `SetPoint` refuses it.
    pub fn line_anchor_code(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        target: &str,
        parent_name: &str,
    ) -> String {
        let set_point = self.bind_native_function("__setLinePoint", regions::set_point_for_xml);
        let call = format!("{set_point}({target}, ");
        self.set_point_codes(anchors, target, &call, parent_name)
    }

    pub fn bind_line_all_points(&mut self) -> String {
        self.bind_native_function("__setLineAllPoints", regions::set_all_points_for_xml)
    }

    pub fn bind_line_end(&mut self) -> String {
        self.bind_native_function("__finishLineEnd", regions::finish_line_end_for_xml)
    }

    /// `call` is a `SetPoint` call up to its first argument.
    fn set_point_codes(
        &mut self,
        anchors: &crate::xml::AnchorsXml,
        target: &str,
        call: &str,
        parent_name: &str,
    ) -> String {
        anchors
            .anchors
            .iter()
            .map(|anchor| self.set_point_code(anchor, target, call, parent_name))
            .collect()
    }

    fn set_point_code(
        &mut self,
        anchor: &AnchorXml,
        target: &str,
        call: &str,
        parent_name: &str,
    ) -> String {
        let relative = self.anchor_relative(anchor, target, parent_name);
        let point = anchor.point.as_deref().unwrap_or("TOPLEFT");
        let relative_point = anchor.relative_point.as_deref().unwrap_or(point);
        let (x, y) = resolve_anchor_offset(anchor);
        format!(
            r#"
        do
            local __relative = {relative}
            if __relative then {call}"{point}", __relative, "{relative_point}", {x}, {y}) end
        end
        "#
        )
    }

    /// Lua expression for the anchor target: nil when the XML names none that exists.
    fn anchor_relative(&mut self, anchor: &AnchorXml, target: &str, parent_name: &str) -> String {
        if let Some(key) = anchor.relative_key.as_deref() {
            let lookup = self.bind_native_function("__relativeKey", direct::relative_key_for_xml);
            return format!("{lookup}({target}, \"{}\")", escape_lua_string(key));
        }
        let name = match anchor.relative_to.as_deref() {
            None | Some("$parent") => return "parent".into(),
            Some(name) => name,
        };
        let expanded =
            crate::lua_api::globals::create_frame::replace_parent_prefix(name, parent_name);
        let global = self.bind_frame_ref(&expanded);
        let lookup = self.bind_native_function("__relativeFrame", direct::relative_frame_for_xml);
        format!(
            "{lookup}({target}, {global}, \"{}\")",
            escape_lua_string(name)
        )
    }
}
