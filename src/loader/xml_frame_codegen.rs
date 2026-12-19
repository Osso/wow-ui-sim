//! Lua code generation for XML frame creation.
//!
//! Builds the Lua source string that `create_frame_from_xml` executes to
//! instantiate a frame: CreateFrame call, parentKey, mixins, KeyValues,
//! attributes, and script handlers.

use rustc_hash::FxHashSet;

use super::helpers::{
    escape_lua_string, generate_scripts_code, lua_global_ref, lua_table_field_ref,
};

/// Build the complete Lua code string for creating a frame from XML.
pub(super) fn build_frame_lua_code(
    widget_type: &str,
    name: &str,
    explicit_parent: Option<&str>,
    inherits: &str,
    frame: &crate::xml::FrameXml,
    parent: &str,
    parent_ref_expr: &str,
) -> String {
    let key_values_initialized_during_create =
        !is_engine_root_frame(name) && frame.key_values().is_some();
    let mut lua_code = build_create_frame_code(
        widget_type,
        name,
        explicit_parent,
        inherits,
        frame,
        parent_ref_expr,
    );
    append_parent_key_code(&mut lua_code, frame, inherits, parent, parent_ref_expr);
    append_mixins_code(&mut lua_code, frame, inherits);
    if !key_values_initialized_during_create {
        append_key_values_code(&mut lua_code, frame, inherits);
    }
    append_xml_attributes_code(&mut lua_code, frame, "SetAttributeNoHandler");
    append_id_and_strata_code(&mut lua_code, frame);
    append_scripts_code(&mut lua_code, frame);
    lua_code
}

fn append_id_and_strata_code(lua_code: &mut String, frame: &crate::xml::FrameXml) {
    // SetID must be in the Lua chunk (not deferred to Rust direct-set) because
    // template child OnLoad handlers may call GetParent():GetID() during
    // fire_deferred_child_onloads, which runs before apply_xml_properties_direct.
    if let Some(id) = frame.xml_id {
        lua_code.push_str(&format!("\n        frame:SetID({})", id));
    }
    if let Some(strata) = frame.frame_strata.as_deref()
        && !strata.eq_ignore_ascii_case("PARENT")
        && crate::widget::FrameStrata::from_str(strata).is_some()
    {
        lua_code.push_str(&format!(
            "\n        frame:SetFrameStrata(\"{}\")",
            escape_lua_string(strata)
        ));
    }
}

/// Build the initial `CreateFrame(...)` Lua code.
fn build_create_frame_code(
    widget_type: &str,
    name: &str,
    parent: Option<&str>,
    inherits: &str,
    frame: &crate::xml::FrameXml,
    parent_ref_expr: &str,
) -> String {
    if is_engine_root_frame(name) {
        return format!("\n        local frame = {}\n        ", lua_global_ref(name));
    }
    let name = super::helpers::lua_name_argument(super::helpers::xml_frame_name(frame, name));
    let inherits_arg =
        super::helpers::lua_name_argument((!inherits.is_empty()).then_some(inherits));
    let parent_arg = parent.map_or_else(
        || "UIParent".to_owned(),
        |_| format!("{parent_ref_expr} or UIParent"),
    );
    let orphan_code = orphan_parentless_xml(parent, frame, inherits);
    let template_initializer_arg = build_key_values_initializer(frame)
        .map(|initializer| format!(", nil, {initializer}"))
        .unwrap_or_default();
    format!(
        r#"
        local frame = CreateFrame("{widget_type}", {name}, {parent_arg}, {inherits_arg}{template_initializer_arg}){orphan_code}
        "#,
    )
}

fn orphan_parentless_xml(
    parent: Option<&str>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) -> &'static str {
    // INFERRED R88h118: the parentless top-level scale template is designed
    // to match UIParent's scale without inheriting its visibility.
    // INFERRED R88h128: the parentless DefaultScaleFrame fullscreen root
    // is shown after UIParent is hidden by the original panel manager.
    let independent_root = inherits.split(',').any(|name| {
        matches!(
            name.trim(),
            "TopLevelParentScaleFrameTemplate" | "DefaultScaleFrame"
        )
    });
    let keep_implicit_parent =
        !independent_root && (frame.set_all_points == Some(true) || frame.toplevel == Some(true));
    if parent.is_none() && !keep_implicit_parent {
        "\n        frame:SetParent(nil)"
    } else {
        ""
    }
}

fn is_engine_root_frame(name: &str) -> bool {
    matches!(name, "UIParent" | "WorldFrame")
}

fn build_key_values_initializer(frame: &crate::xml::FrameXml) -> Option<String> {
    let mut body = String::new();
    append_key_values_code(&mut body, frame, "");
    (!body.is_empty()).then(|| format!("function(frame){body}\n        end"))
}

/// Append parentKey assignment so sibling frames can reference this frame.
///
/// Handles `$parent` prefix in parentKey (e.g. `$parent.CloseButton`)
/// which navigates up from the direct parent before setting the key.
fn append_parent_key_code(
    lua_code: &mut String,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    parent: &str,
    parent_ref_expr: &str,
) {
    if let Some(parent_key) = resolve_inherited_string(frame, inherits, |f| f.parent_key.as_ref()) {
        if let Some(key) = parent_key.strip_prefix("$parent.") {
            let parent_field = lua_table_field_ref("__pk", key);
            lua_code.push_str(&format!(
                r#"
        do local __pk = {}:GetParent(); if __pk then {} = frame end end
        "#,
                parent_ref_expr, parent_field
            ));
        } else {
            let parent_field = lua_table_field_ref(parent_ref_expr, &parent_key);
            lua_code.push_str(&format!(
                r#"
        {} = frame
        "#,
                parent_field
            ));
        }
    }
    append_parent_array_code(lua_code, frame, inherits, parent, parent_ref_expr);
}

/// Append parentArray insertion when the attribute is directly on this frame.
///
/// Template-inherited parentArray is handled by `apply_parent_array_from_template`
/// inside `CreateFrame`, so we only handle the direct-attribute case here.
fn append_parent_array_code(
    lua_code: &mut String,
    frame: &crate::xml::FrameXml,
    _inherits: &str,
    _parent: &str,
    parent_ref_expr: &str,
) {
    if let Some(parent_array) = frame.parent_array.as_ref() {
        let array_ref = lua_table_field_ref(parent_ref_expr, parent_array);
        lua_code.push_str(&format!(
            "\n        {array_ref} = {array_ref} or {{}}\n        \
             table.insert({array_ref}, frame)\n        ",
        ));
    }
}

fn resolve_inherited_string(
    frame: &crate::xml::FrameXml,
    inherits: &str,
    getter: impl Fn(&crate::xml::FrameXml) -> Option<&String>,
) -> Option<String> {
    getter(frame).cloned().or_else(|| {
        if inherits.is_empty() {
            return None;
        }
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| getter(&entry.frame).cloned())
    })
}

/// Append Mixin() calls for the frame's own (direct) mixins only.
///
/// Template-inherited mixins are already applied inside CreateFrame by
/// `apply_templates_from_registry` → `apply_single_template` → `apply_mixin`,
/// so we only need the frame's own mixin attribute here.
fn append_mixins_code(lua_code: &mut String, frame: &crate::xml::FrameXml, _inherits: &str) {
    // Only direct mixins — template mixins are applied during CreateFrame.
    for mixin in collect_frame_mixins(frame) {
        append_single_mixin_code(lua_code, &mixin);
    }
}

fn lua_option_string(value: Option<&str>) -> String {
    value
        .map(|value| format!("\"{}\"", escape_lua_string(value)))
        .unwrap_or_else(|| "nil".to_string())
}

fn append_single_mixin_code(lua_code: &mut String, mixin: &FrameMixin) {
    let name = &mixin.name;
    let lookup = match mixin.source.as_deref() {
        Some("secure") => format!("(__secureenv and rawget(__secureenv, \"{name}\")) or {name}"),
        Some("local") => format!("__wow_xml_lookup_local(\"{}\")", escape_lua_string(name)),
        _ => format!("__wow_resolve_xml_mixin(\"{}\")", escape_lua_string(name)),
    };
    let target_partition = lua_option_string(mixin.target_partition.as_deref());
    let inbound_partition = lua_option_string(mixin.inbound_partition.as_deref());
    let secure_delegates = mixin.secure_delegates.unwrap_or(false);
    lua_code.push_str(&format!(
        "\n        do local m = {lookup} if m then __wow_apply_xml_mixin(frame, m, {target_partition}, {inbound_partition}, {secure_delegates}) end end"
    ));
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FrameMixin {
    name: String,
    source: Option<String>,
    target_partition: Option<String>,
    inbound_partition: Option<String>,
    secure_delegates: Option<bool>,
}

fn collect_frame_mixins(frame: &crate::xml::FrameXml) -> Vec<FrameMixin> {
    let mut mixins = Vec::new();
    let mut seen = FxHashSet::default();
    append_attr_mixins(&mut mixins, &mut seen, frame.combined_mixin().as_deref());
    append_block_mixins(&mut mixins, &mut seen, frame.mixins());
    mixins
}

fn append_attr_mixins(
    mixins: &mut Vec<FrameMixin>,
    seen: &mut FxHashSet<String>,
    mixin_attr: Option<&str>,
) {
    for name in collect_mixins_from_attr(mixin_attr) {
        if seen.insert(name.clone()) {
            mixins.push(FrameMixin {
                name,
                source: None,
                target_partition: None,
                inbound_partition: None,
                secure_delegates: None,
            });
        }
    }
}

fn append_block_mixins(
    mixins: &mut Vec<FrameMixin>,
    seen: &mut FxHashSet<String>,
    mixins_xml: Option<&crate::xml::MixinsXml>,
) {
    let Some(mixins_xml) = mixins_xml else { return };
    for entry in &mixins_xml.entries {
        if seen.insert(entry.key.clone()) {
            mixins.push(FrameMixin {
                name: entry.key.clone(),
                source: entry.source.clone(),
                target_partition: entry.target_partition.clone(),
                inbound_partition: entry.inbound_partition.clone(),
                secure_delegates: entry.secure_delegates,
            });
        }
    }
}

/// Parse a comma-separated mixin attribute and append unique entries.
fn collect_mixins_from_attr(mixin_attr: Option<&str>) -> Vec<String> {
    let Some(mixin) = mixin_attr else {
        return Vec::new();
    };

    let mut mixins = Vec::new();
    let mut seen = FxHashSet::default();
    for mixin_name in mixin
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        let mixin_name = mixin_name.to_string();
        if seen.insert(mixin_name.clone()) {
            mixins.push(mixin_name);
        }
    }
    mixins
}

/// Append KeyValue assignments from the frame's own XML only.
///
/// Template-inherited key values are already applied inside CreateFrame by
/// `apply_templates_from_registry` → `apply_single_template` → `apply_key_values`.
fn append_key_values_code(lua_code: &mut String, frame: &crate::xml::FrameXml, _inherits: &str) {
    for kv in frame.all_key_values() {
        append_key_values_from_xml(lua_code, Some(kv));
    }
}

/// Append `frame.key = value` assignments for a KeyValues block.
fn append_key_values_from_xml(
    lua_code: &mut String,
    key_values: Option<&crate::xml::KeyValuesXml>,
) {
    if let Some(key_values) = key_values {
        for kv in &key_values.values {
            let value = format_key_value_lua(
                &kv.key,
                &kv.value,
                kv.value_type.as_deref(),
                kv.source.as_deref(),
            );
            let key = escape_lua_string(&kv.key);
            lua_code.push_str(&format!(
                r#"
        __wow_xml_set_key_value(frame, "{key}", {value})
        "#
            ));
        }
    }
}

/// Generate `var.key = value` assignments for a KeyValues block.
pub(super) fn generate_key_values_code(
    key_values: Option<&crate::xml::KeyValuesXml>,
    var_name: &str,
) -> String {
    let Some(key_values) = key_values else {
        return String::new();
    };
    let mut code = String::new();
    for kv in &key_values.values {
        let value = format_key_value_lua(
            &kv.key,
            &kv.value,
            kv.value_type.as_deref(),
            kv.source.as_deref(),
        );
        let field_ref = lua_table_field_ref(var_name, &kv.key);
        code.push_str(&format!("\n        {field_ref} = {value}\n        "));
    }
    code
}

/// Format a KeyValue's value as a Lua expression based on its type.
fn format_key_value_lua(
    key: &str,
    value: &str,
    value_type: Option<&str>,
    source: Option<&str>,
) -> String {
    match (value_type, source) {
        (Some("number"), _) => value
            .parse::<f64>()
            .map(|number| number.to_string())
            .unwrap_or_else(|_| "0".to_string()),
        (Some("boolean"), _) => {
            let truthy = value.eq_ignore_ascii_case("true")
                || value.parse::<f64>().is_ok_and(|number| number != 0.0);
            truthy.to_string()
        }
        (Some("global"), _) if !value.is_empty() => value.to_string(),
        (Some("global"), _) => "nil".to_string(),
        (Some("local"), _) | (_, Some("local")) => {
            let local_key = if value.is_empty() { key } else { value };
            format!(
                "__wow_xml_lookup_local(\"{}\")",
                escape_lua_string(local_key)
            )
        }
        _ => format!("\"{}\"", escape_lua_string(value)),
    }
}

/// Append SetAttribute calls for `<Attributes>` XML elements.
pub(crate) fn append_xml_attributes_code(
    lua_code: &mut String,
    frame: &crate::xml::FrameXml,
    method: &str,
) {
    if let Some(attrs) = frame.xml_attributes() {
        for attr in &attrs.entries {
            let value = match attr.attr_type.as_deref() {
                Some("number") => attr.value.as_deref().unwrap_or("0").to_string(),
                Some("boolean") => attr.value.as_deref().unwrap_or("false").to_lowercase(),
                Some("nil") => "nil".to_string(),
                _ => format!(
                    "\"{}\"",
                    escape_lua_string(attr.value.as_deref().unwrap_or(""))
                ),
            };
            lua_code.push_str(&format!(
                "\n        frame:{method}(\"{}\", {})",
                escape_lua_string(&attr.name),
                value
            ));
        }
    }
}

/// Append script handler registrations from the frame's Scripts element.
fn append_scripts_code(lua_code: &mut String, frame: &crate::xml::FrameXml) {
    if let Some(scripts) = frame.scripts_merged() {
        lua_code.push_str(&generate_scripts_code(&scripts));
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameMixin, collect_frame_mixins, collect_mixins_from_attr};

    #[test]
    fn collect_mixins_from_attr_keeps_first_unique_mixin_order() {
        let mixins =
            collect_mixins_from_attr(Some(" AlphaMixin, BetaMixin, AlphaMixin, , GammaMixin "));

        assert_eq!(
            mixins,
            vec![
                "AlphaMixin".to_string(),
                "BetaMixin".to_string(),
                "GammaMixin".to_string(),
            ]
        );
    }

    #[test]
    fn collect_frame_mixins_appends_block_entries_after_attr_entries() {
        let mut frame = crate::xml::FrameXml {
            mixin: Some("AlphaMixin".to_string()),
            ..Default::default()
        };
        frame.children.push(crate::xml::FrameChildElement::Mixins(
            crate::xml::MixinsXml {
                entries: vec![
                    crate::xml::MixinXml {
                        key: "SecureMixin".to_string(),
                        source: Some("secure".to_string()),
                        target_partition: Some("public".to_string()),
                        inbound_partition: Some("forbidden".to_string()),
                        secure_delegates: Some(true),
                    },
                    crate::xml::MixinXml {
                        key: "AlphaMixin".to_string(),
                        source: Some("secure".to_string()),
                        target_partition: None,
                        inbound_partition: None,
                        secure_delegates: None,
                    },
                ],
            },
        ));

        assert_eq!(
            collect_frame_mixins(&frame),
            vec![
                FrameMixin {
                    name: "AlphaMixin".to_string(),
                    source: None,
                    target_partition: None,
                    inbound_partition: None,
                    secure_delegates: None,
                },
                FrameMixin {
                    name: "SecureMixin".to_string(),
                    source: Some("secure".to_string()),
                    target_partition: Some("public".to_string()),
                    inbound_partition: Some("forbidden".to_string()),
                    secure_delegates: Some(true),
                },
            ]
        );
    }
}
