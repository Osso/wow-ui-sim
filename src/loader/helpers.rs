//! Helper functions for path resolution and code generation.

use std::path::{Path, PathBuf};

pub use crate::paths::find_case_insensitive;
use sim_addon_source::{SET_SCRIPT_BINDING_GLOBAL, normalize_virtual_path};

/// Local name under which host chunks receive the evaluate helper.
const EVALUATE_SCRIPT_LOCAL: &str = "__wow_evaluate_xml_wrapper";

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

/// Generate a unique ID for anonymous frames using an atomic counter.
pub fn rand_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Resolve Lua string escape sequences stored as literal text.
///
/// Global strings from WoW CSV contain Lua escape sequences like `\32` (space)
/// that are stored as literal backslash + digits in our Rust data. This function
/// interprets them the same way Lua would when parsing a string literal.
pub fn resolve_lua_escapes(s: &str) -> std::borrow::Cow<'_, str> {
    // Fast path: no backslashes means no escapes to resolve
    if !s.contains('\\') {
        return std::borrow::Cow::Borrowed(s);
    }
    let bytes = s.as_bytes();
    let mut result = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i = apply_lua_escape(bytes, i, &mut result);
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    std::borrow::Cow::Owned(result)
}

/// Decode one Lua escape sequence starting at `i` (which must be `\\`).
/// Returns the index after the consumed escape.
fn apply_lua_escape(bytes: &[u8], i: usize, result: &mut String) -> usize {
    let escape = bytes[i + 1];
    if let Some(ch) = simple_lua_escape_char(escape) {
        result.push(ch);
        return i + 2;
    }

    if escape.is_ascii_digit() {
        return decode_decimal_escape(bytes, i, result);
    }

    result.push('\\');
    i + 1
}

fn simple_lua_escape_char(byte: u8) -> Option<char> {
    match byte {
        b'a' => Some('\x07'),
        b'b' => Some('\x08'),
        b'f' => Some('\x0C'),
        b'n' => Some('\n'),
        b'r' => Some('\r'),
        b't' => Some('\t'),
        b'v' => Some('\x0B'),
        b'\\' => Some('\\'),
        b'"' => Some('"'),
        b'\'' => Some('\''),
        _ => None,
    }
}

/// Decode a decimal escape like `\32` or `\255`. Returns index after consumed bytes.
fn decode_decimal_escape(bytes: &[u8], i: usize, result: &mut String) -> usize {
    let mut val: u32 = 0;
    let mut j = i + 1;
    let end = (i + 4).min(bytes.len());
    while j < end && bytes[j].is_ascii_digit() {
        val = val * 10 + (bytes[j] - b'0') as u32;
        j += 1;
    }
    if val <= 255 {
        result.push(val as u8 as char);
    }
    j
}

/// Escape a string for use in Lua code.
pub fn escape_lua_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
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

pub(super) fn emit_region_parent_refs(
    region: &str,
    parent_key: Option<&str>,
    parent_array: Option<&str>,
) -> String {
    let mut code = String::new();
    if let Some(key) = parent_key {
        let parent_field = lua_table_field_ref("parent", key);
        code.push_str(&format!("\n        {parent_field} = {region}\n        "));
    }
    if let Some(key) = parent_array {
        let array_ref = lua_table_field_ref("parent", key);
        code.push_str(&format!(
            "\n        {array_ref} = {array_ref} or {{}}\n        table.insert({array_ref}, {region})\n        "
        ));
    }
    code
}

/// `Mixin` call for one mixin of a region. A mixin that a region template
/// declares does not take the source of the code that instantiates it
/// (INFERRED); a tagged field of the mixin still spreads its tag.
pub fn region_mixin_code(target: &str, mixin: &str, from_template: bool) -> String {
    let call = if from_template {
        "securecall(Mixin, "
    } else {
        "Mixin("
    };
    format!("\nif {mixin} then {call}{target}, {mixin}) end\n")
}

/// Return a Lua expression that references a frame by its global name.
///
/// Uses `_G["name"]` to safely handle frame names containing characters
/// that aren't valid in Lua identifiers (e.g., `$TankMarkerCheckButton`).
pub fn lua_frame_ref_by_id(id: u64) -> String {
    format!("debug.getregistry().__rilua_frame_refs[{id}]")
}

pub fn lua_global_ref(name: &str) -> String {
    if let Some(id) = name
        .strip_prefix("__frame_")
        .and_then(|suffix| suffix.parse::<u64>().ok())
    {
        return lua_frame_ref_by_id(id);
    }
    format!("_G[\"{}\"]", escape_lua_string(name))
}

/// On these clients, anonymous children are addressed by their frame ID,
/// not by publishing a loader-generated name in the Lua environment.
pub(crate) fn private_xml_children() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

pub(crate) fn xml_frame_name<'a>(
    frame: &crate::xml::FrameXml,
    resolved: &'a str,
) -> Option<&'a str> {
    (frame.name.is_some() || !private_xml_children()).then_some(resolved)
}

pub(crate) fn lua_name_argument(name: Option<&str>) -> String {
    name.map_or_else(
        || "nil".into(),
        |name| format!("\"{}\"", escape_lua_string(name)),
    )
}

pub(crate) fn resolve_region_name(
    name: Option<&str>,
    parent: &str,
    prefix: &str,
) -> Option<String> {
    if private_xml_children() && name.is_none() {
        return None;
    }
    Some(resolve_child_name(name, parent, prefix))
}

/// Resolve a child widget name, replacing $parent with parent name.
/// Returns the resolved name, or generates a random one with the given prefix.
pub fn resolve_child_name(name: Option<&str>, parent_name: &str, prefix: &str) -> String {
    name.map(|n| n.replace("$parent", parent_name))
        .unwrap_or_else(|| format!("{}{}", prefix, rand_id()))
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
pub(super) fn resolve_masked_texture_key(key: &str) -> String {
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

/// Resolve the relative target for an anchor.
///
/// - `parent_expr`: Lua expression for $parent in relativeKey (e.g. `"parent"` or a frame name)
/// - `parent_name`: actual parent name for $parent substitution in relativeTo strings
/// - `default_relative`: value when no relativeTo is specified (e.g. `"nil"` or `"parent"`)
fn resolve_anchor_relative(
    anchor: &crate::xml::AnchorXml,
    parent_expr: &str,
    parent_name: &str,
    default_relative: &str,
    global_ref: &mut impl FnMut(&str) -> String,
) -> String {
    if let Some(key) = anchor.relative_key.as_deref() {
        return resolve_relative_key(key, parent_expr);
    }
    match anchor.relative_to.as_deref() {
        Some("$parent") => parent_expr.to_string(),
        Some(name) => {
            let name = name
                .replace("$parent", parent_name)
                .replace("$Parent", parent_name);
            global_ref(&name)
        }
        None => default_relative.to_string(),
    }
}

/// Generate Lua SetPoint calls for a list of anchors.
///
/// - `target_var`: the Lua variable to call SetPoint on (e.g. `"frame"`, `"fs"`, `"tex"`)
/// - `parent_expr`: Lua expression for $parent in relativeKey
/// - `parent_name`: actual parent name for $parent replacement in relativeTo
/// - `default_relative`: value when no relativeTo is specified
pub fn generate_set_point_code(
    anchors: &crate::xml::AnchorsXml,
    target_var: &str,
    parent_expr: &str,
    parent_name: &str,
    default_relative: &str,
) -> String {
    generate_set_point_code_with_refs(
        anchors,
        target_var,
        parent_expr,
        parent_name,
        default_relative,
        lua_global_ref,
    )
}

pub(super) fn generate_set_point_code_with_refs(
    anchors: &crate::xml::AnchorsXml,
    target_var: &str,
    parent_expr: &str,
    parent_name: &str,
    default_relative: &str,
    mut global_ref: impl FnMut(&str) -> String,
) -> String {
    let mut code = String::new();
    for anchor in &anchors.anchors {
        let point = anchor.point.as_deref().unwrap_or("TOPLEFT");
        let relative_point = anchor.relative_point.as_deref().unwrap_or(point);
        let (x, y) = resolve_anchor_offset(anchor);
        let rel = resolve_anchor_relative(
            anchor,
            parent_expr,
            parent_name,
            default_relative,
            &mut global_ref,
        );
        // relativeKey chains can reference frames that don't exist yet at load
        if anchor.relative_key.is_some() {
            let key = anchor.relative_key.as_deref().unwrap_or_default();
            code.push_str(&format!(
                r#"
        {}:SetPoint("{}", "{}", "{}", {}, {})
        "#,
                target_var,
                point,
                escape_lua_string(key),
                relative_point,
                x,
                y
            ));
        } else {
            code.push_str(&format!(
                r#"
        {}:SetPoint("{}", {}, "{}", {}, {})
        "#,
                target_var, point, rel, relative_point, x, y
            ));
        }
    }
    code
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
        emit_handler_with_compile_marker(code, target, handler_name, &new_handler);
        return;
    }
    if let Some(binding) = binding {
        emit_set_script_binding(code, target, handler_name, binding, &new_handler);
    } else {
        emit_ordinary(handler_name, script, target, code, &new_handler);
    }
}

fn emit_handler_with_compile_marker(
    code: &mut String,
    target: &str,
    handler_name: &str,
    new_handler: &str,
) {
    let failed_key = format!("__wow_failed_{handler_name}");
    // Assign fields directly: a `scriptsUseGivenEnv` chunk may see no globals.
    code.push_str(&format!(
        "\n        do local __wow_handler = {new_handler}\n        if __wow_handler ~= nil then {target}.{failed_key} = nil; {target}:SetScript(\"{handler_name}\", __wow_handler) else {target}.{failed_key} = true; {target}:SetScript(\"{handler_name}\", nil) end end\n        "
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
    match script.inherit.as_deref() {
        Some("prepend") => emit_chained_handler(code, target, handler_name, new_handler, false),
        Some("append") => emit_chained_handler(code, target, handler_name, new_handler, true),
        _ => code.push_str(&format!(
            "\n        {target}:SetScript(\"{handler_name}\", {new_handler})\n        "
        )),
    }
}

pub(crate) fn intrinsic_binding_index(order: Option<&str>) -> Option<u8> {
    match order {
        Some("precall") => Some(0),
        Some("postcall") => Some(2),
        _ => None,
    }
}

fn emit_set_script_binding(
    code: &mut String,
    target: &str,
    handler_name: &str,
    binding: u8,
    handler_expr: &str,
) {
    let helper = SET_SCRIPT_BINDING_GLOBAL;
    code.push_str(&format!(
        "\n        {helper}({target}, \"{handler_name}\", {binding}, {handler_expr})\n        "
    ));
}

/// Emit a chained handler that wraps the existing handler (new_first=true → new runs first).
/// WoW semantics: "prepend"/"append" describe the INHERITED handler's position:
///   inherit="prepend" → inherited (old) runs first, instance (new) second → new_first=false
///   inherit="append"  → instance (new) runs first, inherited (old) second → new_first=true
fn emit_chained_handler(
    code: &mut String,
    target: &str,
    handler_name: &str,
    new_handler: &str,
    prepend: bool,
) {
    let order = chained_handler_order(prepend);
    code.push_str(&chained_handler_lua(
        target,
        handler_name,
        new_handler,
        order,
    ));
}

fn chained_handler_order(prepend: bool) -> (&'static str, &'static str) {
    if prepend {
        ("__new", "__old")
    } else {
        ("__old", "__new")
    }
}

fn chained_handler_lua(
    target: &str,
    handler_name: &str,
    new_handler: &str,
    (first, second): (&str, &str),
) -> String {
    format!(
        r#"
        do
            local __old = {target}:GetScript("{handler_name}")
            local __new = {new_handler}
            local __registry = GetGlobalEnvironment().debug.getregistry()
            if __old then
                local __chain = __registry["__wow_chain_scripts"]
                {target}:SetScript("{handler_name}", __chain({first}, {second}))
            else
                {target}:SetScript("{handler_name}", __new)
            end
        end
        "#
    )
}

pub(crate) fn script_clears_handler(script: &crate::xml::ScriptBodyXml) -> bool {
    if script.method.is_some() {
        return false;
    }
    if let Some(function_name) = script.function.as_deref() {
        return function_name.trim().is_empty();
    }
    script
        .body
        .as_deref()
        .map(|body| body.trim().is_empty())
        .unwrap_or(true)
}

/// WoW implicit parameter names for inline XML script bodies.
///
/// W13 (VERIFIED, Retail + Forever): native arg lists are per-handler,
/// never a generic `function(self, ...)`; see `native_handler_params`.
/// PTR (uncovered) and legacy profiles use `legacy_handler_params`; its
/// names are the ones vendor inline bodies read.
pub(crate) fn handler_params(handler_name: &str) -> &'static str {
    if uses_native_xml_wrapper_text() {
        native_handler_params(handler_name)
    } else {
        legacy_handler_params(handler_name)
    }
}

fn legacy_handler_params(handler_name: &str) -> &'static str {
    match handler_name {
        "OnUpdate" => "self, elapsed",
        "OnEvent" => "self, event, ...",
        "OnClick" | "OnDoubleClick" | "PostClick" => "self, button, down",
        "OnEnter" | "OnLeave" => "self, motion",
        "OnMouseDown" | "OnMouseUp" | "OnDragStart" | "OnReceiveDrag" => "self, button",
        "OnKeyDown" | "OnKeyUp" => "self, key",
        "OnAttributeChanged" => "self, name, value",
        "OnColorSelect" => "self, r, g, b",
        "OnButtonUpdate" => "self, action",
        "OnExternalLink" => "self, url",
        "OnInputLanguageChanged" => "self, language",
        "OnTooltipAddMoney" => "self, cost, maxcost",
        // Blizzard_SharedXML/Mainline/SharedUIPanelTemplates.xml:1404 uses userInput.
        "OnValueChanged" => "self, value, userInput",
        // Blizzard_HelpFrame/HelpFrame.xml:32 forwards msg to its parent.
        "OnError" => "self, msg",
        // Blizzard_UIPanels_Game/Mainline/DressUpFrames.xml:163 forwards three names.
        "OnDressModel" => "self, itemModifiedAppearanceID, invSlot, removed",
        "OnTextChanged" => "self, userInput",
        "OnChar" => "self, text",
        _ => "self, ...",
    }
}

/// Only override signatures verified by W13. Other handlers retain their
/// existing argument bindings, including scroll varargs.
fn native_handler_params(handler_name: &str) -> &'static str {
    match handler_name {
        "OnSizeChanged" => "self, w, h",
        _ => legacy_handler_params(handler_name),
    }
}

/// Retail and Forever use the native single-line wrapper text (W13).
/// PTR is not covered by the evidence and legacy profiles are unchanged;
/// both preserve their existing wrapper verbatim.
pub(crate) fn uses_native_xml_wrapper_text() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

/// Bind XML argument names without consuming the existing vararg payload.
pub(crate) fn inline_argument_locals(handler_name: &str) -> &'static str {
    match handler_name {
        "OnHyperlinkClick" => "local link, text, button = ...;",
        "OnCursorChanged" => "local x, y, w, h = ...;",
        "OnHorizontalScroll" | "OnVerticalScroll" => "local offset = ...;",
        "OnScrollRangeChanged" => "local xrange, yrange = ...;",
        "OnMouseWheel" => "local delta = ...;",
        _ => "",
    }
}

/// Build the Lua expression for a script handler (without setting it).
/// `method` wins over `function`: a redeclared handler carrying both must
/// keep the method binding even when `function` is empty (matches the
/// fast-path `fast_handler_ref` order).
fn build_handler_expr(
    target: &str,
    handler_name: &str,
    script: &crate::xml::ScriptBodyXml,
) -> Option<String> {
    if let Some(method) = &script.method {
        return Some(format!(
            "__wow_bind_xml_method({target}, \"{}\")",
            escape_lua_string(method)
        ));
    }
    if let Some(func) = &script.function {
        return (!func.trim().is_empty()).then(|| func.clone());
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

pub(crate) fn inline_wrapper_source(handler_name: &str, body: &str) -> String {
    let body = body.trim_start();
    let params = handler_params(handler_name);
    let locals = inline_argument_locals(handler_name);
    if uses_native_xml_wrapper_text() {
        format!(
            "return function({params}) {locals}{} end",
            body.trim_start()
        )
    } else {
        format!("return function({params}) {locals}\n{body}\nend")
    }
}

/// Apply a list of (handler_name, optional_script) pairs to a target.
pub fn apply_script_handlers(
    target: &str,
    handlers: &[(&'static str, Option<&crate::xml::ScriptBodyXml>)],
) -> String {
    apply_script_handlers_with_options(target, handlers, None)
}

fn apply_script_handlers_with_options(
    target: &str,
    handlers: &[(&'static str, Option<&crate::xml::ScriptBodyXml>)],
    default_binding: Option<u8>,
) -> String {
    let mut code = String::new();
    for (name, script) in handlers {
        if let Some(s) = script {
            append_script_handler_with_options(&mut code, target, name, s, default_binding);
        }
    }
    code
}

/// Generate Lua code for setting script handlers.
pub fn generate_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    generate_scripts_code_for_target("frame", scripts)
}

pub fn generate_intrinsic_scripts_code(scripts: &crate::xml::ScriptsXml) -> String {
    generate_scripts_code_for_target_with_options("frame", scripts, Some(0))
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
    let mut code = String::new();
    for (handler_name, script) in &scripts.precompile {
        if let Some(expr) = build_handler_expr(target, handler_name, script) {
            code.push_str(&format!("\n        do local _ = {expr} end\n        "));
        }
    }
    code.push_str(&lifecycle_handlers_with_options(
        target,
        scripts,
        default_binding,
    ));
    code.push_str(&input_handlers_with_options(
        target,
        scripts,
        default_binding,
    ));
    code
}

fn lifecycle_handlers_with_options(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    let mut code = build_base_lifecycle_handlers(target, scripts, default_binding);
    code.push_str(&build_pointer_lifecycle_handlers(
        target,
        scripts,
        default_binding,
    ));
    code.push_str(&build_ui_map_changed_handler(
        target,
        scripts,
        default_binding,
    ));
    code.push_str(&build_drag_lifecycle_handlers(
        target,
        scripts,
        default_binding,
    ));
    code
}

fn build_base_lifecycle_handlers(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    let movie_finished = mists_movie_finished_script(scripts);
    apply_script_handlers_with_options(
        target,
        &[
            ("OnLoad", scripts.on_load.last()),
            ("OnEvent", scripts.on_event.last()),
            ("OnUpdate", scripts.on_update.last()),
            ("OnAnimFinished", scripts.on_anim_finished.last()),
            ("OnModelCleared", scripts.on_model_cleared.last()),
            ("OnModelLoaded", scripts.on_model_loaded.last()),
            ("OnModelLoading", scripts.on_model_loading.last()),
            ("OnMovieFinished", movie_finished),
            ("OnClick", scripts.on_click.last()),
            ("OnDoubleClick", scripts.on_double_click.last()),
            ("PreClick", scripts.pre_click.last()),
            ("PostClick", scripts.post_click.last()),
            ("OnShow", scripts.on_show.last()),
            ("OnHide", scripts.on_hide.last()),
        ],
        default_binding,
    )
}

fn mists_movie_finished_script(
    scripts: &crate::xml::ScriptsXml,
) -> Option<&crate::xml::ScriptBodyXml> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::Mists {
        scripts.on_movie_finished.last()
    } else {
        None
    }
}

fn build_pointer_lifecycle_handlers(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    apply_script_handlers_with_options(
        target,
        &[
            ("OnEnter", scripts.on_enter.last()),
            ("OnLeave", scripts.on_leave.last()),
            ("OnMouseDown", scripts.on_mouse_down.last()),
            ("OnMouseUp", scripts.on_mouse_up.last()),
            ("OnMouseWheel", scripts.on_mouse_wheel.last()),
        ],
        default_binding,
    )
}

fn build_ui_map_changed_handler(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    let handler = if crate::client_profile::ACTIVE.uses_native_map_canvas_pin_refresh() {
        scripts.on_ui_map_changed.last()
    } else {
        None
    };
    apply_script_handlers_with_options(target, &[("OnUiMapChanged", handler)], default_binding)
}

fn build_drag_lifecycle_handlers(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    apply_script_handlers_with_options(
        target,
        &[
            ("OnDragStart", scripts.on_drag_start.last()),
            ("OnDragStop", scripts.on_drag_stop.last()),
            ("OnReceiveDrag", scripts.on_receive_drag.last()),
        ],
        default_binding,
    )
}

fn input_handlers_with_options(
    target: &str,
    scripts: &crate::xml::ScriptsXml,
    default_binding: Option<u8>,
) -> String {
    apply_script_handlers_with_options(
        target,
        &[
            ("OnEnterPressed", scripts.on_enter_pressed.last()),
            ("OnEscapePressed", scripts.on_escape_pressed.last()),
            ("OnTabPressed", scripts.on_tab_pressed.last()),
            ("OnSpacePressed", scripts.on_space_pressed.last()),
            ("OnArrowPressed", scripts.on_arrow_pressed.last()),
            ("OnCursorChanged", scripts.on_cursor_changed.last()),
            ("OnTextChanged", scripts.on_text_changed.last()),
            ("OnTextSet", scripts.on_text_set.last()),
            ("OnChar", scripts.on_char.last()),
            ("OnEditFocusGained", scripts.on_edit_focus_gained.last()),
            ("OnEditFocusLost", scripts.on_edit_focus_lost.last()),
            (
                "OnInputLanguageChanged",
                scripts.on_input_language_changed.last(),
            ),
            ("OnKeyDown", scripts.on_key_down.last()),
            ("OnGamePadStick", scripts.on_game_pad_stick.last()),
            ("OnKeyUp", scripts.on_key_up.last()),
            ("OnValueChanged", scripts.on_value_changed.last()),
            ("OnHorizontalScroll", scripts.on_horizontal_scroll.last()),
            ("OnVerticalScroll", scripts.on_vertical_scroll.last()),
            (
                "OnScrollRangeChanged",
                scripts.on_scroll_range_changed.last(),
            ),
            ("OnEnable", scripts.on_enable.last()),
            ("OnDisable", scripts.on_disable.last()),
            ("OnSizeChanged", scripts.on_size_changed.last()),
            ("OnAttributeChanged", scripts.on_attribute_changed.last()),
            ("OnHyperlinkClick", scripts.on_hyperlink_click.last()),
            ("OnHyperlinkEnter", scripts.on_hyperlink_enter.last()),
            ("OnHyperlinkLeave", scripts.on_hyperlink_leave.last()),
            ("OnTooltipCleared", scripts.on_tooltip_cleared.last()),
            ("OnTooltipAddMoney", scripts.on_tooltip_add_money.last()),
            (
                "OnTooltipSetDefaultAnchor",
                scripts.on_tooltip_set_default_anchor.last(),
            ),
            (
                "OnTooltipSetFramestack",
                scripts.on_tooltip_set_framestack.last(),
            ),
            ("OnTooltipSetQuest", scripts.on_tooltip_set_quest.last()),
            ("OnTooltipSetSpell", scripts.on_tooltip_set_spell.last()),
            ("OnTooltipSetItem", scripts.on_tooltip_set_item.last()),
            ("OnTooltipSetUnit", scripts.on_tooltip_set_unit.last()),
        ],
        default_binding,
    )
}

#[cfg(test)]
#[path = "helpers_tests.rs"]
mod helpers_tests;
