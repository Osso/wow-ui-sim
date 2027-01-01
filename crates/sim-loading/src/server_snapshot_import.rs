//! Import the server state (action bars, macros, equipment sets, bags, keys, Edit Mode) captured by the ServerSnapshot addon.
//!
//! The addon writes account SavedVariables from a real client. During simulator
//! startup we load that file, pick the requested/latest character snapshot, and
//! seed the simulator state before Blizzard consumers initialize.

pub mod action_bars;
pub mod bags;
mod collections;
mod fields;
use std::collections::HashMap;

pub const SERVER_SNAPSHOT_ADDON: &str = "ServerSnapshot";

/// Lua prelude that resolves the snapshot to use into a local `snapshot`.
///
/// Picks `lastCharacterKey` when present, otherwise the newest capture. Leaves
/// `snapshot` as nil when no usable snapshot exists; each consumer below handles
/// that case explicitly.
const CHOOSE_SNAPSHOT_PRELUDE: &str = r#"
local db = rawget(_G, "ServerSnapshotDB")
local function chooseSnapshot()
    if type(db) ~= "table" or type(db.characters) ~= "table" then
        return nil
    end

    local key = db.lastCharacterKey
    if type(key) == "string" and type(db.characters[key]) == "table" then
        return db.characters[key]
    end

    local newestSnapshot = nil
    local newestCapturedAt = nil
    for _, snapshot in pairs(db.characters) do
        if type(snapshot) == "table" then
            local capturedAt = tonumber(snapshot.capturedAt) or 0
            if newestSnapshot == nil or capturedAt > newestCapturedAt then
                newestSnapshot = snapshot
                newestCapturedAt = capturedAt
            end
        end
    end
    return newestSnapshot
end

local snapshot = chooseSnapshot()
"#;

/// One `key<TAB>command` line for each key of the snapshot.
pub const KEYBINDINGS_BODY: &str = r#"
local keybindings = type(snapshot) == "table" and snapshot.keybindings or nil
local keys = type(keybindings) == "table" and keybindings.keys or nil
local lines = {}
for key, command in pairs(type(keys) == "table" and keys or {}) do
    if type(key) == "string" and type(command) == "string" then
        lines[#lines + 1] = key .. "\t" .. command
    end
end
return table.concat(lines, "\n")
"#;

pub const ENABLE_OVERRIDES_BODY: &str = r#"
local entries = type(snapshot) == "table"
    and type(snapshot.addons) == "table"
    and snapshot.addons.entries
    or nil
if type(entries) ~= "table" then
    return ""
end

local rows = {}
for name, entry in pairs(entries) do
    if type(name) == "string" and type(entry) == "table" and type(entry.enabled) == "boolean" then
        table.insert(rows, name .. "=" .. (entry.enabled and "1" or "0"))
    end
end
return table.concat(rows, "\n")
"#;

pub fn snapshot_chunk(body: &str) -> String {
    format!("{CHOOSE_SNAPSHOT_PRELUDE}{body}")
}

pub fn parse_addon_enable_overrides_text(text: &str) -> HashMap<String, bool> {
    text.lines()
        .filter_map(|line| {
            let (name, enabled) = line.split_once('=')?;
            match enabled {
                "1" => Some((name.to_string(), true)),
                "0" => Some((name.to_string(), false)),
                _ => None,
            }
        })
        .collect()
}
