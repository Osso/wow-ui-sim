//! Content-key cache entries are immutable; unverified legacy bytes stay available
//! for installations whose current root is not locally resident.

use cascette_crypto::ContentKey;
use sim_texture::resolve::write_cache_file_atomically;
use std::io;
use std::path::{Path, PathBuf};

pub(super) struct AssetCacheEntry {
    pub legacy: PathBuf,
    pub selected: PathBuf,
    pub staging: PathBuf,
    key: Option<ContentKey>,
}

impl AssetCacheEntry {
    pub fn new(root: &Path, relative: &str, key: Option<ContentKey>) -> io::Result<Self> {
        let legacy = root.join(relative);
        let selected = match key {
            Some(key) => root.join("by-content").join(key.to_string()).join(relative),
            None => legacy.clone(),
        };
        std::fs::create_dir_all(legacy.parent().unwrap_or(root))?;
        std::fs::create_dir_all(selected.parent().unwrap_or(root))?;
        Ok(Self {
            legacy,
            selected,
            staging: root.with_file_name("casc-extract-staging"),
            key,
        })
    }

    pub fn existing(&self) -> Option<PathBuf> {
        if self.selected.is_file() {
            return Some(self.selected.clone());
        }
        let key = self.key?;
        let legacy_bytes = std::fs::read(&self.legacy).ok()?;
        if ContentKey::from_data(&legacy_bytes) != key {
            return None;
        }
        self.publish(|temporary| std::fs::write(temporary, &legacy_bytes))
    }

    pub fn publish(&self, write: impl FnOnce(&Path) -> io::Result<()>) -> Option<PathBuf> {
        write_cache_file_atomically(&self.selected, &self.staging, |temporary| {
            write(temporary)?;
            if let Some(key) = self.key {
                verify_file(temporary, key)?;
            }
            Ok(())
        })
        .map_err(|error| eprintln!("write CASC cache {}: {error}", self.selected.display()))
        .ok()?;
        self.preserve_legacy();
        Some(self.selected.clone())
    }

    fn preserve_legacy(&self) {
        if self.key.is_none() {
            return;
        }
        // The first available bytes remain the unverified entry. Do not replace
        // an older profile's evidence when a different profile resolves its key.
        if let Err(error) = std::fs::hard_link(&self.selected, &self.legacy)
            && error.kind() != io::ErrorKind::AlreadyExists
        {
            eprintln!(
                "preserve legacy CASC cache {}: {error}",
                self.legacy.display()
            );
        }
    }
}

fn verify_file(path: &Path, expected: ContentKey) -> io::Result<()> {
    let actual = ContentKey::from_data(&std::fs::read(path)?);
    if actual != expected {
        return Err(io::Error::other(format!(
            "content key mismatch: expected {expected}, extracted {actual}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_content_key_reuses_verified_entry() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("extract");
        let bytes = b"first asset";
        let key = ContentKey::from_data(bytes);
        let entry = AssetCacheEntry::new(&root, "interface/test.blp", Some(key)).unwrap();
        std::fs::write(&entry.legacy, bytes).unwrap();
        let verified = entry.existing().expect("validate legacy file");
        std::fs::remove_file(&entry.legacy).unwrap();
        let reopened = AssetCacheEntry::new(&root, "interface/test.blp", Some(key)).unwrap();
        assert_eq!(reopened.existing(), Some(verified.clone()));
        assert_eq!(std::fs::read(verified).unwrap(), bytes);
    }

    #[test]
    fn unavailable_content_key_preserves_existing_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("extract");
        let bytes = b"previous asset";
        let entry = AssetCacheEntry::new(&root, "interface/test.blp", None).unwrap();
        std::fs::write(&entry.legacy, bytes).unwrap();
        let unavailable = AssetCacheEntry::new(&root, "interface/test.blp", None).unwrap();
        assert_eq!(
            std::fs::read(unavailable.existing().unwrap()).unwrap(),
            bytes
        );
        let current = ContentKey::from_data(b"different asset");
        let mismatched = AssetCacheEntry::new(&root, "interface/test.blp", Some(current)).unwrap();
        assert!(mismatched.existing().is_none());
        assert_eq!(std::fs::read(&entry.legacy).unwrap(), bytes);
    }

    #[test]
    fn unavailable_content_key_preserves_new_verified_entry() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("extract");
        let newer = b"verified new asset";
        let recorded = AssetCacheEntry::new(
            &root,
            "interface/new.blp",
            Some(ContentKey::from_data(newer)),
        )
        .unwrap();
        recorded
            .publish(|path| std::fs::write(path, newer))
            .unwrap();
        let unresolved = AssetCacheEntry::new(&root, "interface/new.blp", None).unwrap();
        assert_eq!(
            std::fs::read(unresolved.existing().unwrap()).unwrap(),
            newer
        );
    }
}
