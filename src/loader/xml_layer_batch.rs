//! Batched creation of layer children (textures and fontstrings).
//!
//! Instead of one `env.exec()` per texture/fontstring, collects all Lua code
//! into a single chunk with `do...end` scoping, executes once, then applies
//! post-exec side effects (texture animations, fontstring text sync).

use crate::lua_api::LoaderEnv;
use crate::xml;

use super::LoadTiming;
use super::error::LoadError;
use super::helpers::resolve_child_name;
use super::xml_fontstring::{
    build_fontstring_lua_staged, resolve_fontstring_text, sync_fontstring_text_by_id,
    sync_fontstring_text_to_rust,
};
use super::xml_lua_args::{XmlLuaArgs, anonymous_regions_suppressed};
use super::xml_texture::{TextureHandle, apply_texture_animations_xml, build_texture_lua};
use rilua::Val;

struct CollectedTexture<'a> {
    texture: &'a xml::TextureXml,
    is_mask: bool,
    is_line: bool,
    draw_layer: String,
    sub_level: i32,
}

struct AnimEntry<'a> {
    texture: &'a xml::TextureXml,
    handle: TextureHandle,
}

struct TextSync {
    target: TextSyncTarget,
    text: String,
}

enum TextSyncTarget {
    Named(String),
    Suppressed(usize),
}

#[derive(Clone)]
enum ChildRef {
    Named(String),
    Suppressed(usize),
}

struct ParentKeyAttachment {
    child_ref: ChildRef,
    parent_key: Option<String>,
    parent_array: Option<String>,
}

struct LayerBatch {
    code: String,
    args: XmlLuaArgs,
    suppressed_count: usize,
}

fn exec_batch(
    env: &LoaderEnv<'_>,
    batch: &LayerBatch,
    parent_name: &str,
) -> Result<Vec<Val>, LoadError> {
    if batch.code.is_empty() {
        return Ok(Vec::new());
    }
    let code = if batch.suppressed_count == 0 {
        batch.code.clone()
    } else {
        format!(
            "local __anonymous_xml_regions = {{}}\n{}\nreturn __anonymous_xml_regions",
            batch.code
        )
    };
    env.exec_generated_with_args(&code, &batch.args.values)
        .map_err(|e| LoadError::Lua(format!("layer children on {}: {}", parent_name, e)))
}

fn created_ids_from_results(
    env: &LoaderEnv<'_>,
    results: &[Val],
    batch: &LayerBatch,
) -> Result<Vec<u64>, LoadError> {
    if batch.suppressed_count == 0 {
        return Ok(Vec::new());
    }
    let Some(staged) = results
        .iter()
        .rev()
        .find(|value| matches!(value, Val::Table(_)))
    else {
        return Err(LoadError::Lua(
            "layer batch returned no staging table".to_string(),
        ));
    };
    env.with_state(|state| extract_suppressed_ids(state, *staged, batch.suppressed_count))
}

fn extract_suppressed_ids(
    state: &mut rilua::vm::state::LuaState,
    staged: Val,
    count: usize,
) -> Result<Vec<u64>, LoadError> {
    let Val::Table(table_ref) = staged else {
        return Err(LoadError::Lua(
            "layer batch returned no staging table".to_string(),
        ));
    };
    let mut ids = Vec::with_capacity(count);
    for index in 1..=count {
        let handle = state
            .gc
            .tables
            .get(table_ref)
            .map(|table| table.get_int(index as i64))
            .unwrap_or(Val::Nil);
        let id = crate::lua_api::methods::extract_frame_id(state, handle).ok_or_else(|| {
            LoadError::Lua("layer batch staging missing a created child".to_string())
        })?;
        ids.push(id);
    }
    Ok(ids)
}

fn child_id_for_ref(
    state: &rilua::vm::state::LuaState,
    child_ref: &ChildRef,
    suppressed_ids: &[u64],
) -> Option<u64> {
    match child_ref {
        ChildRef::Named(name) => crate::lua_api::methods::borrow_state(state)
            .ok()?
            .widgets
            .get_id_by_name(name),
        ChildRef::Suppressed(index) => suppressed_ids.get(*index).copied(),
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
        xml::LayerElement::FontString(_) => return None,
    };
    Some(CollectedTexture {
        texture,
        is_mask,
        is_line,
        draw_layer: draw_layer.to_string(),
        sub_level,
    })
}

fn push_parent_key_attachment(
    attachments: &mut Vec<ParentKeyAttachment>,
    child_ref: ChildRef,
    parent_key: Option<String>,
    parent_array: Option<String>,
) {
    if parent_key.is_some() || parent_array.is_some() {
        attachments.push(ParentKeyAttachment {
            child_ref,
            parent_key,
            parent_array,
        });
    }
}

struct TextureAppend<'a> {
    ct: &'a CollectedTexture<'a>,
    parent_name: &'a str,
    name_parent: &'a str,
}

fn append_single_texture<'a>(
    ct: &CollectedTexture<'a>,
    parent_name: &str,
    name_parent: &str,
    batch: &mut LayerBatch,
    attachments: &mut Vec<ParentKeyAttachment>,
    anim_entries: &mut Vec<AnimEntry<'a>>,
    timing: &mut LoadTiming,
) {
    let input = TextureAppend {
        ct,
        parent_name,
        name_parent,
    };
    let append = build_texture_append(&input, batch);
    emit_append_chunk(
        batch,
        &append.code,
        texture_stage_index(&append).map(|index| index),
    );
    stage_texture_followups(attachments, anim_entries, &append);
    timing.texture_count += 1;
}

struct TextureAppend<'a> {
    texture: &'a xml::TextureXml,
    code: String,
    child_ref: ChildRef,
    parent_key: Option<String>,
    parent_array: Option<String>,
    has_animations: bool,
}

fn build_texture_append(input: &TextureAppend<'_>, batch: &mut LayerBatch) -> TextureAppend {
    let resolved = xml::resolve_texture_inheritance(input.ct.texture);
    let suppressed = resolved.name.is_none() && anonymous_regions_suppressed();
    let synthetic_name = resolve_child_name(resolved.name.as_deref(), input.name_parent, "__tex_");
    let code = build_texture_lua(
        (!suppressed).then_some(synthetic_name.as_str()),
        &resolved,
        input.parent_name,
        input.name_parent,
        &input.ct.draw_layer,
        input.ct.is_mask,
        input.ct.is_line,
        input.ct.sub_level,
        &mut batch.args,
    );
    let stage_index = suppressed.then_some(batch.suppressed_count);
    let child_ref = child_ref_for_stage(stage_index, synthetic_name);
    TextureAppend {
        texture: input.ct.texture,
        code,
        child_ref,
        parent_key: resolved.parent_key.clone(),
        parent_array: resolved.parent_array.clone(),
        has_animations: input.ct.texture.animations.is_some(),
    }
}

fn child_ref_for_stage(stage_index: Option<usize>, synthetic_name: String) -> ChildRef {
    match stage_index {
        Some(index) => ChildRef::Suppressed(index),
        None => ChildRef::Named(synthetic_name),
    }
}

fn emit_append_chunk(batch: &mut LayerBatch, code: &str, stage_index: Option<usize>) {
    batch.code.push_str("do ");
    batch.code.push_str(code);
    if let Some(index) = stage_index {
        batch.code.push_str(&format!(
            "\n        __anonymous_xml_regions[{}] = tex\n",
            index + 1
        ));
        batch.suppressed_count += 1;
    }
    batch.code.push_str(" end\n");
}

fn stage_texture_followups<'a>(
    attachments: &mut Vec<ParentKeyAttachment>,
    anim_entries: &mut Vec<AnimEntry<'a>>,
    append: &TextureAppend<'a>,
) {
    push_parent_key_attachment(
        attachments,
        append.child_ref.clone(),
        append.parent_key.clone(),
        append.parent_array.clone(),
    );
    if append.has_animations {
        anim_entries.push(AnimEntry {
            texture: append.texture,
            handle: texture_handle_from_ref(&append.child_ref),
        });
    }
}

fn texture_stage_index(append: &TextureAppend<'_>) -> Option<usize> {
    match &append.child_ref {
        ChildRef::Suppressed(index) => Some(*index),
        ChildRef::Named(_) => None,
    }
}

fn texture_handle_from_ref(child_ref: &ChildRef) -> TextureHandle {
    match child_ref {
        ChildRef::Suppressed(index) => TextureHandle::Suppressed(*index),
        ChildRef::Named(name) => TextureHandle::Named(name.clone()),
    }
}

/// Append code for all layer children (textures + fontstrings) in XML document order.
///
/// Order matters: an element's anchor `relativeKey="$parent.SiblingKey"` resolves at
/// SetPoint time by reading the sibling from the parent table, so the sibling must
/// be created before any element that anchors to it. Iterating `layer.elements`
/// directly preserves the XML order Blizzard authors rely on.
fn append_layer_children_code<'a>(
    frame: &'a xml::FrameXml,
    parent_ref_name: &str,
    name_parent: &str,
    batch: &mut LayerBatch,
    attachments: &mut Vec<ParentKeyAttachment>,
    anim_entries: &mut Vec<AnimEntry<'a>>,
    text_syncs: &mut Vec<TextSync>,
    timing: &mut LoadTiming,
) {
    for layers in frame.layers() {
        for layer in &layers.layers {
            let draw_layer = layer.level.as_deref().unwrap_or("ARTWORK");
            let sub_level = layer.texture_sub_level.unwrap_or(0);
            for element in &layer.elements {
                append_layer_element_code(
                    element,
                    parent_ref_name,
                    name_parent,
                    draw_layer,
                    sub_level,
                    batch,
                    attachments,
                    anim_entries,
                    text_syncs,
                    timing,
                );
            }
        }
    }
}

fn append_layer_element_code<'a>(
    element: &'a xml::LayerElement,
    parent_ref_name: &str,
    name_parent: &str,
    draw_layer: &str,
    sub_level: i32,
    batch: &mut LayerBatch,
    attachments: &mut Vec<ParentKeyAttachment>,
    anim_entries: &mut Vec<AnimEntry<'a>>,
    text_syncs: &mut Vec<TextSync>,
    timing: &mut LoadTiming,
) {
    if let xml::LayerElement::FontString(fs) = element {
        append_single_fontstring(
            fs,
            parent_ref_name,
            name_parent,
            draw_layer,
            sub_level,
            batch,
            attachments,
            text_syncs,
            timing,
        );
        return;
    }
    let Some(ct) = collected_texture_for(element, draw_layer, sub_level) else {
        return;
    };
    if ct.texture.is_virtual == Some(true) {
        if let Some(ref name) = ct.texture.name {
            xml::register_texture_template(name, ct.texture.clone());
        }
    }
    append_single_texture(
        &ct,
        parent_ref_name,
        name_parent,
        batch,
        attachments,
        anim_entries,
        timing,
    );
}

struct FontstringAppend {
    code: String,
    reserve_index: Option<usize>,
    child_ref: ChildRef,
    parent_key: Option<String>,
    parent_array: Option<String>,
    resolved_text: Option<String>,
}

fn prepare_fontstring_append(
    fontstring: &xml::FontStringXml,
    parent_ref_name: &str,
    name_parent: &str,
    draw_layer: &str,
    sub_level: i32,
    batch: &mut LayerBatch,
) -> FontstringAppend {
    let suppressed = fontstring.name.is_none() && anonymous_regions_suppressed();
    let synthetic_name = resolve_child_name(fontstring.name.as_deref(), name_parent, "__fs_");
    let create_name = (!suppressed).then_some(synthetic_name.as_str());
    let resolved_text = resolve_fontstring_text(fontstring.text.as_deref());
    finish_fontstring_append(
        fontstring,
        parent_ref_name,
        name_parent,
        draw_layer,
        sub_level,
        batch,
        synthetic_name,
        reserve_fontstring_index(batch, suppressed),
        resolved_text,
    )
}

fn reserve_fontstring_index(batch: &LayerBatch, suppressed: bool) -> Option<usize> {
    suppressed.then_some(batch.suppressed_count)
}

fn finish_fontstring_append(
    fontstring: &xml::FontStringXml,
    parent_ref_name: &str,
    name_parent: &str,
    draw_layer: &str,
    sub_level: i32,
    batch: &mut LayerBatch,
    synthetic_name: String,
    reserve_index: Option<usize>,
    resolved_text: Option<String>,
) -> FontstringAppend {
    let create_name = reserve_index.is_none().then_some(synthetic_name.as_str());
    let code = build_fontstring_lua_staged(
        fontstring,
        parent_ref_name,
        name_parent,
        draw_layer,
        sub_level,
        create_name,
        &resolved_text,
        &mut batch.args,
        reserve_index.map(|index| index + 1),
    );
    let child_ref = match reserve_index {
        Some(index) => ChildRef::Suppressed(index),
        None => ChildRef::Named(synthetic_name),
    };
    make_fontstring_append(code, reserve_index, child_ref, fontstring, resolved_text)
}

fn make_fontstring_append(
    code: String,
    reserve_index: Option<usize>,
    child_ref: ChildRef,
    fontstring: &xml::FontStringXml,
    resolved_text: Option<String>,
) -> FontstringAppend {
    FontstringAppend {
        code,
        reserve_index,
        child_ref,
        parent_key: fontstring.parent_key.clone(),
        parent_array: fontstring.parent_array.clone(),
        resolved_text,
    }
}

fn append_single_fontstring(
    fontstring: &xml::FontStringXml,
    parent_ref_name: &str,
    name_parent: &str,
    draw_layer: &str,
    sub_level: i32,
    batch: &mut LayerBatch,
    attachments: &mut Vec<ParentKeyAttachment>,
    text_syncs: &mut Vec<TextSync>,
    timing: &mut LoadTiming,
) {
    register_fontstring_template(fontstring);
    let append = prepare_fontstring_append(
        fontstring,
        parent_ref_name,
        name_parent,
        draw_layer,
        sub_level,
        batch,
    );
    append_fontstring_chunk(batch, &append);
    followup_fontstring_append(attachments, text_syncs, &append);
    timing.fontstring_count += 1;
}

fn register_fontstring_template(fontstring: &xml::FontStringXml) {
    if let (Some(name), Some(true)) = (fontstring.name.as_ref(), fontstring.is_virtual) {
        xml::register_font_string_template(name, fontstring.clone());
    }
}

fn append_fontstring_chunk(batch: &mut LayerBatch, append: &FontstringAppend) {
    if append.reserve_index.is_some() {
        batch.suppressed_count += 1;
    }
    batch.code.push_str("do ");
    batch.code.push_str(&append.code);
    batch.code.push_str(" end\n");
}

fn followup_fontstring_append(
    attachments: &mut Vec<ParentKeyAttachment>,
    text_syncs: &mut Vec<TextSync>,
    append: &FontstringAppend,
) {
    push_parent_key_attachment(
        attachments,
        append.child_ref.clone(),
        append.parent_key.clone(),
        append.parent_array.clone(),
    );
    if let Some(text) = &append.resolved_text {
        push_text_sync(text_syncs, &append.child_ref, text.clone());
    }
}

fn push_text_sync(text_syncs: &mut Vec<TextSync>, child_ref: &ChildRef, text: String) {
    let target = match child_ref {
        ChildRef::Named(name) => TextSyncTarget::Named(name.clone()),
        ChildRef::Suppressed(index) => TextSyncTarget::Suppressed(*index),
    };
    text_syncs.push(TextSync { target, text });
}

fn apply_texture_anims(env: &LoaderEnv<'_>, entries: &[AnimEntry<'_>], suppressed_ids: &[u64]) {
    for entry in entries {
        match &entry.handle {
            TextureHandle::Suppressed(index) => {
                if let Some(id) = suppressed_ids.get(*index).copied() {
                    apply_texture_animations_xml(
                        env,
                        entry.texture,
                        &TextureHandle::Suppressed(id),
                    );
                }
            }
            TextureHandle::Named(_) => {
                apply_texture_animations_xml(env, entry.texture, &entry.handle)
            }
        }
    }
}

fn apply_parent_key_attachments(
    env: &LoaderEnv<'_>,
    parent_name: &str,
    target_parent_name: &str,
    attachments: &[ParentKeyAttachment],
    suppressed_ids: &[u64],
) -> Result<(), LoadError> {
    if attachments.is_empty() {
        return Ok(());
    }
    env.with_state(|state| {
        for attachment in attachments {
            apply_parent_key_attachment(
                state,
                parent_name,
                target_parent_name,
                attachment,
                suppressed_ids,
            )?;
        }
        Ok(())
    })
}

fn apply_parent_key_attachment(
    state: &mut rilua::vm::state::LuaState,
    parent_name: &str,
    target_parent_name: &str,
    attachment: &ParentKeyAttachment,
    suppressed_ids: &[u64],
) -> Result<(), LoadError> {
    let (parent_id, child_id) = find_attachment_ids(
        state,
        parent_name,
        target_parent_name,
        attachment,
        suppressed_ids,
    )?;
    let (Some(parent_id), Some(child_id)) = (parent_id, child_id) else {
        return Ok(());
    };
    apply_attachment_links(state, parent_id, child_id, attachment)
}

fn apply_attachment_links(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    child_id: u64,
    attachment: &ParentKeyAttachment,
) -> Result<(), LoadError> {
    if let Some(parent_key) = attachment.parent_key.as_deref() {
        attach_parent_key(state, parent_id, parent_key, child_id)?;
    }
    if let Some(parent_array) = attachment.parent_array.as_deref() {
        append_parent_array_entry(state, parent_id, parent_array, child_id)?;
    }
    Ok(())
}

fn find_attachment_ids(
    state: &mut rilua::vm::state::LuaState,
    parent_name: &str,
    target_parent_name: &str,
    attachment: &ParentKeyAttachment,
    suppressed_ids: &[u64],
) -> Result<(Option<u64>, Option<u64>), LoadError> {
    let sim = crate::lua_api::methods::borrow_state(state)
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    let child_id = child_id_for_ref(state, &attachment.child_ref, suppressed_ids);
    let named_parent_id = sim
        .widgets
        .get_id_by_name(target_parent_name)
        .or_else(|| sim.widgets.get_id_by_name(parent_name));
    let fallback_parent_id =
        child_id.and_then(|child_id| sim.widgets.get(child_id).and_then(|child| child.parent_id));
    Ok((named_parent_id.or(fallback_parent_id), child_id))
}

fn attach_parent_key(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    parent_key: &str,
    child_id: u64,
) -> Result<(), LoadError> {
    if child_is_direct(state, parent_id, child_id)? {
        crate::lua_api::globals::template::assign_parent_key(
            state, parent_id, parent_key, child_id,
        )
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    } else {
        crate::lua_api::methods::sync_child_to_rilua(state, parent_id, parent_key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
    }

    if let Some(target_parent_id) = transparent_wrapper_parent_id(state, parent_id)? {
        crate::lua_api::methods::sync_child_to_rilua(state, target_parent_id, parent_key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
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
        let synthetic_name = parent
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("__tpl_"));
        let unnamed_wrapper = anonymous_regions_suppressed() && parent.name.is_none();
        ((synthetic_name || unnamed_wrapper) && parent.parent_key.is_none())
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

fn apply_fontstring_syncs(env: &LoaderEnv<'_>, syncs: &[TextSync], suppressed_ids: &[u64]) {
    for sync in syncs {
        match &sync.target {
            TextSyncTarget::Named(name) => sync_fontstring_text_to_rust(env, name, &sync.text),
            TextSyncTarget::Suppressed(index) => {
                if let Some(id) = suppressed_ids.get(*index).copied() {
                    sync_fontstring_text_by_id(env, id, &sync.text);
                }
            }
        }
    }
}

/// Create all textures and fontstrings for a frame in a single batched Lua exec.
pub fn create_layer_children_batched_with_name_parent(
    env: &LoaderEnv<'_>,
    frame: &xml::FrameXml,
    parent_name: &str,
    parent_ref_name: &str,
    name_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let mut batch = LayerBatch {
        code: String::with_capacity(4096),
        args: XmlLuaArgs::default(),
        suppressed_count: 0,
    };
    let mut attachments: Vec<ParentKeyAttachment> = Vec::new();
    let mut text_syncs: Vec<TextSync> = Vec::new();
    let mut anim_entries: Vec<AnimEntry<'_>> = Vec::new();

    append_layer_children_code(
        frame,
        parent_ref_name,
        name_parent,
        &mut batch,
        &mut attachments,
        &mut anim_entries,
        &mut text_syncs,
        timing,
    );
    let results = exec_batch(env, &batch, parent_name)?;
    let suppressed_ids = created_ids_from_results(env, &results, &batch)?;
    let attachment_parent_name =
        if frame.name.is_none() && frame.parent_key.is_none() && frame.parent_array.is_none() {
            name_parent
        } else {
            parent_name
        };
    apply_parent_key_attachments(
        env,
        parent_name,
        attachment_parent_name,
        &attachments,
        &suppressed_ids,
    )?;
    apply_texture_anims(env, &anim_entries, &suppressed_ids);
    apply_fontstring_syncs(env, &text_syncs, &suppressed_ids);
    Ok(())
}
