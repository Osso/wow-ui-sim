//! Read-only texture lookup in the CASC extract cache for runs without a WoW install.
//!
//! One path can have files from several builds. The order is fixed:
//! 1. the content key of the active product's newest resolution cache;
//! 2. the unkeyed copy, which holds the first bytes that any build extracted.
//!
//! This lookup does not create, promote or replace files. It uses the bundled
//! listfile only, because the external catalog writes its own index.

use super::TextureManager;
use super::resolve::{file_data_id_from_path, listfile_candidates};
use cascette_crypto::ContentKey;
use std::path::{Path, PathBuf};
use std::sync::Once;

pub(super) fn resolve(
    manager: &TextureManager,
    root: &Path,
    normalized_path: &str,
    content_key: impl Fn(u32) -> Option<ContentKey>,
) -> Option<PathBuf> {
    let mut index = manager.source_index.borrow_mut();
    let file = candidates(normalized_path, content_key)
        .into_iter()
        .find_map(|relative| {
            let path = root.join(&relative);
            index.observe_source(root, &relative);
            index.observe_entry(&path);
            path.is_file().then_some(path)
        })?;
    report_first_use(root);
    Some(file)
}

/// Paths below the extract root, in order of preference.
pub(super) fn candidates(
    normalized_path: &str,
    content_key: impl Fn(u32) -> Option<ContentKey>,
) -> Vec<String> {
    let mut paths = Vec::new();
    for (fdid, listfile_path) in listfile_paths(normalized_path) {
        let keyed = fdid
            .and_then(&content_key)
            .map(|key| format!("by-content/{key}/{listfile_path}"));
        for path in keyed.into_iter().chain([listfile_path]) {
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

fn listfile_paths(normalized_path: &str) -> Vec<(Option<u32>, String)> {
    if let Some(fdid) = file_data_id_from_path(normalized_path) {
        let bundled = crate::limited_listfile::lookup_filename(fdid).map(str::to_string);
        return bundled
            .into_iter()
            .chain([format!("filedataid/{fdid}.blp")])
            .map(|path| (Some(fdid), path))
            .collect();
    }
    listfile_candidates(normalized_path)
        .into_iter()
        .flat_map(|path| {
            let bundled = crate::limited_listfile::lookup_entry(&path)
                .map(|entry| (Some(entry.fdid), entry.path.to_string()));
            let lower = path.to_ascii_lowercase();
            bundled.into_iter().chain([(None, path), (None, lower)])
        })
        .collect()
}

fn report_first_use(root: &Path) {
    static REPORTED: Once = Once::new();
    REPORTED.call_once(|| {
        crate::logging::eprintln_elapsed(&format!(
            "No WoW install found; using cached textures from {} (they can be from another game version)",
            root.display()
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::resolve;
    use crate::texture::TextureManager;
    use cascette_crypto::ContentKey;
    use std::path::{Path, PathBuf};

    const REQUEST: &str = "Interface/DialogFrame/UI-DialogBox-Background";
    const LISTFILE_PATH: &str = "interface/dialogframe/ui-dialogbox-background.blp";
    const FDID: u32 = 131071;

    fn write(root: &Path, relative: &str) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, relative).unwrap();
        path
    }

    fn keyed_path(key: ContentKey) -> String {
        format!("by-content/{key}/{LISTFILE_PATH}")
    }

    fn resolve_without_key(root: &Path, request: &str) -> Option<PathBuf> {
        resolve(&TextureManager::new(), root, request, |_| None)
    }

    #[test]
    fn cached_file_resolves_by_path_and_file_data_id() {
        let root = tempfile::tempdir().unwrap();
        let bundled = write(root.path(), LISTFILE_PATH);
        let unlisted = write(root.path(), "interface/icons/not_in_the_listfile.blp");
        let numeric = write(root.path(), "filedataid/4294967295.blp");
        for (request, expected) in [
            (REQUEST, &bundled),
            ("DialogFrame/UI-DialogBox-Background", &bundled),
            ("131071", &bundled),
            ("Interface/Icons/Not_In_The_Listfile", &unlisted),
            ("filedataid/4294967295", &numeric),
        ] {
            let found = resolve_without_key(root.path(), request);
            assert_eq!(found.as_ref(), Some(expected), "{request}");
        }
    }

    #[test]
    fn missing_file_creates_nothing() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("casc-extract");
        assert_eq!(resolve_without_key(&root, REQUEST), None);
        assert!(!root.exists());
        std::fs::create_dir(&root).unwrap();
        assert_eq!(resolve_without_key(&root, REQUEST), None);
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    }

    #[test]
    fn active_build_precedes_the_unkeyed_copy() {
        let root = tempfile::tempdir().unwrap();
        let active = ContentKey::from_data(b"active build");
        let other = ContentKey::from_data(b"other build");
        let unkeyed = write(root.path(), LISTFILE_PATH);
        write(root.path(), &keyed_path(other));
        let manager = TextureManager::new();
        let active_key = |fdid| (fdid == FDID).then_some(active);
        let find = || resolve(&manager, root.path(), REQUEST, active_key);

        assert_eq!(find(), Some(unkeyed.clone()));
        let keyed = write(root.path(), &keyed_path(active));
        assert_eq!(find(), Some(keyed));
        assert_eq!(resolve_without_key(root.path(), REQUEST), Some(unkeyed));
    }
}
