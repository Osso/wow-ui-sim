//! Batched creation of layered regions.
//!
//! Instead of one `env.exec()` per texture/fontstring, collects all Lua code
//! into a single chunk with `do...end` scoping, executes once, then gives
//! the regions their parent keys and arrays.

use crate::lua_api::LoaderEnv;
use crate::xml;

use super::LoadTiming;
use super::error::LoadError;
use super::helpers::resolve_region_name;
use super::xml_file::{register_virtual_font_string, register_virtual_texture};
use super::xml_fontstring::{build_fontstring_lua, resolve_fontstring, resolve_fontstring_text};
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::build_texture_lua;
use super::xml_vector_graphics::{build_vector_graphics_lua, vector_graphics_content};

pub(super) struct LayerLoadContext<'a, 'env> {
    env: &'a LoaderEnv<'env>,
    pub(super) parent_ref: &'a str,
    pub(super) name_parent: &'a str,
}

struct CollectedTexture<'a> {
    texture: &'a xml::TextureXml,
    is_mask: bool,
    is_line: bool,
    draw_layer: String,
    sub_level: i32,
}

#[derive(Default)]
struct LayerBatch {
    code: String,
    args: XmlLuaArgs,
    /// The parent links of each region.
    children: Vec<Vec<xml::ParentLink>>,
}

impl LayerBatch {
    fn add(&mut self, code: &str, variable: &str, links: Vec<xml::ParentLink>) {
        self.children.push(links);
        let index = self.children.len();
        self.code.push_str(&format!(
            "do {code}\n __regions[{index}] = {variable} end\n"
        ));
    }

    fn create_regions(&self, env: &LoaderEnv<'_>, parent: &str) -> Result<Vec<u64>, LoadError> {
        let code = format!("local __regions = {{}}\n{}return __regions", self.code);
        let results = env
            .exec_generated(&code, &self.args.values, self.args.helper_locals())
            .map_err(|e| LoadError::Lua(format!("layer children on {parent}: {e}")))?;
        let [rilua::Val::Table(table)] = results.as_slice() else {
            return Err(LoadError::Lua(format!("missing regions for {parent}")));
        };
        env.with_state(|state| {
            let regions = state
                .gc
                .tables
                .get(*table)
                .ok_or_else(|| LoadError::Lua(format!("lost regions for {parent}")))?;
            (1..=self.children.len())
                .map(|index| {
                    let handle = regions.get_int(index as i64);
                    crate::lua_api::methods::native_frame_id_from_val(state, handle).ok_or_else(
                        || LoadError::Lua(format!("missing region {index} on {parent}")),
                    )
                })
                .collect()
        })
    }
}

fn collected_texture_for<'a>(
    element: &'a xml::LayerElement,
    draw_layer: &str,
    sub_level: i32,
) -> Option<CollectedTexture<'a>> {
    let (texture, is_mask, is_line) = match element {
        xml::LayerElement::Texture(t) => (t, false, false),
        xml::LayerElement::Line(t) => (t, false, true),
        xml::LayerElement::MaskTexture(t) => (t, true, false),
        xml::LayerElement::FontString(_) | xml::LayerElement::VectorGraphics(_) => return None,
    };
    Some(CollectedTexture {
        texture,
        is_mask,
        is_line,
        draw_layer: draw_layer.to_string(),
        sub_level,
    })
}

fn append_single_texture(
    ct: &CollectedTexture<'_>,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch,
) {
    register_virtual_texture(context.env, ct.texture);
    if !ct.is_mask && !ct.is_line {
        warn_missing_texture_template(context.env, ct.texture);
    }
    let resolved = xml::resolve_texture_inheritance(ct.texture);
    let name = resolve_region_name(resolved.name.as_deref(), context.name_parent, "__tex_");
    let code = build_texture_lua(
        name.as_deref(),
        &resolved,
        context.parent_ref,
        context.name_parent,
        &ct.draw_layer,
        ct.is_mask,
        ct.is_line,
        ct.sub_level,
        &mut batch.args,
    );
    batch.add(&code, "tex", resolved.parent_links);
}

pub(super) fn warn_missing_texture_template(env: &LoaderEnv<'_>, texture: &xml::TextureXml) {
    if !xml::status_cursor_enabled() {
        return;
    }
    if let Some(name) = xml::missing_texture_template(texture) {
        xml::warn_missing_layer_template(env, &name, texture.inherited_node_prefix.as_deref());
    }
}

pub(super) fn warn_font_string_templates(env: &LoaderEnv<'_>, resolved: &xml::ResolvedFontString) {
    if xml::status_cursor_enabled() {
        let prefix = resolved.element.inherited_node_prefix.as_deref();
        for name in &resolved.missing_templates {
            xml::warn_missing_layer_template(env, name, prefix);
        }
    }
    // The client warns here too; its text is not known.
    for name in &resolved.ignored_fonts {
        let message = format!("Ignored second Font object: {name}");
        env.state().borrow_mut().queue_operation_warning(message);
    }
}

/// Append code for layer children in XML document order.
///
/// Order matters: an element's anchor `relativeKey="$parent.SiblingKey"` resolves at
/// SetPoint time by reading the sibling from the parent table, so the sibling must
/// be created before any element that anchors to it. Iterating `layer.elements`
/// directly preserves the XML order Blizzard authors rely on.
fn append_layer_children_code(
    layers: &xml::LayersXml,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch,
    timing: &mut LoadTiming,
) {
    let default_level = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        "BORDER"
    } else {
        "ARTWORK"
    };
    for layer in &layers.layers {
        let level = layer.level.as_deref().unwrap_or(default_level);
        append_layer_block(layer, level, context, batch, timing);
    }
}

fn append_layer_block(
    layer: &xml::LayerXml,
    level: &str,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch,
    timing: &mut LoadTiming,
) {
    let sub = layer.texture_sub_level.unwrap_or(0);
    for element in &layer.elements {
        if let xml::LayerElement::FontString(fs) = element {
            append_single_fontstring(fs, context, level, batch);
            timing.fontstring_count += 1;
        } else if crate::client_profile::HAS_VECTOR_GRAPHICS
            && let xml::LayerElement::VectorGraphics(graphics) = element
        {
            append_vector_graphics(graphics, context, level, sub, batch);
        } else if let Some(ct) = collected_texture_for(element, level, sub) {
            append_single_texture(&ct, context, batch);
            timing.texture_count += 1;
        }
    }
}

fn append_vector_graphics(
    graphics: &xml::VectorGraphicsXml,
    context: &LayerLoadContext<'_, '_>,
    level: &str,
    sub_level: i32,
    batch: &mut LayerBatch,
) {
    let inherits = resolve_vector_template(context.env, graphics);
    let content = vector_graphics_content(graphics, inherits);
    let code = build_vector_graphics_lua(
        graphics,
        context,
        level,
        sub_level,
        &content,
        &mut batch.args,
    );
    batch.add(&code, "tex", content.parent_links);
}

fn resolve_vector_template<'a>(
    env: &LoaderEnv<'_>,
    graphics: &'a xml::VectorGraphicsXml,
) -> Option<&'a str> {
    let name = graphics.inherits.as_deref()?;
    let found = env.with_state(|state| {
        crate::lua_api::globals::create_frame::validate_optional_child_template(state, Some(name))
    });
    if found.is_ok() {
        return Some(name);
    }
    xml::warn_missing_layer_template(env, name, graphics.inherited_node_prefix.as_deref());
    None
}

fn append_single_fontstring(
    fs: &xml::FontStringXml,
    context: &LayerLoadContext<'_, '_>,
    level: &str,
    batch: &mut LayerBatch,
) {
    register_virtual_font_string(context.env, fs);
    let name = resolve_region_name(fs.name.as_deref(), context.name_parent, "__fs_");
    let resolved = resolve_fontstring(context.env, fs);
    warn_font_string_templates(context.env, &resolved);
    let text = resolve_fontstring_text(context.env, resolved.element.text.as_deref());
    let code = build_fontstring_lua(
        &resolved,
        context.parent_ref,
        context.name_parent,
        level,
        name.as_deref(),
        &text,
        &mut batch.args,
    );
    batch.add(&code, "fs", resolved.parent_links);
}

/// Declare the parentKeys on the real parent. The Lua body has set the keys and arrays already
/// (clean-room answer 475 Q2: no other frame gets them).
fn attach_region(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    child_id: u64,
    links: &[xml::ParentLink],
) -> Result<(), LoadError> {
    for key in links.iter().filter_map(|link| link.key.as_deref()) {
        crate::lua_api::globals::template::declare_parent_key(state, parent_id, key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
    }
    Ok(())
}

/// Create the regions of one `<Layers>` section of the frame `frame_id`.
pub(crate) fn create_layer_children_batched_with_name_parent(
    env: &LoaderEnv<'_>,
    layers: &xml::LayersXml,
    parent_name: &str,
    frame_id: u64,
    name_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let mut batch = LayerBatch::default();
    let reference = format!("__frame_{frame_id}");
    let context = LayerLoadContext {
        env,
        parent_ref: &reference,
        name_parent,
    };
    append_layer_children_code(layers, &context, &mut batch, timing);
    if batch.children.is_empty() {
        return Ok(());
    }
    let ids = batch.create_regions(env, parent_name)?;
    attach_regions(env, frame_id, &batch.children, &ids)
}

fn attach_regions(
    env: &LoaderEnv<'_>,
    parent: u64,
    children: &[Vec<xml::ParentLink>],
    ids: &[u64],
) -> Result<(), LoadError> {
    env.with_state(|state| {
        for (links, &id) in children.iter().zip(ids) {
            attach_region(state, parent, id, links)?;
        }
        Ok(())
    })
}
