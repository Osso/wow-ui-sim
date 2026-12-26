use std::io;
use std::path::Path;

use crate::lua_api::sim_substates::Keybindings;
use crate::saved_variables::WtfConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingCacheEntry {
    pub key: String,
    pub action: Option<String>,
}

pub fn load_wtf_account_bindings(config: &WtfConfig) -> io::Result<Vec<BindingCacheEntry>> {
    read_bindings_cache(&config.account_bindings_cache_file())
}

pub fn read_bindings_cache(path: &Path) -> io::Result<Vec<BindingCacheEntry>> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_bindings_cache(&text))
}

pub fn parse_bindings_cache(text: &str) -> Vec<BindingCacheEntry> {
    text.lines().filter_map(parse_binding_line).collect()
}

/// Take `entries` as the lines of the account set and load it. The UI load that
/// follows a reload or a world entry loads it again.
pub fn apply_bindings_cache(bindings: &mut Keybindings, entries: &[BindingCacheEntry]) {
    let lines = entries
        .iter()
        .map(|entry| {
            let action = entry.action.clone().unwrap_or_else(|| "NONE".to_string());
            (entry.key.clone(), action)
        })
        .collect();
    bindings.import_account_lines(lines);
}

fn parse_binding_line(line: &str) -> Option<BindingCacheEntry> {
    let mut parts = line.split_whitespace();
    let command = parts.next()?;
    if command != "bind" {
        return None;
    }
    let key = parts.next()?.to_string();
    let action = parts.next()?.to_string();
    let action = (action != "NONE").then_some(action);
    Some(BindingCacheEntry { key, action })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bindings_cache_reads_bound_and_unbound_keys() {
        let entries = parse_bindings_cache(
            "bind F1 TARGETSELF\n\
             bind 1 NONE\n\
             ignored F2 TARGETPARTYMEMBER1\n",
        );

        assert_eq!(
            entries,
            vec![
                BindingCacheEntry {
                    key: "F1".to_string(),
                    action: Some("TARGETSELF".to_string()),
                },
                BindingCacheEntry {
                    key: "1".to_string(),
                    action: None,
                },
            ]
        );
    }

    #[test]
    fn apply_bindings_cache_imports_none_as_explicit_unbind() {
        let mut keybindings = Keybindings::default();
        keybindings.declare_command("TARGETPARTYMEMBER1");
        // Wrath runs only a command that has a body.
        keybindings.bodies.insert(
            "TARGETPARTYMEMBER1".into(),
            crate::lua_api::sim_substates::BindingBody {
                function: rilua::Val::Nil,
                run_on_up: false,
            },
        );
        let entries = parse_bindings_cache("bind F1 NONE\nbind F2 TARGETPARTYMEMBER1\n");

        apply_bindings_cache(&mut keybindings, &entries);

        assert!(keybindings.shadows_default_key("F1"));
        assert_eq!(keybindings.action_for_key("F1"), "");
        assert_eq!(keybindings.action_for_key("F2"), "TARGETPARTYMEMBER1");
    }
}
