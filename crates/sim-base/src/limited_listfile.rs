//! Bundled path-to-fileDataID lookup for fresh CASC cache population.
//!
//! This is intentionally a small subset of the community listfile: paths the
//! simulator is expected to request during normal UI rendering.

use std::collections::HashMap;
use std::sync::LazyLock;

const BUNDLED_LISTFILE: &str =
    include_str!("../../../data/third-party/wow-listfile/wow-ui-sim-listfile.csv");

static BY_PATH: LazyLock<HashMap<String, ListfileEntry>> = LazyLock::new(parse_bundled_listfile);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListfileEntry {
    pub fdid: u32,
    pub path: &'static str,
}

pub fn lookup_path(path: &str) -> Option<u32> {
    lookup_entry(path).map(|entry| entry.fdid)
}

pub fn lookup_entry(path: &str) -> Option<ListfileEntry> {
    let normalized = normalize_path(path);
    BY_PATH.get(normalized.as_str()).copied()
}

/// Reverse lookup: bundled path for a fileDataID.
/// INFERRED for `C_Texture.GetFilenameFromFileDataID`: the bundled subset is
/// the simulator's path source; native coverage beyond it is UNKNOWN.
pub fn lookup_filename(fdid: u32) -> Option<&'static str> {
    static BY_FDID: LazyLock<HashMap<u32, &'static str>> =
        LazyLock::new(|| entries().map(|entry| (entry.fdid, entry.path)).collect());
    BY_FDID.get(&fdid).copied()
}

pub fn lookup_texture_path(path: &str) -> Option<u32> {
    let normalized = normalize_path(path);
    let without_extension = normalized
        .rsplit_once('.')
        .map(|(path, _)| path)
        .unwrap_or(&normalized);
    let prefixed = without_extension.strip_prefix("interface/").map_or_else(
        || format!("interface/{without_extension}"),
        ToString::to_string,
    );
    [
        normalized.clone(),
        format!("{without_extension}.blp"),
        format!("{prefixed}.blp"),
    ]
    .into_iter()
    .find_map(|candidate| BY_PATH.get(&candidate).map(|entry| entry.fdid))
}

pub fn entries() -> impl Iterator<Item = ListfileEntry> {
    BY_PATH.values().copied()
}

fn parse_bundled_listfile() -> HashMap<String, ListfileEntry> {
    BUNDLED_LISTFILE
        .lines()
        .filter_map(parse_row)
        .map(|entry| (normalize_path(entry.path), entry))
        .collect()
}

fn parse_row(row: &'static str) -> Option<ListfileEntry> {
    let (fdid, path) = row.trim_end_matches('\r').split_once(';')?;
    let fdid = fdid.parse().ok()?;
    Some(ListfileEntry { fdid, path })
}

pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::lookup_path;

    #[test]
    fn lookup_path_normalizes_slashes_and_case() {
        assert_eq!(
            lookup_path("Interface\\Icons\\Trade_Engineering.blp"),
            Some(136243)
        );
    }
}
