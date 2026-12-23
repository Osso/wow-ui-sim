//! Batched creation of layered regions.
//!
//! Instead of one `env.exec()` per texture/fontstring, collects all Lua code
//! into a single chunk with `do...end` scoping, executes once, then applies
//! post-exec side effects (texture animations, fontstring text sync).

use crate::lua_api::LoaderEnv;
use crate::xml;

use super::LoadTiming;
use super::error::LoadError;
use super::helpers::resolve_region_name;
use super::xml_fontstring::{
    build_fontstring_lua, resolve_fontstring_text, sync_fontstring_text_to_rust,
};
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::{apply_texture_animations_xml, build_texture_lua};
use super::xml_vector_graphics::build_vector_graphics_lua;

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

struct LayerChild<'a> {
    parent_key: Option<String>,
    parent_array: Option<String>,
    animated: Option<&'a xml::TextureXml>,
    text: Option<String>,
}

#[derive(Default)]
struct LayerBatch<'a> {
    code: String,
    args: XmlLuaArgs,
    children: Vec<LayerChild<'a>>,
}

impl<'a> LayerChild<'a> {
    fn texture(texture: &'a xml::TextureXml, resolved: &xml::TextureXml) -> Self {
        Self {
            parent_key: resolved.parent_key.clone(),
            parent_array: resolved.parent_array.clone(),
            animated: texture.animations.as_ref().map(|_| texture),
            text: None,
        }
    }
    fn fontstring(fs: &xml::FontStringXml, text: Option<String>) -> Self {
        Self {
            parent_key: fs.parent_key.clone(),
            parent_array: fs.parent_array.clone(),
            animated: None,
            text,
        }
    }
}

impl<'a> LayerBatch<'a> {
    fn add(&mut self, code: &str, variable: &str, child: LayerChild<'a>) {
        self.children.push(child);
        let index = self.children.len();
        self.code.push_str(&format!(
            "do {code}\n __regions[{index}] = {variable} end\n"
        ));
    }

    fn create_regions(&self, env: &LoaderEnv<'_>, parent: &str) -> Result<Vec<u64>, LoadError> {
        let code = format!("local __regions = {{}}\n{}return __regions", self.code);
        let results = env
            .exec_generated(&code, &self.args.values)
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

fn append_single_texture<'a>(
    ct: &CollectedTexture<'a>,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch<'a>,
) {
    if let (Some(name), Some(true)) = (&ct.texture.name, ct.texture.is_virtual) {
        xml::register_texture_template(name, ct.texture.clone());
    }
    if !ct.is_mask && !ct.is_line {
        warn_missing_texture_templates(context.env, ct.texture);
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
    batch.add(&code, "tex", LayerChild::texture(ct.texture, &resolved));
}

fn warn_missing_texture_templates(env: &LoaderEnv<'_>, texture: &xml::TextureXml) {
    if !xml::status_cursor_enabled() {
        return;
    }
    for name in xml::xml_template_names(texture.inherits.as_deref()) {
        if !xml::has_child_object_template(name) {
            xml::warn_missing_layer_template(env, name, texture.inherited_node_prefix.as_deref());
        }
    }
}

/// Append code for layer children in XML document order.
///
/// Order matters: an element's anchor `relativeKey="$parent.SiblingKey"` resolves at
/// SetPoint time by reading the sibling from the parent table, so the sibling must
/// be created before any element that anchors to it. Iterating `layer.elements`
/// directly preserves the XML order Blizzard authors rely on.
fn append_layer_children_code<'a>(
    layers: &'a xml::LayersXml,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch<'a>,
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

fn append_layer_block<'a>(
    layer: &'a xml::LayerXml,
    level: &str,
    context: &LayerLoadContext<'_, '_>,
    batch: &mut LayerBatch<'a>,
    timing: &mut LoadTiming,
) {
    let sub = layer.texture_sub_level.unwrap_or(0);
    for element in &layer.elements {
        if let xml::LayerElement::FontString(fs) = element {
            append_single_fontstring(
                fs,
                context.parent_ref,
                context.name_parent,
                level,
                sub,
                batch,
            );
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
    batch: &mut LayerBatch<'_>,
) {
    let inherits = resolve_vector_template(context.env, graphics);
    let code = build_vector_graphics_lua(
        graphics,
        context,
        level,
        sub_level,
        inherits,
        &mut batch.args,
    );
    let child = LayerChild {
        parent_key: graphics.parent_key.clone(),
        parent_array: graphics.parent_array.clone(),
        animated: None,
        text: None,
    };
    batch.add(&code, "vg", child);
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
    parent_ref: &str,
    name_parent: &str,
    level: &str,
    sub: i32,
    batch: &mut LayerBatch<'_>,
) {
    if let (Some(name), Some(true)) = (fs.name.as_ref(), fs.is_virtual) {
        xml::register_font_string_template(name, fs.clone());
    }
    let name = resolve_region_name(fs.name.as_deref(), name_parent, "__fs_");
    let text = resolve_fontstring_text(fs.text.as_deref());
    let code = build_fontstring_lua(
        fs,
        parent_ref,
        name_parent,
        level,
        sub,
        name.as_deref(),
        &text,
        &mut batch.args,
    );
    batch.add(&code, "fs", LayerChild::fontstring(fs, text));
}

fn attach_region(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    child_id: u64,
    child: &LayerChild<'_>,
) -> Result<(), LoadError> {
    if let Some(key) = child.parent_key.as_deref() {
        attach_parent_key(state, parent_id, key, child_id)?;
    }
    if let Some(key) = child.parent_array.as_deref() {
        append_parent_array_entry(state, parent_id, key, child_id)?;
    }
    Ok(())
}

fn tag_declared_key(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    parent_key: &str,
) -> Result<(), LoadError> {
    crate::lua_api::methods::taint_loader_field(state, parent_id, parent_key)
        .map_err(|error| LoadError::Lua(error.to_string()))
}

fn attach_parent_key(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    parent_key: &str,
    child_id: u64,
) -> Result<(), LoadError> {
    if child_is_direct(state, parent_id, child_id)? {
        crate::lua_api::globals::template::declare_parent_key(
            state, parent_id, parent_key, child_id,
        )
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    } else {
        crate::lua_api::methods::sync_child_to_rilua(state, parent_id, parent_key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        tag_declared_key(state, parent_id, parent_key)?;
    }

    if let Some(target_parent_id) = transparent_wrapper_parent_id(state, parent_id)? {
        crate::lua_api::methods::sync_child_to_rilua(state, target_parent_id, parent_key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        tag_declared_key(state, target_parent_id, parent_key)?;
    }

    Ok(())
}

fn child_is_direct(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    child_id: u64,
) -> Result<bool, LoadError> {
    let sim = crate::lua_api::methods::borrow_state(state)
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    Ok(sim.widgets.get(child_id).and_then(|child| child.parent_id) == Some(parent_id))
}

fn transparent_wrapper_parent_id(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
) -> Result<Option<u64>, LoadError> {
    let sim = crate::lua_api::methods::borrow_state(state)
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    Ok(sim.widgets.get(parent_id).and_then(|parent| {
        crate::lua_api::globals::template::is_template_wrapper(parent)
            .then_some(parent.parent_id)
            .flatten()
    }))
}

fn append_parent_array_entry(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    key: &str,
    child_id: u64,
) -> Result<(), LoadError> {
    use crate::lua_api::methods::{create_table, frame_ref, table_get, table_set};
    use rilua::Val;

    let parent = frame_ref(state, parent_id).map_err(|error| LoadError::Lua(error.to_string()))?;
    let child = frame_ref(state, child_id).map_err(|error| LoadError::Lua(error.to_string()))?;
    let array = match table_get(state, parent, key) {
        Val::Table(existing) => Val::Table(existing),
        _ => {
            let created = create_table(state);
            table_set(state, parent, key, created);
            created
        }
    };
    let Val::Table(array_ref) = array else {
        return Ok(());
    };
    if table_array_contains_value(state, array_ref, child) {
        return Ok(());
    }
    let next_index = next_table_array_index(state, array_ref);
    if let Some(table) = state.gc.tables.get_mut(array_ref) {
        let _ = table.raw_set(Val::Num(next_index as f64), child, &state.gc.string_arena);
    }
    state.gc.barrier_back(array_ref);
    Ok(())
}

fn table_array_contains_value(
    state: &rilua::vm::state::LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    value: rilua::Val,
) -> bool {
    let Some(table) = state.gc.tables.get(table_ref) else {
        return false;
    };
    let mut index = 1_i64;
    loop {
        let existing = table.get_int(index);
        if matches!(existing, rilua::Val::Nil) {
            return false;
        }
        if existing == value {
            return true;
        }
        index += 1;
    }
}

fn next_table_array_index(
    state: &rilua::vm::state::LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> i64 {
    let mut index = 1_i64;
    while state
        .gc
        .tables
        .get(table_ref)
        .map(|table| !matches!(table.get_int(index), rilua::Val::Nil))
        .unwrap_or(false)
    {
        index += 1;
    }
    index
}

fn finish_regions(env: &LoaderEnv<'_>, children: &[LayerChild<'_>], ids: &[u64]) {
    for (child, &id) in children.iter().zip(ids) {
        if let Some(texture) = child.animated {
            apply_texture_animations_xml(env, texture, id);
        }
    }
    for (child, &id) in children.iter().zip(ids) {
        if let Some(text) = &child.text {
            sync_fontstring_text_to_rust(env, id, text);
        }
    }
}

pub(crate) enum LayerOwner {
    DirectXml(u64),
    Runtime(u64),
}

/// Create the regions of one `<Layers>` section of `frame`.
pub(crate) fn create_layer_children_batched_with_name_parent(
    env: &LoaderEnv<'_>,
    frame: &xml::FrameXml,
    layers: &xml::LayersXml,
    parent_name: &str,
    owner: LayerOwner,
    name_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let mut batch = LayerBatch::default();
    let (LayerOwner::DirectXml(id) | LayerOwner::Runtime(id)) = owner;
    let reference = format!("__frame_{id}");
    let context = LayerLoadContext {
        env,
        parent_ref: &reference,
        name_parent,
    };
    append_layer_children_code(layers, &context, &mut batch, timing);
    if batch.children.is_empty() {
        return Ok(());
    }
    let parent = attachment_parent(env, frame, owner, name_parent);
    let ids = batch.create_regions(env, parent_name)?;
    attach_regions(env, parent, &batch.children, &ids)?;
    finish_regions(env, &batch.children, &ids);
    Ok(())
}

fn attach_regions(
    env: &LoaderEnv<'_>,
    parent: u64,
    children: &[LayerChild<'_>],
    ids: &[u64],
) -> Result<(), LoadError> {
    env.with_state(|state| {
        for (child, &id) in children.iter().zip(ids) {
            if child.parent_key.is_some() || child.parent_array.is_some() {
                attach_region(state, parent, id, child)?;
            }
        }
        Ok(())
    })
}

fn attachment_parent(
    env: &LoaderEnv<'_>,
    frame: &xml::FrameXml,
    owner: LayerOwner,
    name_parent: &str,
) -> u64 {
    let (LayerOwner::DirectXml(id) | LayerOwner::Runtime(id)) = owner;
    if frame.name.is_some() || frame.parent_key.is_some() || frame.parent_array.is_some() {
        return id;
    }
    let sim = env.state().borrow();
    match owner {
        LayerOwner::Runtime(id) if crate::loader::helpers::private_xml_children() => {
            wrapper_attachment_owner(&sim.widgets, id)
        }
        _ => sim.widgets.get_id_by_name(name_parent).unwrap_or(id),
    }
}

fn wrapper_attachment_owner(widgets: &crate::widget::WidgetRegistry, owner: u64) -> u64 {
    // A Lua-created root owns its subtree even when $parent skips it.
    let mut id = owner;
    while let Some(wrapper) = widgets.get(id) {
        if wrapper.name.is_some() {
            return id;
        }
        if !crate::lua_api::globals::template::is_template_wrapper(wrapper) {
            break;
        }
        let Some(parent) = wrapper.parent_id else {
            break;
        };
        id = parent;
    }
    owner
}
