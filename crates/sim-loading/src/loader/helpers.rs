//! Helper functions for path resolution and code generation.

pub(crate) use sim_base::loader::helpers::XML_HELPER_LOCALS;
pub use sim_base::loader::helpers::escape_lua_string;
pub(crate) use sim_base::loader::helpers::handler_params;
pub(crate) use sim_base::loader::helpers::inline_argument_locals;
pub(crate) use sim_base::loader::helpers::inline_wrapper_source;
pub(crate) use sim_base::loader::helpers::installed_scripts;
pub(crate) use sim_base::loader::helpers::intrinsic_binding_index;
pub(crate) use sim_base::loader::helpers::named_handler;
pub(crate) use sim_base::loader::helpers::private_xml_children;
pub use sim_base::loader::helpers::rand_id;
pub use sim_base::loader::helpers::resolve_child_name;
#[cfg(test)]
pub use sim_base::loader::helpers::resolve_lua_escapes;
pub(crate) use sim_base::loader::helpers::script_clears_handler;
pub(crate) use sim_base::loader::helpers::uses_native_xml_wrapper_text;
use std::path::{Path, PathBuf};

use crate::lua_api::frame::methods::text_attribute_event::script_input::ScriptInput;
use crate::lua_api::script_helpers::ScriptBinding;
pub use crate::paths::find_case_insensitive;
use sim_addon_source::normalize_virtual_path;

/// Local name under which host chunks receive the evaluate helper.
const EVALUATE_SCRIPT_LOCAL: &str = "__wow_evaluate_xml_wrapper";
/// Local name of the helper that tells whether an object takes a script.
const ACCEPT_SCRIPT_LOCAL: &str = "__wow_accept_xml_script";
/// Local name of the function that the `method` or `function` of a script gives.
const NAMED_HANDLER_LOCAL: &str = "__wow_named_handler";
/// Local name of the helper that installs a script in a binding slot.
const SET_SCRIPT_BINDING_LOCAL: &str = "__wow_set_script_binding";

/// Normalize Windows-style paths (backslashes) to Unix-style (forward slashes).
pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
}

/// Resolve a path with case-insensitive matching (WoW is case-insensitive on Windows/macOS).
pub fn resolve_path_case_insensitive(base: &Path, path: &str) -> Option<PathBuf> {
    let components: Vec<&str> = path.split('/').collect();
    let mut current = base.to_path_buf();

    for component in &components {
        if component.is_empty() {
            continue;
        }
        // Try exact match first
        let exact = current.join(component);
        if exact.exists() {
            current = exact;
        } else if let Some(entry) = find_case_insensitive(&current, component) {
            current = entry;
        } else {
            return None;
        }
    }
    if current.exists() {
        Some(current)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
enum ResolveBase {
    InterfaceAddons,
    XmlDir,
    AddonRoot,
}

pub fn resolve_xml_path_with_virtual(
    xml_dir: &Path,
    addon_root: &Path,
    xml_virtual_dir: &str,
    addon_virtual_root: &str,
    file: &str,
) -> (PathBuf, String) {
    let normalized = normalize_path(file);
    let (path, base) = resolve_path_and_base(xml_dir, addon_root, &normalized);
    let virtual_dir = match base {
        ResolveBase::InterfaceAddons => "",
        ResolveBase::XmlDir => xml_virtual_dir,
        ResolveBase::AddonRoot => addon_virtual_root,
    };
    (path, normalize_virtual_path(virtual_dir, &normalized))
}

/// Resolve a path relative to xml_dir, with fallback to addon_root.
/// Some addons use paths relative to addon root instead of the XML file location.
/// Uses case-insensitive matching for compatibility with WoW (Windows/macOS).
pub fn resolve_path_with_fallback(xml_dir: &Path, addon_root: &Path, file: &str) -> PathBuf {
    let normalized = normalize_path(file);
    resolve_path_and_base(xml_dir, addon_root, &normalized).0
}

fn resolve_path_and_base(
    xml_dir: &Path,
    addon_root: &Path,
    normalized: &str,
) -> (PathBuf, ResolveBase) {
    if let Some(interface_path) = resolve_interface_addons_path(addon_root, normalized) {
        return (interface_path, ResolveBase::InterfaceAddons);
    }
    // Try case-sensitive first (faster)
    let primary = xml_dir.join(normalized);
    if primary.exists() {
        return (primary, ResolveBase::XmlDir);
    }
    // Try case-insensitive in xml_dir
    if let Some(resolved) = resolve_path_case_insensitive(xml_dir, normalized) {
        return (resolved, ResolveBase::XmlDir);
    }
    // Try case-sensitive fallback to addon root
    let fallback = addon_root.join(normalized);
    if fallback.exists() {
        return (fallback, ResolveBase::AddonRoot);
    }
    // Try case-insensitive in addon_root
    if let Some(resolved) = resolve_path_case_insensitive(addon_root, normalized) {
        return (resolved, ResolveBase::AddonRoot);
    }
    // Return primary path (will result in error with correct path)
    (primary, ResolveBase::XmlDir)
}

fn resolve_interface_addons_path(addon_root: &Path, normalized: &str) -> Option<PathBuf> {
    let suffix = normalized.split("Interface/AddOns/").nth(1)?;
    let addons_root = find_addons_root(addon_root)?;
    let candidate = addons_root.join(suffix);

    if candidate.exists() {
        return Some(candidate);
    }

    resolve_path_case_insensitive(&addons_root, suffix)
}

fn find_addons_root(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .find(|ancestor| ancestor.file_name().and_then(|name| name.to_str()) == Some("AddOns"))
        .map(Path::to_path_buf)
}

/// Get size values from a SizeXml, checking both direct attributes and AbsDimension.
pub fn get_size_values(size: &crate::xml::SizeXml) -> (Option<f32>, Option<f32>) {
    if size.x.is_some() || size.y.is_some() {
        (size.x, size.y)
    } else if let Some(abs) = &size.abs_dimension {
        (abs.x, abs.y)
    } else {
        (None, None)
    }
}

fn is_lua_identifier(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first == '_' || first.is_ascii_alphabetic()) {
        return false;
    }
    chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

/// Return a Lua field access expression for a string key.
///
/// Uses dot syntax for identifier-safe keys and bracket syntax otherwise.
pub fn lua_table_field_ref(table_expr: &str, key: &str) -> String {
    if is_lua_identifier(key) {
        format!("{table_expr}.{key}")
    } else {
        format!(r#"{table_expr}["{}"]"#, escape_lua_string(key))
    }
}

pub(super) fn emit_region_size(region: &str, size: Option<&crate::xml::SizeXml>) -> String {
    let Some(size) = size else {
        return String::new();
    };
    match get_size_values(size) {
        (Some(x), Some(y)) => format!("\n        {region}:SetSize({x}, {y})\n        "),
        (Some(x), None) => format!("\n        {region}:SetWidth({x})\n        "),
        (None, Some(y)) => format!("\n        {region}:SetHeight({y})\n        "),
        (None, None) => String::new(),
    }
}

pub fn emit_region_parent_refs(region: &str, links: &[crate::xml::ParentLink]) -> String {
    let mut code = String::new();
    for link in links {
        if let Some(key) = &link.key {
            let parent_field = lua_table_field_ref("parent", key);
            code.push_str(&format!("\n        {parent_field} = {region}\n        "));
        }
        if let Some(key) = &link.array {
            let array_ref = lua_table_field_ref("parent", key);
            code.push_str(&format!(
                "\n        {array_ref} = {array_ref} or {{}}\n        table.insert({array_ref}, {region})\n        "
            ));
        }
    }
    code
}

/// Install the scripts of each node of a region, so that `inherit` sees the handler of the earlier
/// node. Then run `OnLoad`, and `OnShow` if the region is visible: the last step of the load of a
/// region, inside the factory call (clean-room answer 477, Q3).
pub fn region_scripts_code(region: &str, nodes: &[crate::xml::ScriptsXml]) -> String {
    let installs = nodes
        .iter()
        .map(|scripts| generate_scripts_code_for_target(region, scripts));
    let mut code: String = installs.collect();
    let runs = |scripts: &crate::xml::ScriptsXml| {
        !scripts.on_load.is_empty() || !scripts.on_show.is_empty()
    };
    if nodes.iter().any(runs) {
        code.push_str(&REGION_LOAD_SCRIPTS_LUA.replace("REGION", region));
    }
    code
}

const REGION_LOAD_SCRIPTS_LUA: &str = r#"
        for _, __name in ipairs({"OnLoad", "OnShow"}) do
            local __handler = (__name == "OnLoad" or REGION:IsVisible()) and REGION:GetScript(__name)
            if __handler then
                local __ok, __err = pcall(__handler, REGION)
                if not __ok then
                    local __report = GetGlobalEnvironment().debug.getregistry()["__report_script_error"]
                    if __report then
                        local __region = REGION.GetName and REGION:GetName() or "?"
                        __report("[" .. __name .. "] " .. tostring(__region) .. ": " .. tostring(__err))
                    else
                        error(__err)
                    end
                end
            end
        end
        "#;

/// Copy of one mixin into a region, as `Mixin` does it. A mixin that a region template
/// declares does not take the source of the code that instantiates it
/// (INFERRED); a tagged field of the mixin still spreads its tag.
pub fn region_mixin_code(target: &str, mixin: &str, from_template: bool) -> String {
    let call = if from_template {
        "securecall(__wow_xml_mixin, "
    } else {
        "__wow_xml_mixin("
    };
    format!("\n{call}{target}, \"{}\")\n", escape_lua_string(mixin))
}

pub fn lua_name_argument(name: Option<&str>) -> String {
    name.map_or_else(
        || "nil".into(),
        |name| format!("\"{}\"", escape_lua_string(name)),
    )
}

pub fn resolve_region_name(name: Option<&str>, parent: &str, prefix: &str) -> Option<String> {
    if private_xml_children() && name.is_none() {
        return None;
    }
    Some(resolve_child_name(name, parent, prefix))
}

/// Get the x/y offset from an anchor element.
pub fn resolve_anchor_offset(anchor: &crate::xml::AnchorXml) -> (f32, f32) {
    if let Some(offset) = &anchor.offset {
        if let Some(abs) = &offset.abs_dimension {
            (abs.x.unwrap_or(0.0), abs.y.unwrap_or(0.0))
        } else {
            (offset.x.unwrap_or(0.0), offset.y.unwrap_or(0.0))
        }
    } else {
        (anchor.x.unwrap_or(0.0), anchor.y.unwrap_or(0.0))
    }
}

/// Resolve a relativeKey expression like "$parent.$parent.ScrollFrame" into a Lua expression.
///
/// Handles `$parent` both as a complete segment (`$parent.Foo`) and as a prefix
/// (`$parentPanelContainer`), matching WoW's substitution behavior.
fn resolve_relative_key(key: &str, parent_expr: &str) -> String {
    let has_parent_ref =
        key.contains("$parent") || key.contains("$Parent") || key.contains("$parentKey");
    if !has_parent_ref {
        return key.to_string();
    }

    let mut expr = String::new();
    for segment in key.split('.') {
        resolve_segment(segment, parent_expr, &mut expr);
    }

    if expr.is_empty() {
        parent_expr.to_string()
    } else {
        expr
    }
}

/// Resolve the `childKey` of a `MaskedTexture` into a Lua expression.
///
/// The key starts at `parent`, the frame that owns the mask, so its first
/// `$parent` is the parent of that frame: `$parent.GlowSheen.Sheen` of the mask
/// frame `GlowMasks` is a sibling of `GlowMasks` in Blizzard_ItemUpgradeUI.xml.
pub fn resolve_masked_texture_key(key: &str) -> String {
    if strip_parent_prefix(key).is_some() {
        resolve_relative_key(key, "parent:GetParent()")
    } else {
        resolve_relative_key(&format!("$parent.{key}"), "parent")
    }
}

/// Resolve a single dot-separated segment of a relativeKey expression.
///
/// `$parent` / `$Parent` / `$parentKey` → navigate to parent.
/// `$parentFoo` → navigate to parent, then index `["Foo"]`.
/// Anything else → index `["segment"]`.
fn resolve_segment(segment: &str, parent_expr: &str, expr: &mut String) {
    let parent_suffix = strip_parent_prefix(segment);

    if let Some(suffix) = parent_suffix {
        // Navigate to parent: first $parent uses parent_expr, subsequent use :GetParent()
        if expr.is_empty() {
            expr.push_str(parent_expr);
        } else {
            *expr = format!("{expr}:GetParent()");
        }
        if !suffix.is_empty() {
            *expr = format!("{expr}[\"{}\"]", escape_lua_string(suffix));
        }
    } else if !segment.is_empty() {
        *expr = format!("{expr}[\"{}\"]", escape_lua_string(segment));
    }
}

/// Strip a `$parent`/`$Parent`/`$parentKey` prefix from a segment, returning
/// the remaining suffix (empty string for exact matches like `$parent`).
/// Returns `None` if the segment doesn't start with a parent marker.
fn strip_parent_prefix(segment: &str) -> Option<&str> {
    if segment == "$parentKey" {
        return Some("");
    }
    segment
        .strip_prefix("$parent")
        .or_else(|| segment.strip_prefix("$Parent"))
}

fn append_script_handler_with_options(
    code: &mut String,
    target: &str,
    handler_name: &str,
    script: &crate::xml::ScriptBodyXml,
    default_binding: Option<u8>,
) {
    let binding = intrinsic_binding_index(script.intrinsic_order.as_deref()).or(default_binding);
    if script_clears_handler(script) {
        emit_clear_handler(code, target, handler_name, binding);
        return;
    }
    let Some(new_handler) = build_handler_expr(target, handler_name, script) else {
        emit_clear_handler(code, target, handler_name, binding);
        return;
    };
    if script.method.is_none()
        && script.function.is_none()
        && script.inherit.is_none()
        && binding.is_none()
    {
        let setter = script_setter(target, handler_name, script);
        emit_handler_with_compile_marker(code, target, handler_name, &setter, &new_handler);
        return;
    }
    if let Some(binding) = binding {
        emit_set_script_binding(code, target, handler_name, binding, &new_handler);
    } else {
        emit_ordinary(handler_name, script, target, code, &new_handler);
    }
}

/// The start of the call that installs a handler of `script`, up to the
/// handler argument. `SetScript` switches input on, so an
/// `autoEnableInput="false"` script of a frame goes through the binding helper.
/// Regions keep `SetScript`: the simulator does not read their mouse attributes.
fn script_setter(target: &str, handler_name: &str, script: &crate::xml::ScriptBodyXml) -> String {
    let quiet = target == "frame"
        && script.auto_enable_input == Some(false)
        && ScriptInput::of_handler(handler_name).is_some();
    if quiet {
        let normal = ScriptBinding::Normal as u8;
        format!("{SET_SCRIPT_BINDING_LOCAL}({target}, \"{handler_name}\", {normal}, ")
    } else {
        format!("{target}:SetScript(\"{handler_name}\", ")
    }
}

fn emit_handler_with_compile_marker(
    code: &mut String,
    target: &str,
    handler_name: &str,
    setter: &str,
    new_handler: &str,
) {
    let failed_key = format!("__wow_failed_{handler_name}");
    // Assign fields directly: a `scriptsUseGivenEnv` chunk may see no globals.
    code.push_str(&format!(
        "\n        do local __wow_handler = {new_handler}\n        if __wow_handler ~= nil then {target}.{failed_key} = nil; {setter}__wow_handler) else {target}.{failed_key} = true; {target}:SetScript(\"{handler_name}\", nil) end end\n        "
    ));
}

fn emit_clear_handler(code: &mut String, target: &str, name: &str, binding: Option<u8>) {
    if let Some(binding) = binding {
        emit_set_script_binding(code, target, name, binding, "nil");
    } else {
        code.push_str(&format!(
            "\n        {target}:SetScript(\"{name}\", nil)\n        "
        ));
    }
}

fn emit_ordinary(
    handler_name: &str,
    script: &crate::xml::ScriptBodyXml,
    target: &str,
    code: &mut String,
    new_handler: &str,
) {
    let setter = script_setter(target, handler_name, script);
    let chain =
        |new_first| chained_handler_lua(target, handler_name, &setter, new_handler, new_first);
    match script.inherit.as_deref() {
        Some("prepend") => code.push_str(&chain(false)),
        Some("append") => code.push_str(&chain(true)),
        _ => code.push_str(&format!("\n        {setter}{new_handler})\n        ")),
    }
}

fn emit_set_script_binding(
    code: &mut String,
    target: &str,
    handler_name: &str,
    binding: u8,
    handler_expr: &str,
) {
    code.push_str(&format!(
        "\n        {SET_SCRIPT_BINDING_LOCAL}({target}, \"{handler_name}\", {binding}, {handler_expr})\n        "
    ));
}

/// Lua for a handler that wraps the existing one.
/// WoW semantics: "prepend"/"append" describe the INHERITED handler's position:
///   inherit="prepend" → inherited (old) runs first, instance (new) second → new_first=false
///   inherit="append"  → instance (new) runs first, inherited (old) second → new_first=true
fn chained_handler_lua(
    target: &str,
    handler_name: &str,
    setter: &str,
    new_handler: &str,
    new_first: bool,
) -> String {
    let (first, second) = if new_first {
        ("__new", "__old")
    } else {
        ("__old", "__new")
    };
    format!(
        r#"
        do
            local __old = {target}:GetScript("{handler_name}")
            local __new = {new_handler}
            local __registry = GetGlobalEnvironment().debug.getregistry()
            if __old and __new then
                local __chain = __registry["__wow_chain_scripts"]
                {setter}__chain({first}, {second}))
            else
                {setter}__new)
            end
        end
        "#
    )
}

/// Build the Lua expression for a script handler (without setting it).
/// A named handler comes from the call that [`push_script_install`] writes.
fn build_handler_expr(
    target: &str,
    handler_name: &str,
    script: &crate::xml::ScriptBodyXml,
) -> Option<String> {
    if named_handler(script).is_some() {
        return Some(NAMED_HANDLER_LOCAL.to_owned());
    }
    build_inline_handler_expr(target, handler_name, script)
}

fn build_inline_handler_expr(
    target: &str,
    handler_name: &str,
    script: &crate::xml::ScriptBodyXml,
) -> Option<String> {
    let body = script.body.as_deref()?;
    if body.trim().is_empty() {
        return None;
    }
    if uses_native_xml_wrapper_text() {
        let local = EVALUATE_SCRIPT_LOCAL;
        let source = inline_wrapper_source(handler_name, body);
        let line = script.source_line.unwrap_or(0);
        let declaration = script.declaration_id.unwrap_or(0);
        let chunk = format!("*UnknownFile:{line}_{handler_name}");
        return Some(format!(
            "{local}({target}, \"{}\", \"{}\", {declaration})",
            escape_lua_string(&source),
            escape_lua_string(&chunk)
        ));
    }
    let body = body.trim();
    let params = handler_params(handler_name);
    let locals = inline_argument_locals(handler_name);
    Some(format!(
        "function({params})\n            {locals}\n            {body}\n        end"
    ))
}

/// Generate Lua code for setting script handlers.
pub fn generate_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    generate_scripts_code_for_target("frame", scripts)
}

/// As [`generate_scripts_code`] for an XML element that is a frame.
pub(crate) fn generate_frame_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    use crate::lua_api::frame::methods::text_attribute_event::every_frame_accepts_xml_script;
    generate_checked_scripts_code("frame", scripts, None, every_frame_accepts_xml_script)
}

pub fn generate_intrinsic_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    generate_scripts_code_for_target_with_options("frame", scripts, Some(0))
}

/// As [`generate_scripts_code`] for an object without `SetScript`: the client
/// installs the scripts of an `<Actor>` with no Lua method (clean-room answer 249).
pub fn generate_methodless_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    let normal = crate::lua_api::script_helpers::ScriptBinding::Normal as u8;
    generate_scripts_code_for_target_with_options("frame", scripts, Some(normal))
}

/// Generate Lua code for setting script handlers on a named Lua variable.
pub fn generate_scripts_code_for_target(target: &str, scripts: &crate::xml::ScriptsXml) -> String {
    generate_scripts_code_for_target_with_options(target, scripts, None)
}

fn generate_scripts_code_for_target_with_options(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    generate_checked_scripts_code(target, scripts, default_binding, |_| false)
}

/// `accepted` names the scripts that install without a test of the object.
fn generate_checked_scripts_code(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
    accepted: fn(&str) -> bool,
) -> String {
    let mut code = String::new();
    for (handler_name, script) in &scripts.precompile {
        if named_handler(script).is_none()
            && let Some(expr) = build_inline_handler_expr(target, handler_name, script)
        {
            code.push_str(&format!("\n        do local _ = {expr} end\n        "));
        }
    }
    for (handler_name, script) in installed_scripts(scripts) {
        let mut install = String::new();
        append_script_handler_with_options(
            &mut install,
            target,
            handler_name,
            script,
            default_binding,
        );
        let named = named_handler(script);
        if named.is_none() && accepted(handler_name) {
            code.push_str(&install);
        } else {
            push_script_install(&mut code, target, handler_name, named, &install);
        }
    }
    code
}

/// A script installs only on an object that takes it. The same call looks up the named handler,
/// and warns when it does not exist.
fn push_script_install(
    code: &mut String,
    target: &str,
    handler_name: &str,
    named: Option<(&str, &str)>,
    install: &str,
) {
    let named = named.map_or(String::new(), |(kind, name)| {
        format!(", \"{kind}\", \"{}\"", escape_lua_string(name))
    });
    code.push_str(&format!(
        "\n        do local __accepted, {NAMED_HANDLER_LOCAL} = {ACCEPT_SCRIPT_LOCAL}({target}, \"{handler_name}\"{named}) if __accepted then {install} end end\n        "
    ));
}

#[cfg(test)]
#[path = "helpers_tests.rs"]
mod helpers_tests;
