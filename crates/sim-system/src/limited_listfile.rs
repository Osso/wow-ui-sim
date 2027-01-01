pub use sim_base::limited_listfile::ListfileEntry;
pub use sim_base::limited_listfile::entries;
pub use sim_base::limited_listfile::lookup_path;
use sim_base::limited_listfile::normalize_path;
/// The `.blp` file of a path: `.blp` replaces the extension, or is added when there is none.
pub fn lookup_as_blp(path: &str) -> Option<u32> {
    let normalized = normalize_path(path);
    let name_start = normalized.rfind('/').map_or(0, |slash| slash + 1);
    let stem_end = normalized[name_start..]
        .rfind('.')
        .map_or(normalized.len(), |dot| name_start + dot);
    lookup_path(&format!("{}.blp", &normalized[..stem_end]))
}

pub fn blizzard_ui_entries() -> impl Iterator<Item = ListfileEntry> {
    entries().filter(|entry| entry.path.starts_with("interface/addons/blizzard_"))
}

#[cfg(test)]
mod tests {
    use super::blizzard_ui_entries;

    #[test]
    fn blizzard_ui_entries_include_only_addon_tree_rows() {
        let entries: Vec<_> = blizzard_ui_entries().take(3).collect();

        assert!(!entries.is_empty());
        assert!(
            entries
                .iter()
                .all(|entry| entry.path.starts_with("interface/addons/blizzard_"))
        );
    }
}
