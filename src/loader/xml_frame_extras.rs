//! Extra frame helpers: animations, bar textures, action bar init.

use crate::lua_api::LoaderEnv;

use super::error::LoadError;
use super::helpers::{emit_region_parent_refs, escape_lua_string, rand_id};
use super::helpers_anim::animation_groups_code;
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
    let mut args = XmlLuaArgs::default();
    let mut anim_code = format!(
        r#"
            local frame = {}
            "#,
        args.bind_frame_id(frame_id)
    );
    anim_code.push_str(&animation_groups_code(groups, "frame"));
    if let Err(e) = env.exec_with_args(&anim_code, &args.values) {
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
    for_each_slot_element(
        env,
        frame,
        inherits,
        crate::xml::FrameXml::bar_texture,
        |holder, bar| {
            create_bar_texture(env, bar, name, id)?;
            // Only the element that holds `<BarTexture>` gives its `drawLayer` to the fill
            // (clean-room answer 456, part 4).
            set_slot_layer(env, id, holder.draw_layer.as_deref(), |bar| {
                bar.statusbar_bar_id
            })
        },
    )?;
    apply_bar_color(env, frame, inherits, id)
}

/// Run `create` with the slot element of each template and the template, under its source, then
/// with that of the frame.
fn for_each_slot_element(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    declared: fn(&crate::xml::FrameXml) -> Option<&crate::xml::TextureXml>,
    create: impl Fn(&crate::xml::FrameXml, &crate::xml::TextureXml) -> Result<(), LoadError>,
) -> Result<(), LoadError> {
    for entry in crate::xml::get_template_chain(inherits).iter() {
        let Some(texture) = declared(&entry.frame) else {
            continue;
        };
        let source = env
            .with_state(|state| {
                crate::lua_api::globals::create_frame::template_source(state, entry)
            })
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        with_loader_source(env, source.as_deref(), || create(&entry.frame, texture))?;
    }
    declared(frame).map_or(Ok(()), |texture| create(frame, texture))
}

/// Move the texture of a slot to an XML `drawLayer`; without one it keeps the layer of the setter.
fn set_slot_layer(
    env: &LoaderEnv<'_>,
    id: u64,
    layer: Option<&str>,
    slot_texture: fn(&crate::widget::Frame) -> Option<u64>,
) -> Result<(), LoadError> {
    let Some(layer) = layer.and_then(crate::widget::DrawLayer::from_str) else {
        return Ok(());
    };
    env.with_state(|state| {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        let texture = sim.widgets.get(id).and_then(slot_texture);
        if let Some(texture) = texture.and_then(|texture| sim.widgets.get_mut_visual(texture)) {
            texture.draw_layer = layer;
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
    let bar = crate::xml::resolve_texture_inheritance(bar);
    let bar_name = resolved_texture_name(&bar, name, "__bar_");
    let mut args = XmlLuaArgs::default();
    let parent_ref = args.bind_frame_id(id);
    let name_arg = texture_name_argument(&bar, &bar_name, &mut args);
    let mut code = build_bar_texture_header(&parent_ref, &name_arg, &mut args);
    append_bar_texture_properties(&mut code, &bar);
    let set_bar = args.bind_special_texture_method("SetStatusBarTexture");
    code.push_str(&format!("            {set_bar}(parent, bar)\n"));
    code.push_str(&emit_region_parent_refs("bar", &bar.parent_links));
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
    let parent_ref = args.bind_frame_id(id);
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
    use crate::lua_api::frame::methods::widgets::cooldown::ensure_edge_region;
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
    ensure_edge_region(&mut state, id);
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
    if let Some(degrees) = nearest_first.iter().find_map(|source| source.rotation) {
        widget.rotation = degrees.to_radians();
    }
    set_cooldown_minimum_and_bling(widget, nearest_first);
    set_cooldown_swipe_and_edge(widget, nearest_first);
}

fn set_cooldown_swipe_and_edge(
    widget: &mut crate::widget::Frame,
    nearest_first: &[&crate::xml::FrameXml],
) {
    let swipes = nearest_first.iter().filter_map(|f| f.swipe_texture());
    let (file, color) = nearest_file_and_color(swipes);
    if file.is_some() {
        widget.cooldown_swipe_texture = file;
    }
    if let Some(color) = color {
        crate::lua_api::frame::methods::widgets::cooldown::store_swipe_color(widget, color);
    }
    let edges = nearest_first.iter().filter_map(|f| f.edge_texture());
    let (file, color) = nearest_file_and_color(edges);
    if file.is_some() {
        widget.cooldown_edge_texture = file;
    }
    if let Some(color) = color {
        widget.cooldown_edge_color = color;
    }
}

/// The file and the color of the nearest elements that give them. INFERRED: a file without
/// `<Color>` is white, and a `<Color>` without a file keeps the file of the template.
fn nearest_file_and_color<'a>(
    mut nearest_first: impl Iterator<Item = &'a crate::xml::TextureXml> + Clone,
) -> (Option<String>, Option<crate::widget::Color>) {
    let file = nearest_first.clone().find_map(|t| t.file.clone());
    let color = nearest_first
        .find(|texture| texture.file.is_some() || texture.color.is_some())
        .map(|texture| match &texture.color {
            Some(color) => super::xml_color::widget_color(color, 0.0),
            None => crate::widget::Color::new(1.0, 1.0, 1.0, 1.0),
        });
    (file, color)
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

/// Create a thumb texture for each `<ThumbTexture>` element, templates first. The last one is the
/// thumb; the slider hides the others (clean-room answer 449, part 7C). A thumb takes the
/// `drawLayer` of the Slider element that holds it (answer 454).
pub(crate) fn apply_thumb_texture(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    name: &str,
    inherits: &str,
    id: u64,
) -> Result<(), LoadError> {
    let declared = crate::xml::FrameXml::thumb_texture;
    for_each_slot_element(env, frame, inherits, declared, |slider, thumb| {
        create_thumb_texture(env, thumb, name, id)?;
        set_slot_layer(env, id, slider.draw_layer.as_deref(), |slider| {
            slider.children_keys.get("ThumbTexture").copied()
        })
    })
}

/// `SetThumbTexture` shows the texture and clears its points: `hidden` and anchors have no effect.
/// Only a written `parentKey` or `parentArray` makes a field on the slider (answer 449, 7C.2).
fn create_thumb_texture(
    env: &LoaderEnv<'_>,
    thumb: &crate::xml::TextureXml,
    name: &str,
    id: u64,
) -> Result<(), LoadError> {
    let thumb = crate::xml::resolve_texture_inheritance(thumb);
    let thumb_name = resolved_texture_name(&thumb, name, "__thumb_");
    let mut args = XmlLuaArgs::default();
    let create = args.bind_texture_creator(false, false);
    let set = args.bind_special_texture_method("SetThumbTexture");
    let parent_ref = args.bind_frame_id(id);
    let name_arg = texture_name_argument(&thumb, &thumb_name, &mut args);
    let mut code = format!(
        "local parent = {parent_ref}\nif parent then\n    local thumb = {create}(parent, {name_arg}, \"ARTWORK\")\n"
    );
    append_texture_source_properties(&mut code, "thumb", &thumb, thumb.size.is_none());
    append_texture_size_property(&mut code, "thumb", &thumb);
    append_texture_tex_coords_property(&mut code, "thumb", &thumb);
    append_texture_color_property(&mut code, "thumb", &thumb);
    code.push_str(&format!("    {set}(parent, thumb)\n"));
    code.push_str(&emit_region_parent_refs("thumb", &thumb.parent_links));
    code.push_str("end\n");
    env.exec_with_args(&code, &args.values)
        .map_err(|e| LoadError::Lua(format!("Failed to create thumb texture on {name}: {e}")))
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
    let parent_ref = args.bind_frame_id(id);
    let name_arg = texture_name_argument(texture, texture_name, args);
    let mut code = format!(
        "local parent = {parent_ref}\nif parent then\n    local thumb = {get}(parent)\n    if not thumb then\n        thumb = {create}(parent, {name_arg}, \"ARTWORK\")\n    end\n"
    );
    append_texture_common_properties(&mut code, texture, name, args);
    code.push_str(&format!("    {set}(parent, thumb)\n"));
    append_thumb_publication(&mut code, texture, texture_name, args);
    code.push_str(&emit_region_parent_refs("thumb", &texture.parent_links));
    code.push_str("end\n");
    code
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

fn texture_name_argument(
    texture: &crate::xml::TextureXml,
    name: &str,
    args: &mut XmlLuaArgs,
) -> String {
    let named = texture.name.is_some() || !super::helpers::private_xml_children();
    args.bind_region_name(named.then_some(name))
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
    code.push_str(&super::xml_texture::pixel_grid_code(var_name, texture));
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
    if texture.set_all_points == Some(true) {
        code.push_str(&format!("            {var_name}:SetAllPoints(true)\n"));
    } else if texture.anchors.is_some() {
        code.push_str(&format!("            {var_name}:ClearAllPoints()\n"));
    }
    if let Some(anchors) = &texture.anchors {
        code.push_str(&args.anchor_code(anchors, var_name, parent_name));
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
    let has_num_buttons = frame.all_key_values().any(|kv| {
        kv.values
            .iter()
            .any(|v| v.key.as_deref() == Some("numButtons"))
    });
    if !has_num_buttons {
        return;
    }
    let mut args = XmlLuaArgs::default();
    let code = format!(
        r#"do local f = {}
        if f and not f.actionButtons then
            f.actionButtons = {{}}
        end end"#,
        args.bind_frame_ref(name)
    );
    let _ = env.exec_with_args(&code, &args.values);
}
