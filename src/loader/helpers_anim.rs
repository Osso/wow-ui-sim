//! Animation group code generation helpers.

use super::helpers::{
    XML_HELPER_LOCALS, emit_region_parent_refs, escape_lua_string, generate_scripts_code_for_target,
};
use super::xml_color::lua_channels;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::animation::AnimationType;

/// Code that creates the animation groups of an object. A virtual group becomes a template.
pub(super) fn animation_groups_code<'a>(
    groups: impl IntoIterator<Item = &'a crate::xml::AnimationGroupXml>,
    object: &str,
) -> String {
    let mut code = String::new();
    for group in groups {
        if group.is_virtual != Some(true) {
            code.push_str(&generate_animation_group_code(group, object));
        } else if let Some(name) = &group.name {
            crate::xml::register_anim_group_template(name, group.clone());
        }
    }
    code
}

/// Generate Lua code for creating an animation group and its child animations from XML.
pub fn generate_animation_group_code(
    anim_group: &crate::xml::AnimationGroupXml,
    frame_ref: &str,
) -> String {
    let anim_group = crate::xml::resolve_anim_group_inheritance(anim_group);
    let mut code = String::new();

    emit_anim_group_header(&mut code, &anim_group, frame_ref);
    emit_anim_group_body(&mut code, &anim_group, frame_ref);
    code.push_str("\n        end\n        ");

    code
}

/// The loader calls the factory itself: a VectorGraphics has animation groups in XML, but no
/// `CreateAnimationGroup` method (clean-room answer 484).
fn emit_anim_group_header(
    code: &mut String,
    anim_group: &crate::xml::AnimationGroupXml,
    frame_ref: &str,
) {
    code.push_str(&format!(
        "\n        do\n        local __ag = __wow_xml_animation_group({frame_ref}, {})\n        ",
        lua_opt_str(anim_group.name.as_deref()),
    ));
}

pub(crate) fn generate_animation_group_template_code(name: &str) -> Result<String, String> {
    let template = crate::xml::get_anim_group_template(name)
        .ok_or_else(|| format!("unknown animation group template: {name}"))?;
    let mut code = format!("local __ag, {XML_HELPER_LOCALS} = ...\n");
    let group = crate::xml::resolve_anim_group_inheritance(&template);
    emit_anim_group_body(&mut code, &group, "__ag:GetParent()");
    Ok(code)
}

/// `group` is resolved: it holds the values and elements of its templates.
fn emit_anim_group_body(code: &mut String, group: &crate::xml::AnimationGroupXml, owner: &str) {
    for name in &group.missing_templates {
        code.push_str(&missing_template_code(Some(name)));
    }
    let links = emit_region_parent_refs("__ag", &group.parent_links);
    if !links.is_empty() {
        code.push_str(&format!("\ndo local parent = {owner}\n{links}\nend\n"));
    }
    emit_anim_group_props(code, group);
    let mixins = crate::xml::xml_template_names(group.mixin.as_deref());
    emit_mixins(code, "__ag", mixins);
    emit_anim_group_children(code, group);
    emit_anim_group_on_load(code);
}

/// The warning about an inherited name without a template. The load continues.
fn missing_template_code(name: Option<&str>) -> String {
    name.map_or_else(String::new, |name| {
        let name = escape_lua_string(name);
        format!("\n__wow_xml_missing_template(\"{name}\")\n")
    })
}

fn emit_anim_group_props(code: &mut String, anim_group: &crate::xml::AnimationGroupXml) {
    emit_str_call(code, "__ag", "SetLooping", anim_group.looping.as_deref());
    if anim_group.set_to_final_alpha == Some(true) {
        code.push_str("\n        __ag:SetToFinalAlpha(true)\n        ");
    }
}

fn emit_anim_group_on_load(code: &mut String) {
    code.push_str(
        "\n        do local __onLoad = __ag.GetScript and __ag:GetScript(\"OnLoad\")\n        if type(__onLoad) == \"function\" then __onLoad(__ag) end end\n        ",
    );
}

/// Emit child elements (scripts, keyvalues, animations) for an animation group.
fn emit_anim_group_children(code: &mut String, anim_group: &crate::xml::AnimationGroupXml) {
    for element in &anim_group.elements {
        match element {
            crate::xml::AnimationElement::Scripts(scripts) => {
                code.push_str(&generate_scripts_code_for_target("__ag", scripts));
            }
            crate::xml::AnimationElement::KeyValues(kv) => {
                code.push_str(&super::xml_frame_codegen::generate_key_values_code(
                    Some(kv),
                    "__ag",
                ));
            }
            crate::xml::AnimationElement::Unknown => {}
            _ => {
                if let Some((type_str, xml)) = resolve_animation_element(element) {
                    code.push_str(&generate_animation_code(xml, type_str));
                }
            }
        }
    }
}

/// Resolve an AnimationElement variant to its type string and XML data.
fn resolve_animation_element(
    element: &crate::xml::AnimationElement,
) -> Option<(&str, &crate::xml::AnimationXml)> {
    match element {
        crate::xml::AnimationElement::Alpha(a) => Some(("Alpha", a)),
        crate::xml::AnimationElement::Translation(a) => Some(("Translation", a)),
        crate::xml::AnimationElement::LineTranslation(a) => Some(("LineTranslation", a)),
        crate::xml::AnimationElement::Rotation(a) => Some(("Rotation", a)),
        crate::xml::AnimationElement::Scale(a) => Some(("Scale", a)),
        crate::xml::AnimationElement::LineScale(a) => Some(("LineScale", a)),
        crate::xml::AnimationElement::Path(a) => Some(("Path", a)),
        crate::xml::AnimationElement::FlipBook(a) => Some(("FlipBook", a)),
        crate::xml::AnimationElement::VertexColor(a) => Some(("VertexColor", a)),
        crate::xml::AnimationElement::TextureCoordTranslation(a) => Some(("TextureCoord", a)),
        crate::xml::AnimationElement::RadialProgress(a) if cfg!(modern_retail_api) => {
            Some(("RadialProgress", a))
        }
        crate::xml::AnimationElement::Animation(a) => Some(("Animation", a)),
        _ => None,
    }
}

/// Emit the copy of each named mixin.
fn emit_mixins(code: &mut String, target: &str, mixins: impl IntoIterator<Item = impl AsRef<str>>) {
    for mixin in mixins {
        code.push_str(&super::helpers::region_mixin_code(
            target,
            mixin.as_ref(),
            false,
        ));
    }
}

/// Format an optional string as a Lua string literal or "nil".
fn lua_opt_str(s: Option<&str>) -> String {
    match s.filter(|s| !s.is_empty()) {
        Some(s) => format!("\"{}\"", escape_lua_string(s)),
        None => "nil".to_string(),
    }
}

/// Append a Lua method call with a single numeric argument if the value is Some.
fn emit_num_call(code: &mut String, target: &str, method: &str, val: Option<f32>) {
    if let Some(v) = val {
        code.push_str(&format!("\n        {target}:{method}({v})\n        "));
    }
}

/// Append a Lua method call with a single string argument if the value is Some.
fn emit_str_call(code: &mut String, target: &str, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        code.push_str(&format!(
            "\n        {target}:{method}(\"{}\")\n        ",
            escape_lua_string(v)
        ));
    }
}

/// Append a Lua method call with two numeric arguments if either value is Some.
fn emit_pair_call(
    code: &mut String,
    target: &str,
    method: &str,
    a: Option<f32>,
    b: Option<f32>,
    default: f32,
) {
    if a.is_some() || b.is_some() {
        code.push_str(&format!(
            "\n        {target}:{method}({}, {})\n        ",
            a.unwrap_or(default),
            b.unwrap_or(default)
        ));
    }
}

/// Generate Lua code for a single animation element within a group.
fn generate_animation_code(anim: &crate::xml::AnimationXml, anim_type: &str) -> String {
    let (mut layers, missing) = crate::xml::resolve_animation_templates(anim.inherits.as_deref());
    layers.push(anim.clone());
    let mut code = missing_template_code(missing.as_deref());
    code.push_str("\n        do\n");
    emit_animation_header(&mut code, anim, anim_type);
    emit_animation_attributes(&mut code, &layers, AnimationType::from_lua_name(anim_type));
    for layer in &layers {
        emit_animation_content(&mut code, layer);
    }
    code.push_str(ANIMATION_ON_LOAD);
    code.push_str("\n        end\n");
    code
}

/// Emit the attributes and the mixins of the nodes that the factory applies.
pub(crate) fn generate_animation_attributes_code(
    layers: &[crate::xml::AnimationXml],
    anim_type: AnimationType,
) -> String {
    let mut code = format!("local __anim, {XML_HELPER_LOCALS} = ...\n");
    emit_animation_attributes(&mut code, layers, anim_type);
    code
}

/// Emit the key values and scripts of one factory node.
pub(crate) fn generate_animation_content_code(node: &crate::xml::AnimationXml) -> String {
    let mut code = format!("local __anim, {XML_HELPER_LOCALS} = ...\n");
    emit_animation_content(&mut code, node);
    code
}

pub(crate) fn generate_animation_on_load_code() -> String {
    format!("local __anim = ...\n{ANIMATION_ON_LOAD}")
}

/// Emit the attributes of all nodes (templates first), then their mixins. An XML attribute thus
/// never calls a mixin method, and a script `method` of a template finds the last mixin.
fn emit_animation_attributes(
    code: &mut String,
    layers: &[crate::xml::AnimationXml],
    anim_type: AnimationType,
) {
    for layer in layers {
        emit_animation_properties(code, layer, anim_type);
    }
    emit_mixins(
        code,
        "__anim",
        &crate::xml::collect_animation_mixins(layers),
    );
}

/// Emit the attributes that an animation of this type has. A template can be of another type than
/// the animation that inherits it; the attributes of only that other type have no effect.
fn emit_animation_properties(
    code: &mut String,
    anim: &crate::xml::AnimationXml,
    anim_type: AnimationType,
) {
    emit_animation_timing_props(code, anim);
    emit_animation_target_props(code, anim);
    match anim_type {
        AnimationType::Alpha => emit_animation_alpha_props(code, anim),
        AnimationType::VertexColor => emit_animation_color_props(code, anim),
        AnimationType::FlipBook => emit_animation_flipbook_props(code, anim),
        AnimationType::Path => emit_animation_path_props(code, anim),
        AnimationType::Translation
        | AnimationType::LineTranslation
        | AnimationType::TextureCoordTranslation => emit_animation_offset_props(code, anim),
        AnimationType::Scale | AnimationType::LineScale => {
            emit_animation_scale_props(code, anim);
            emit_animation_origin_props(code, anim);
        }
        AnimationType::Rotation => {
            emit_num_call(code, "__anim", "SetDegrees", anim.degrees);
            emit_animation_origin_props(code, anim);
        }
        AnimationType::RadialProgress if cfg!(modern_retail_api) => {
            emit_num_call(code, "__anim", "SetFromPercent", anim.from_percent);
            emit_num_call(code, "__anim", "SetToPercent", anim.to_percent);
        }
        AnimationType::RadialProgress | AnimationType::Animation => {}
    }
}

fn emit_animation_origin_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    if let Some(origin) = &anim.origin {
        code.push_str(&format!(
            "\n__anim:SetOrigin({}, {}, {})\n",
            lua_opt_str(origin.point.as_deref().or(Some("CENTER"))),
            origin.x.unwrap_or(0.0),
            origin.y.unwrap_or(0.0)
        ));
    }
}

fn emit_animation_content(code: &mut String, anim: &crate::xml::AnimationXml) {
    if let Some(values) = &anim.key_values {
        code.push_str(&super::xml_frame_codegen::generate_key_values_code(
            Some(values),
            "__anim",
        ));
    }
    if let Some(scripts) = &anim.scripts {
        code.push_str(&generate_scripts_code_for_target("__anim", scripts));
    }
}

/// VERIFIED (clean-room 268): the points have the numbers 0, 1, 2 in the order of
/// the document, those of the template first.
fn emit_animation_path_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_str_call(code, "__anim", "SetCurveType", anim.curve.as_deref());
    let Some(points) = &anim.control_points else {
        return;
    };
    for point in &points.points {
        code.push_str(&format!(
            "\ndo local __point = __anim:CreateControlPoint({}, nil, #{{__anim:GetControlPoints()}})\n__point:SetOffset({}, {})\nend\n",
            lua_opt_str(point.name.as_deref()),
            point.offset_x.unwrap_or(0.0),
            point.offset_y.unwrap_or(0.0),
        ));
    }
}

const ANIMATION_ON_LOAD: &str =
    "\n do local onLoad = __anim:GetScript(\"OnLoad\"); if onLoad then onLoad(__anim) end end\n";

fn emit_animation_header(code: &mut String, anim: &crate::xml::AnimationXml, anim_type: &str) {
    code.push_str(&format!(
        "\n        local __anim = __ag:CreateAnimation(\"{anim_type}\", {})\n        ",
        lua_opt_str(anim.name.as_deref()),
    ));

    if let Some(parent_key) = &anim.parent_key {
        code.push_str(&format!("\n        __ag.{parent_key} = __anim\n        "));
    }
}

fn emit_animation_timing_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_num_call(code, "__anim", "SetDuration", anim.duration);
    if let Some(order) = anim.order {
        code.push_str(&format!("\n        __anim:SetOrder({order})\n        "));
    }
    emit_num_call(code, "__anim", "SetStartDelay", anim.start_delay);
    emit_num_call(code, "__anim", "SetEndDelay", anim.end_delay);
    emit_str_call(code, "__anim", "SetSmoothing", anim.smoothing.as_deref());
}

fn emit_animation_alpha_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_num_call(code, "__anim", "SetFromAlpha", anim.from_alpha);
    emit_num_call(code, "__anim", "SetToAlpha", anim.to_alpha);
    if ACTIVE == ClientProfile::Wrath {
        emit_num_call(code, "__anim", "SetChange", anim.change);
    }
}

fn emit_animation_color_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    for (method, color) in [
        ("SetStartColor", &anim.start_color),
        ("SetEndColor", &anim.end_color),
    ] {
        if let Some(color) = color {
            let [r, g, b, a] = lua_channels(color, 1.0);
            code.push_str(&format!(
                "\n__anim:{method}({{ r = {r}, g = {g}, b = {b}, a = {a} }})\n"
            ));
        }
    }
}

fn emit_animation_offset_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_pair_call(
        code,
        "__anim",
        "SetOffset",
        anim.offset_x,
        anim.offset_y,
        0.0,
    );
}

/// VERIFIED (clean-room 140): the plain pair applies first, From second and To
/// third. A missing axis of a supplied pair is 0, which the setters raise to
/// the minimum; a missing To axis takes the plain attribute if there is one.
fn emit_animation_scale_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_pair_call(code, "__anim", "SetScale", anim.scale_x, anim.scale_y, 0.0);
    emit_pair_call(
        code,
        "__anim",
        "SetScaleFrom",
        anim.from_scale_x,
        anim.from_scale_y,
        0.0,
    );
    if anim.to_scale_x.is_none() && anim.to_scale_y.is_none() {
        return;
    }
    emit_pair_call(
        code,
        "__anim",
        "SetScaleTo",
        anim.to_scale_x.or(anim.scale_x),
        anim.to_scale_y.or(anim.scale_y),
        0.0,
    );
}

fn emit_animation_target_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_str_call(code, "__anim", "SetChildKey", anim.child_key.as_deref());
    emit_str_call(code, "__anim", "SetTargetName", anim.target.as_deref());
    emit_str_call(code, "__anim", "SetTargetKey", anim.target_key.as_deref());
}

fn emit_animation_flipbook_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    // FlipBook properties
    if let Some(rows) = anim.flip_book_rows {
        code.push_str(&format!(
            "\n        __anim:SetFlipBookRows({rows})\n        "
        ));
    }
    if let Some(cols) = anim.flip_book_columns {
        code.push_str(&format!(
            "\n        __anim:SetFlipBookColumns({cols})\n        "
        ));
    }
    if let Some(frames) = anim.flip_book_frames {
        code.push_str(&format!(
            "\n        __anim:SetFlipBookFrames({frames})\n        "
        ));
    }
}
