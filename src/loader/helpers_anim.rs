//! Animation group code generation helpers.

use super::helpers::{XML_HELPER_LOCALS, escape_lua_string, generate_scripts_code_for_target};
use super::xml_color::lua_channels;
use crate::lua_api::animation::AnimationType;

/// Generate Lua code for creating an animation group and its child animations from XML.
pub fn generate_animation_group_code(
    anim_group: &crate::xml::AnimationGroupXml,
    frame_ref: &str,
) -> String {
    let mut code = String::new();

    emit_anim_group_header(&mut code, anim_group, frame_ref);
    emit_anim_group_references(&mut code, anim_group, frame_ref);
    emit_anim_group_body(&mut code, anim_group);
    code.push_str("\n        end\n        ");

    code
}

fn emit_anim_group_header(
    code: &mut String,
    anim_group: &crate::xml::AnimationGroupXml,
    frame_ref: &str,
) {
    code.push_str(&format!(
        "\n        do\n        local __ag = {frame_ref}:CreateAnimationGroup({})\n        ",
        lua_opt_str(anim_group.name.as_deref()),
    ));
}

pub(crate) fn generate_animation_group_template_code(name: &str) -> Result<String, String> {
    let template = crate::xml::get_anim_group_template(name)
        .ok_or_else(|| format!("unknown animation group template: {name}"))?;
    let mut code = format!("local __ag, {XML_HELPER_LOCALS} = ...\n");
    emit_anim_group_body(&mut code, &template);
    Ok(code)
}

fn emit_anim_group_body(code: &mut String, group: &crate::xml::AnimationGroupXml) {
    emit_anim_group_props(code, group);
    emit_mixins(code, "__ag", &crate::xml::collect_anim_group_mixins(group));
    emit_inherited_anim_group_children(code, group);
    emit_anim_group_children(code, group);
    emit_anim_group_on_load(code);
}

fn emit_anim_group_references(
    code: &mut String,
    anim_group: &crate::xml::AnimationGroupXml,
    frame_ref: &str,
) {
    if let Some(parent_key) = animation_group_parent_key(anim_group) {
        code.push_str(&format!(
            "\n        {frame_ref}.{parent_key} = __ag\n        "
        ));
    }
    if let Some(parent_array) = &anim_group.parent_array {
        let parent_array = escape_lua_string(parent_array);
        code.push_str(&format!(
            "\n        {frame_ref}[\"{parent_array}\"] = {frame_ref}[\"{parent_array}\"] or {{}}\n        \
             table.insert({frame_ref}[\"{parent_array}\"], __ag)\n        ",
        ));
    }
}

/// The use site can override the key; a virtual template's name is not an instance name.
fn animation_group_parent_key(anim_group: &crate::xml::AnimationGroupXml) -> Option<String> {
    anim_group.parent_key.clone().or_else(|| {
        anim_group
            .inherits
            .as_deref()?
            .rsplit(',')
            .find_map(|name| crate::xml::get_anim_group_template(name.trim())?.parent_key)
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

/// Emit child elements from inherited AnimationGroup templates.
fn emit_inherited_anim_group_children(
    code: &mut String,
    anim_group: &crate::xml::AnimationGroupXml,
) {
    let Some(ref inherits) = anim_group.inherits else {
        return;
    };
    for parent_name in inherits.split(',').map(|s| s.trim()) {
        if let Some(parent) = crate::xml::get_anim_group_template(parent_name) {
            // Apply looping from template if not overridden
            if anim_group.looping.is_none() {
                emit_str_call(code, "__ag", "SetLooping", parent.looping.as_deref());
            }
            emit_anim_group_children(code, &parent);
        }
    }
}

/// Emit child elements (scripts, keyvalues, animations) for an animation group.
fn emit_anim_group_children(code: &mut String, anim_group: &crate::xml::AnimationGroupXml) {
    for element in &anim_group.elements {
        match element {
            crate::xml::AnimationElement::Scripts(scripts) => {
                code.push_str(&generate_scripts_code_for_target("__ag", scripts));
            }
            crate::xml::AnimationElement::KeyValues(kv) => {
                emit_anim_key_values(code, kv, "__ag");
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

/// Emit KeyValue assignments for an animation group.
fn emit_anim_key_values(code: &mut String, kv: &crate::xml::KeyValuesXml, target: &str) {
    for key_value in &kv.values {
        let value = match key_value.value_type.as_deref() {
            Some("number") => key_value.value.clone(),
            Some("boolean") => key_value.value.to_lowercase(),
            _ => format!("\"{}\"", escape_lua_string(&key_value.value)),
        };
        code.push_str(&format!(
            "\n        {target}.{} = {}\n        ",
            key_value.key, value
        ));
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
        crate::xml::AnimationElement::TextureCoordTranslation(a) => {
            Some(("TextureCoordTranslation", a))
        }
        crate::xml::AnimationElement::Animation(a) => Some(("Animation", a)),
        _ => None,
    }
}

/// Emit a `Mixin()` call for each named table.
fn emit_mixins(code: &mut String, target: &str, mixins: &[String]) {
    for mixin in mixins {
        code.push_str(&format!(
            "\n        if {mixin} then Mixin({target}, {mixin}) end\n        "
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
    let mut layers = match animation_template_layers(anim.inherits.as_deref()) {
        Ok(templates) => templates,
        Err(error) => return format!("error(\"{}\")\n", escape_lua_string(&error)),
    };
    layers.push(anim.clone());
    let mut code = String::from("\n        do\n");
    emit_animation_header(&mut code, anim, anim_type);
    emit_animation_attributes(&mut code, &layers, AnimationType::from_str(anim_type));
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
    let mut code = String::from("local __anim = ...\n");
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

fn animation_template_layers(
    inherits: Option<&str>,
) -> Result<Vec<crate::xml::AnimationXml>, String> {
    inherits
        .map(crate::xml::resolve_animation_templates)
        .transpose()
        .map(Option::unwrap_or_default)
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

fn emit_animation_path_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    emit_str_call(code, "__anim", "SetCurveType", anim.curve.as_deref());
    let Some(points) = &anim.control_points else {
        return;
    };
    for (index, point) in points.points.iter().enumerate() {
        let order = index + 1;
        code.push_str(&format!(
            "\ndo local __point = __anim:CreateControlPoint({}, nil, {order})\n__point:SetOffset({}, {})\nend\n",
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
}

fn emit_animation_color_props(code: &mut String, anim: &crate::xml::AnimationXml) {
    for (method, color) in [
        ("SetStartColor", &anim.start_color),
        ("SetEndColor", &anim.end_color),
    ] {
        if let Some(color) = color {
            let channels = lua_channels(color, 1.0).join(", ");
            code.push_str(&format!("\n__anim:{method}(CreateColor({channels}))\n"));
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
