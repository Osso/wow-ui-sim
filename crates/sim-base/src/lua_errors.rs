fn char_prefix(value: &str, max: usize) -> &str {
    let mut end = max.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

fn char_suffix(value: &str, max: usize) -> &str {
    let mut start = value.len().saturating_sub(max);
    while !value.is_char_boundary(start) {
        start += 1;
    }
    &value[start..]
}

/// Format a source name using the client's chunkid buffer rules.
pub(crate) fn wow_chunkid(source: &str, bufflen: usize) -> String {
    if let Some(rest) = source.strip_prefix('=') {
        return rest.chars().take(bufflen.saturating_sub(1)).collect();
    }
    if let Some(rest) = source.strip_prefix('@') {
        let max = bufflen.saturating_sub(8);
        if rest.len() > max {
            return format!("...{}", char_suffix(rest, max));
        }
        return rest.to_string();
    }
    let first = source.split(['\r', '\n']).next().unwrap_or(source);
    let max = bufflen.saturating_sub(17);
    if first.len() > max {
        return format!("[string \"{}...\"]", char_prefix(first, max));
    }
    format!("[string \"{first}\"]")
}

/// Format a compile error with the client's syntax buffer width.
pub fn format_lua_error(error: rilua::LuaError) -> String {
    match error {
        rilua::LuaError::Syntax(syntax) if syntax.raw_message.is_none() => format!(
            "{}:{}: {}",
            wow_chunkid(&syntax.source, 80),
            syntax.line,
            syntax.message
        ),
        other => other.to_string(),
    }
}

/// Correct rilua's long string-source truncation to the client's buffer size.
pub(crate) fn normalize_short_chunk_ids(message: &str) -> String {
    let marker = "[string \"";
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(start) = rest.find(marker) {
        out.push_str(&rest[..start]);
        let after = &rest[start + marker.len()..];
        let Some(end) = after.find("\"]") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let content = &after[..end];
        if let Some(prefix) = content.strip_suffix("...") {
            if prefix.len() > 43 {
                out.push_str(marker);
                out.push_str(char_prefix(prefix, 43));
                out.push_str("...\"]");
                rest = &after[end + 2..];
                continue;
            }
        }
        out.push_str(marker);
        out.push_str(content);
        out.push_str("\"]");
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Extract the core error message, stripping "runtime error: " prefix and the
/// `<source>:<line>:` location chunk so similar errors with different paths
/// dedup against the same key.
pub fn extract_error_message(raw: &str) -> String {
    let first_line = raw.lines().next().unwrap_or(raw);
    normalize_error_headline(first_line, /*strip_location=*/ true)
}

pub fn normalize_error_headline(first_line: &str, strip_location: bool) -> String {
    let stripped = first_line
        .strip_prefix("runtime error: ")
        .unwrap_or(first_line);
    if strip_location {
        strip_lua_location_prefix(stripped)
    } else {
        stripped.to_string()
    }
}

fn strip_lua_location_prefix(msg: &str) -> String {
    let Some((prefix, body)) = msg.rsplit_once(": ") else {
        return msg.to_string();
    };
    let Some((before_line, line)) = prefix.rsplit_once(':') else {
        return msg.to_string();
    };
    if line.parse::<usize>().is_err() {
        return msg.to_string();
    }

    match before_line.rsplit_once(": ") {
        Some((context, _source)) => format!("{context}: {body}"),
        None => body.to_string(),
    }
}
