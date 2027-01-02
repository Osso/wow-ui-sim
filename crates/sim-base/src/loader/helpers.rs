/// The locals of each generated XML chunk, after the argument of the chunk. The values come from
/// `loader_script_bindings::xml_chunk_arguments`.
pub const XML_HELPER_LOCALS: &str = "__wow_evaluate_xml_wrapper, __wow_accept_xml_script, __wow_set_script_binding, __wow_xml_global, __wow_xml_store, __wow_xml_mixin, __wow_xml_missing_template, __wow_xml_animation_group, __wow_apply_xml_mixin, __wow_resolve_xml_mixin, __wow_xml_lookup_local, __wow_xml_set_key_value, __wow_registry";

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

/// On these clients, anonymous children are addressed by their frame ID,
/// not by publishing a loader-generated name in the Lua environment.
pub fn private_xml_children() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

pub fn report_missing_parent(state: &rilua::vm::state::LuaState, name: &str) {
    let message = format!("Couldn't find frame parent: {name}");
    crate::lua_api::script_helpers::collect_lua_error(state, &message);
}

pub fn xml_frame_name<'a>(frame: &crate::xml::FrameXml, resolved: &'a str) -> Option<&'a str> {
    (frame.name.is_some() || !private_xml_children()).then_some(resolved)
}

/// Resolve a child widget name, replacing a leading `$parent` with parent name.
/// Returns the resolved name, or generates a random one with the given prefix.
pub fn resolve_child_name(name: Option<&str>, parent_name: &str, prefix: &str) -> String {
    name.map(|n| {
        crate::lua_api::globals::create_frame::replace_parent_prefix(n, parent_name).into_owned()
    })
    .unwrap_or_else(|| format!("{}{}", prefix, rand_id()))
}

pub fn intrinsic_binding_index(order: Option<&str>) -> Option<u8> {
    match order {
        Some("precall") => Some(0),
        Some("postcall") => Some(2),
        _ => None,
    }
}

pub fn script_clears_handler(script: &crate::xml::ScriptBodyXml) -> bool {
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

/// WoW implicit parameter names for inline XML script bodies, from the
/// handler table that also drives the parser (`sim_xml::handler_signature`).
///
/// W13 (VERIFIED, Retail + Forever): native arg lists are per-handler,
/// never a generic `function(self, ...)`. W13 verified only the
/// `OnSizeChanged` names on top of the table.
pub fn handler_params(handler_name: &str) -> &'static str {
    if uses_native_xml_wrapper_text() && handler_name == "OnSizeChanged" {
        return "self, w, h";
    }
    crate::xml::handler_signature(handler_name).0
}

/// Retail and Forever use the native single-line wrapper text (W13).
/// PTR is not covered by the evidence and legacy profiles are unchanged;
/// both preserve their existing wrapper verbatim.
pub fn uses_native_xml_wrapper_text() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

/// Bind XML argument names without consuming the existing vararg payload.
pub fn inline_argument_locals(handler_name: &str) -> &'static str {
    crate::xml::handler_signature(handler_name).1
}

pub fn inline_wrapper_source(handler_name: &str, body: &str) -> String {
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

/// The `method` or `function` attribute whose target the client looks up, as kind and name.
/// `method` wins over `function`: a redeclared handler carrying both must keep the method binding
/// even when `function` is empty.
pub fn named_handler(script: &crate::xml::ScriptBodyXml) -> Option<(&'static str, &str)> {
    if let Some(method) = script.method.as_deref() {
        return Some(("method", method));
    }
    let function = script.function.as_deref()?;
    (!function.trim().is_empty()).then_some(("function", function))
}

/// The handlers XML installs from one `<Scripts>`: every tag of the handler
/// table. Both the generated chunk and the template fast path read this.
pub fn installed_scripts(
    scripts: &crate::xml::ScriptsXml,
) -> Vec<(&'static str, &crate::xml::ScriptBodyXml)> {
    let mut entries = scripts.installable_entries();
    // A name the client does not have is dropped without a warning.
    entries.retain(|(name, _)| {
        crate::lua_api::frame::methods::text_attribute_event::client_has_script(name)
    });
    entries
}
