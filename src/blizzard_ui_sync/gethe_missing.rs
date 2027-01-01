//! Forever's mapped-but-nonresident UI sources, verified against local CASC CKeys.
use super::CacheProvenance;
use super::EntrySyncResult;
use sim_loading::blizzard_ui_sync::gethe_missing::append_substitution;
use sim_loading::blizzard_ui_sync::gethe_missing::gethe_fallback_enabled;
use sim_loading::blizzard_ui_sync::gethe_missing::load_pinned_tree;
pub(super) use sim_loading::blizzard_ui_sync::gethe_missing::prepare_pinned_source;
use sim_loading::blizzard_ui_sync::gethe_missing::read_mapped_file;
#[cfg(all(feature = "client-wowforever", test))]
use sim_loading::blizzard_ui_sync::gethe_missing::read_source_pin;
use sim_loading::blizzard_ui_sync::gethe_missing::sync_mapped_file;
use std::path::Path;
#[cfg(all(feature = "client-wowforever", test))]
use std::path::PathBuf;

pub(super) fn sync_manifest_entry(
    root: &Path,
    entry: &str,
    provenance: &mut CacheProvenance,
) -> crate::Result<EntrySyncResult> {
    let destination = root.join(entry);
    let (result, record) = sync_mapped_file(
        gethe_fallback_enabled(provenance.contents()),
        || read_mapped_file(entry),
        &destination,
        || super::sync_manifest_entry(root, entry),
        load_pinned_tree,
    )?;
    if let Some(record) = record {
        append_substitution(provenance, &record)?;
    }
    Ok(result)
}

#[cfg(test)]
#[path = "gethe_missing_tests.rs"]
mod tests;
