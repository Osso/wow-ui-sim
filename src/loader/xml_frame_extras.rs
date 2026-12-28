//! Extra frame helpers: animations, bar textures, action bar init.

use crate::lua_api::LoaderEnv;

use super::error::LoadError;
use super::helpers::{
    escape_lua_string, lua_frame_ref_by_id, lua_global_ref, lua_table_field_ref, rand_id,
};
use super::helpers_anim::generate_animation_group_code;
use super::stack_taint::{with_loader_source, with_slot_source};
use super::xml_color::lua_channels;
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::{texture_color_method, wrap_mode_suffix};

/// Apply animation groups from the frame and its inherited templates.
pub(crate) fn apply_animation_groups(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    inherits: &str,
) -> Result<(), LoadError> {
    exec_animation_groups(env, frame, frame_id);
    for template_entry in &*crate::xml::get_template_chain(inherits) {
        let source = env
            .with_state(|state| {
                crate::lua_api::globals::create_frame::template_source(state, template_entry)
            })
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        with_loader_source(env, source.as_deref(), || {
            exec_animation_groups(env, &template_entry.frame, frame_id);
        });
    }
    Ok(())
}

/// Generate and execute Lua code for a set of animation groups on a frame.
fn exec_animation_groups(env: &LoaderEnv<'_>, frame: &crate::xml::FrameXml, frame_id: u64) {
    let mut groups = frame.animation_groups().peekable();
    if groups.peek().is_none() {
        return;
    }
    let mut anim_code = format!(
        r#"
            local frame = {}
            "#,
        lua_frame_ref_by_id(frame_id)
    );
    for anim_group_xml in groups {
        if anim_group_xml.is_virtual == Some(true) {
            if let Some(ref name) = anim_group_xml.name {
                crate::xml::register_anim_group_template(name, anim_group_xml.clone());
            }
            continue;
        }
        anim_code.push_str(&generate_animation_group_code(anim_group_xml, "frame"));
    }
    if let Err(e) = env.exec_with_args(&anim_code, &[]) {
        eprintln!("[AnimSetup] error: {}", e);
    }
}

/// Create a bar texture for each `<BarTexture>` element, templates first, then give the bar the
/// `<BarColor>`. The last texture is the fill; the bar hides the others (clean-room answer 449).
pub(crate) fn apply_bar_texture(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    name: &str,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    for entry in crate::xml::get_template_chain(inherits).iter() {
        let Some(bar) = entry.frame.bar_texture() else {
            continue;
        };
        let source = env
            .with_state(|state| {
                crate::lua_api::globals::create_frame::template_source(state, entry)
            })
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        with_loader_source(env, source.as_deref(), || {
            create_bar_texture(env, bar, name, id)
        })?;
    }
    if let Some(bar) = frame.bar_texture() {
        create_bar_texture(env, bar, name, id)?;
    }
    apply_fill_layer(env, frame, inherits, id)?;
    apply_bar_color(env, frame, inherits, id)
}

/// The fill takes the `drawLayer` of the StatusBar, not the layer of its own element.
fn apply_fill_layer(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    let inherits = frame.inherits.as_deref().unwrap_or(inherits);
    let layer = frame.draw_layer.clone().or_else(|| {
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.draw_layer.clone())
    });
    let Some(layer) = layer.and_then(|layer| crate::widget::DrawLayer::from_str(&layer)) else {
        return Ok(());
    };
    env.with_state(|state| {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        let fill = sim.widgets.get(id).and_then(|bar| bar.statusbar_bar_id);
        if let Some(fill) = fill.and_then(|fill| sim.widgets.get_mut_visual(fill)) {
            fill.draw_layer = layer;
            sim.invalidate_strata_buckets();
        }
        Ok(())
    })
}

fn create_bar_texture(
    env: &LoaderEnv<'_>,
    bar: &crate::xml::TextureXml,
    name: &str,
    id: u64,
) -> Result<(), LoadError> {
    let bar_name = resolved_texture_name(bar, name, "__bar_");
    let parent_ref = lua_frame_ref_by_id(id);
    let mut args = XmlLuaArgs::default();
    let name_arg = texture_name_argument(bar, &bar_name);
    let mut code = build_bar_texture_header(&parent_ref, &name_arg, &mut args);
    append_bar_texture_properties(&mut code, bar);
    let set_bar = args.bind_special_texture_method("SetStatusBarTexture");
    code.push_str(&format!("            {set_bar}(parent, bar)\n"));
    if let Some(parent_key) = &bar.parent_key {
        code.push_str(&format!("            parent.{parent_key} = bar\n"));
    }
    code.push_str("        end\n");
    env.exec_with_args(&code, &args.values)
        .map_err(|e| LoadError::Lua(format!("Failed to create bar texture on {name}: {e}")))
}

/// Set the status bar colour from the `<BarColor>` of the frame, else of the
/// nearest template. The bar texture can come from an earlier template step.
fn apply_bar_color(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    let color = frame.bar_color().cloned().or_else(|| {
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.bar_color().cloned())
    });
    let Some(color) = color else {
        return Ok(());
    };
    let mut args = XmlLuaArgs::default();
    let set_color = args.bind_special_texture_method("SetStatusBarColor");
    let channels = lua_channels(&color, 1.0).join(", ");
    let parent_ref = lua_frame_ref_by_id(id);
    let code = format!("local bar = {parent_ref}\nif bar then {set_color}(bar, {channels}) end\n");
    env.exec_with_args(&code, &args.values)
        .map_err(|e| LoadError::Lua(format!("Failed to apply BarColor: {e}")))
}

/// Give a Cooldown the XML values of its own element, else of the nearest
/// template. It blings at its end only with a `<BlingTexture>` and `drawBling`.
pub(crate) fn apply_cooldown_xml(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    id: u64,
) {
    use crate::widget::WidgetType;
    let mut state = env.state().borrow_mut();
    let widget_type = state.widgets.get(id).map(|widget| widget.widget_type);
    if widget_type != Some(WidgetType::Cooldown) {
        return;
    }
    let chain = crate::xml::get_template_chain(inherits);
    let templates = chain.iter().rev().map(|entry| &entry.frame);
    let nearest_first: Vec<_> = std::iter::once(frame).chain(templates).collect();
    if let Some(widget) = state.widgets.get_mut_visual(id) {
        set_cooldown_xml_values(widget, &nearest_first);
    }
}

fn set_cooldown_xml_values(
    widget: &mut crate::widget::Frame,
    nearest_first: &[&crate::xml::FrameXml],
) {
    type Flag = fn(&crate::xml::FrameXml) -> Option<bool>;
    // One `DerefMut` call: the fields are then borrowed one by one.
    let cold = &mut **widget;
    let flags: [(&mut bool, Flag); 5] = [
        (&mut cold.cooldown_draw_bling, |f| f.draw_bling),
        (&mut cold.cooldown_draw_swipe, |f| f.draw_swipe),
        (&mut cold.cooldown_draw_edge, |f| f.draw_edge),
        (&mut cold.cooldown_reverse, |f| f.reverse),
        (&mut cold.cooldown_hide_countdown, |f| {
            f.hide_countdown_numbers
        }),
    ];
    for (field, read) in flags {
        if let Some(value) = nearest_first.iter().find_map(|source| read(source)) {
            *field = value;
        }
    }
    set_cooldown_minimum_and_bling(widget, nearest_first);
}

fn set_cooldown_minimum_and_bling(
    widget: &mut crate::widget::Frame,
    nearest_first: &[&crate::xml::FrameXml],
) {
    let minimum = nearest_first
        .iter()
        .find_map(|source| source.minimum_countdown_duration);
    if let Some(milliseconds) = minimum {
        widget.cooldown_min_countdown_duration_ms = milliseconds;
    }
    let bling = nearest_first
        .iter()
        .find_map(|source| source.bling_texture()?.file.clone());
    if let Some(file) = bling {
        widget.cooldown_bling_texture = Some(file);
    }
}

/// Create and apply the thumb texture declared by a Slider's `<ThumbTexture>`.
pub(crate) fn apply_thumb_texture(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    name: &str,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    let Some(thumb) = resolve_thumb_texture(frame, inherits) else {
        return Ok(());
    };
    let resolved = crate::xml::resolve_texture_inheritance(&thumb);
    let thumb_name = resolved_texture_name(&resolved, name, "__thumb_");
    let parent_ref = lua_frame_ref_by_id(id);
    let mut args = XmlLuaArgs::default();
    let name_arg = texture_name_argument(&resolved, &thumb_name);
    let mut code = build_thumb_texture_header(&parent_ref, &name_arg, &mut args);
    append_texture_common_properties(&mut code, &resolved, name, &mut args);
    append_thumb_texture_binding(&mut code, &resolved, &thumb_name, &mut args);
    code.push_str("        end\n");
    let declares = |frame: &crate::xml::FrameXml| frame.thumb_texture().is_some();
    with_slot_source(env, frame, inherits, declares, || {
        env.exec_with_args(&code, &args.values).map_err(|e| {
            LoadError::Lua(format!("Failed to create thumb texture on {}: {}", name, e))
        })
    })
}

type ColorSelectSelector = fn(&crate::xml::FrameChildElement) -> Option<&crate::xml::TextureXml>;

// Wheel, Value, Alpha: later relativeKey anchors can reference earlier textures.
const COLORSELECT_ROLES: [(&str, ColorSelectSelector); 6] = [
    ("ColorWheelTexture", |child| match child {
        crate::xml::FrameChildElement::ColorWheelTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorWheelThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorWheelThumbTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorValueTexture", |child| match child {
        crate::xml::FrameChildElement::ColorValueTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorValueThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorValueThumbTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorAlphaTexture", |child| match child {
        crate::xml::FrameChildElement::ColorAlphaTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorAlphaThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorAlphaThumbTexture(t) => Some(t),
        _ => None,
    }),
];

/// Bind the six ColorSelect texture declarations, including inherited slots.
/// Reuse getter-owned textures when template loading already created them.
pub(crate) fn apply_colorselect_textures(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    name: &str,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    for (role, select) in COLORSELECT_ROLES {
        let Some(texture) = resolve_colorselect_texture(frame, inherits, select) else {
            continue;
        };
        let declares =
            |frame: &crate::xml::FrameXml| frame.children.iter().any(|c| select(c).is_some());
        with_slot_source(env, frame, inherits, declares, || {
            apply_colorselect_texture(env, role, &texture, name, id)
        })?;
    }
    Ok(())
}

fn resolve_colorselect_texture(
    frame: &crate::xml::FrameXml,
    inherits: &str,
    select: ColorSelectSelector,
) -> Option<crate::xml::TextureXml> {
    frame.children.iter().find_map(select).cloned().or_else(|| {
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.children.iter().find_map(select).cloned())
    })
}

fn apply_colorselect_texture(
    env: &LoaderEnv<'_>,
    role: &str,
    texture: &crate::xml::TextureXml,
    name: &str,
    id: u64,
) -> Result<(), LoadError> {
    let texture = crate::xml::resolve_texture_inheritance(texture);
    let texture_name = resolved_texture_name(&texture, name, "__colorselect_");
    let mut args = XmlLuaArgs::default();
    let code = build_colorselect_texture_code(role, &texture, &texture_name, name, id, &mut args);
    env.exec_with_args(&code, &args.values)
        .map_err(|error| LoadError::Lua(format!("Failed to create {role} on {name}: {error}")))
}

fn build_colorselect_texture_code(
    role: &str,
    texture: &crate::xml::TextureXml,
    texture_name: &str,
    name: &str,
    id: u64,
    args: &mut XmlLuaArgs,
) -> String {
    let create = args.bind_texture_creator(false, false);
    let get = args.bind_special_texture_method(&format!("Get{role}"));
    let set = args.bind_special_texture_method(&format!("Set{role}"));
    let parent_ref = lua_frame_ref_by_id(id);
    let mut code = format!(
        "local parent = {parent_ref}\nif parent then\n    local thumb = {get}(parent)\n    if not thumb then\n        thumb = {create}(parent, {}, \"ARTWORK\")\n    end\n",
        texture_name_argument(texture, texture_name)
    );
    append_texture_common_properties(&mut code, texture, name, args);
    code.push_str(&format!("    {set}(parent, thumb)\n"));
    append_thumb_publication(&mut code, texture, texture_name, args);
    if let Some(parent_key) = texture.parent_key.as_deref() {
        code.push_str(&format!(
            "    {} = thumb\n",
            lua_table_field_ref("parent", parent_key)
        ));
    }
    code.push_str("end\n");
    code
}

fn resolve_thumb_texture(
    frame: &crate::xml::FrameXml,
    inherits: &str,
) -> Option<crate::xml::TextureXml> {
    if let Some(thumb) = frame.thumb_texture() {
        return Some(thumb.clone());
    }

    crate::xml::get_template_chain(inherits)
        .iter()
        .rev()
        .find_map(|entry| entry.frame.thumb_texture().cloned())
}

fn resolved_texture_name(
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    anonymous_prefix: &str,
) -> String {
    texture
        .name
        .as_ref()
        .map(|name| {
            crate::lua_api::globals::create_frame::replace_parent_prefix(name, parent_name)
                .into_owned()
        })
        .unwrap_or_else(|| format!("{}{}", anonymous_prefix, rand_id()))
}

fn texture_name_argument(texture: &crate::xml::TextureXml, name: &str) -> String {
    let named = texture.name.is_some() || !super::helpers::private_xml_children();
    super::helpers::lua_name_argument(named.then_some(name))
}

fn build_bar_texture_header(parent_ref: &str, name_arg: &str, args: &mut XmlLuaArgs) -> String {
    let create = args.bind_texture_creator(false, false);
    format!(
        r#"
        local parent = {parent_ref}
        if parent then
            local bar = {create}(parent, {name_arg}, "ARTWORK")
        "#,
    )
}

fn build_thumb_texture_header(parent_ref: &str, name_arg: &str, args: &mut XmlLuaArgs) -> String {
    let create = args.bind_texture_creator(false, false);
    let get = args.bind_special_texture_method("GetThumbTexture");
    let set = args.bind_special_texture_method("SetThumbTexture");
    format!(
        r#"
        local parent = {parent_ref}
        if parent then
            local thumb = {get}(parent)
            if not thumb then
                thumb = {create}(parent, {name_arg}, "ARTWORK")
                {set}(parent, thumb)
            end
        "#,
    )
}

fn append_bar_texture_properties(code: &mut String, bar: &crate::xml::TextureXml) {
    // An unsized BarTexture fills its status bar, not the atlas's intrinsic rect.
    append_texture_source_properties(code, "bar", bar, false);
    append_texture_color_property(code, "bar", bar);
}

fn append_texture_common_properties(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    append_texture_source_properties(code, "thumb", texture, texture.size.is_none());
    append_texture_size_property(code, "thumb", texture);
    append_texture_anchor_property(code, "thumb", texture, parent_name, args);
    append_texture_tex_coords_property(code, "thumb", texture);
    append_texture_color_property(code, "thumb", texture);
    if texture.hidden == Some(true) {
        code.push_str("            thumb:Hide()\n");
    }
}

fn append_thumb_texture_binding(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    thumb_name: &str,
    args: &mut XmlLuaArgs,
) {
    append_thumb_publication(code, texture, thumb_name, args);
    let set = args.bind_special_texture_method("SetThumbTexture");
    code.push_str(&format!("            {set}(parent, thumb)\n"));
    code.push_str("            parent.ThumbTexture = thumb\n");
    if let Some(parent_key) = texture.parent_key.as_deref() {
        let parent_field = lua_table_field_ref("parent", parent_key);
        code.push_str(&format!("            {parent_field} = thumb\n"));
    }
}

/// Publish the declared name also when the getter returned a texture that already existed.
fn append_thumb_publication(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    name: &str,
    args: &mut XmlLuaArgs,
) {
    if texture.name.is_some() {
        let publish = args.bind_region_publisher();
        let name = args.bind_string(name);
        code.push_str(&format!("            {publish}(thumb, {name})\n"));
    }
}

fn append_texture_source_properties(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
    default_atlas_size: bool,
) {
    if let Some(file) = &texture.file {
        code.push_str(&format!(
            "            {var_name}:SetTexture(\"{}\"{})\n",
            escape_lua_string(file),
            wrap_mode_suffix(texture, "")
        ));
    }
    if let Some(atlas) = &texture.atlas {
        let use_atlas_size = texture.use_atlas_size.unwrap_or(default_atlas_size);
        code.push_str(&format!(
            "            {var_name}:SetAtlas(\"{}\", {use_atlas_size}{})\n",
            escape_lua_string(atlas),
            wrap_mode_suffix(texture, "nil, nil, ")
        ));
    }
    if let Some(scale) = texture.scale {
        code.push_str(&format!("            {var_name}:SetScale({scale})\n"));
    }
}

fn append_texture_color_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    if let Some(color) = &texture.color {
        let method = texture_color_method(texture);
        let channels = lua_channels(color, 1.0).join(", ");
        code.push_str(&format!("            {var_name}:{method}({channels})\n"));
    }
}

fn append_texture_size_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    let Some(size) = &texture.size else {
        return;
    };
    let width = size
        .x
        .or_else(|| size.abs_dimension.as_ref().and_then(|dim| dim.x));
    let height = size
        .y
        .or_else(|| size.abs_dimension.as_ref().and_then(|dim| dim.y));
    match (width, height) {
        (Some(width), Some(height)) => code.push_str(&format!(
            "            {var_name}:SetSize({width}, {height})\n"
        )),
        (Some(width), None) => {
            code.push_str(&format!("            {var_name}:SetWidth({width})\n"))
        }
        (None, Some(height)) => {
            code.push_str(&format!("            {var_name}:SetHeight({height})\n"))
        }
        (None, None) => {}
    }
}

fn append_texture_anchor_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    if let Some(anchors) = &texture.anchors {
        code.push_str(&format!("            {var_name}:ClearAllPoints()\n"));
        code.push_str(&args.anchor_code(anchors, var_name, parent_name));
    } else if texture.set_all_points == Some(true) {
        code.push_str(&format!("            {var_name}:SetAllPoints(true)\n"));
    }
}

fn append_texture_tex_coords_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    let Some(coords) = &texture.tex_coords else {
        return;
    };
    if let (Some(left), Some(right), Some(top), Some(bottom)) =
        (coords.left, coords.right, coords.top, coords.bottom)
    {
        code.push_str(&format!(
            "            {var_name}:SetTexCoord({left}, {right}, {top}, {bottom})\n"
        ));
    }
}

/// Initialize tables expected by action bar OnLoad handlers.
/// Only runs Lua when the frame has a `numButtons` KeyValue (rare).
pub(crate) fn init_action_bar_tables(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    name: &str,
) {
    let has_num_buttons = frame
        .all_key_values()
        .any(|kv| kv.values.iter().any(|v| v.key == "numButtons"));
    if !has_num_buttons {
        return;
    }
    let code = format!(
        r#"do local f = {}
        if f and not f.actionButtons then
            f.actionButtons = {{}}
        end end"#,
        lua_global_ref(name)
    );
    let _ = env.exec(&code);
}
