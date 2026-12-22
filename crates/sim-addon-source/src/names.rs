//! Names that the loader gives to files, chunks and generated script helpers.

use std::path::Path;

/// Global that generated XML chunks call to install a script binding.
pub const SET_SCRIPT_BINDING_GLOBAL: &str = "__wow_uisim_set_script_binding";

/// Local name under which host chunks receive the evaluate helper.
pub const EVALUATE_SCRIPT_LOCAL: &str = "__wow_evaluate_xml_wrapper";

pub fn normalize_virtual_path(base: &str, relative: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let base_parts = base.split(['/', '\\']).filter(|part| !part.is_empty());
    let relative_parts = relative.split(['/', '\\']).filter(|part| !part.is_empty());
    for part in base_parts.chain(relative_parts) {
        match part {
            "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn normalize_addon_relative(relative: &str) -> String {
    normalize_virtual_path("", relative)
}

pub fn addon_chunk_name(addon: &str, relative: &str) -> String {
    format!(
        "@Interface/AddOns/{}/{}",
        addon,
        normalize_addon_relative(relative)
    )
}

pub fn xml_file_chunk_name(addon: &str, relative: &str) -> String {
    format!(
        "Interface/AddOns/{}/{}",
        addon,
        normalize_addon_relative(relative)
    )
}

/// Canonical WoW virtual path for a file inside a real AddOns tree.
pub fn addon_virtual_path(path: &Path, addon_root: &Path, addon: &str) -> Option<String> {
    let root = addon_root.to_string_lossy().replace('\\', "/");
    if !root
        .split('/')
        .any(|segment| segment.eq_ignore_ascii_case("AddOns"))
    {
        return None;
    }
    let relative = path.strip_prefix(addon_root).ok()?;
    let relative = relative.to_string_lossy().replace('\\', "/");
    Some(format!("Interface/AddOns/{addon}/{relative}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_names_normalize_separators_and_dot_segments() {
        assert_eq!(
            addon_chunk_name("Addon", "Core\\.\\Old/../Main.lua"),
            "@Interface/AddOns/Addon/Core/Main.lua"
        );
        assert_eq!(
            xml_file_chunk_name("Addon", "/UI//Panel.xml"),
            "Interface/AddOns/Addon/UI/Panel.xml"
        );
    }

    #[test]
    fn parent_segments_leave_the_base_but_stop_at_the_root() {
        let base = "Interface/AddOns/Addon";
        assert_eq!(
            normalize_virtual_path(base, "../Library/Main.lua"),
            "Interface/AddOns/Library/Main.lua"
        );
        assert_eq!(normalize_virtual_path("", "../../Main.lua"), "Main.lua");
        assert_eq!(
            addon_chunk_name("Addon", "../Main.lua"),
            "@Interface/AddOns/Addon/Main.lua"
        );
    }

    #[test]
    fn virtual_path_needs_an_addons_segment_and_a_file_below_the_root() {
        let root = Path::new("/game/interface/addons/Folder");
        let file = root.join("Core/Main.lua");
        assert_eq!(
            addon_virtual_path(&file, root, "Addon").as_deref(),
            Some("Interface/AddOns/Addon/Core/Main.lua")
        );
        let outside = Path::new("/game/interface/addons/Other/Main.lua");
        assert_eq!(addon_virtual_path(outside, root, "Addon"), None);
        let fixture = Path::new("/tmp/MyAddOns/Folder");
        assert_eq!(
            addon_virtual_path(&fixture.join("Main.lua"), fixture, "Addon"),
            None
        );
    }
}
