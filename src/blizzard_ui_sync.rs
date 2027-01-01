//! Profile-scoped Blizzard UI source synchronization.

pub use sim_base::blizzard_ui_sync::default_cache_addons_path;
pub use sim_base::blizzard_ui_sync::default_cache_root_path;
pub use sim_base::blizzard_ui_sync::is_builtin_addon_folder;
pub use sim_base::blizzard_ui_sync::manifest_entries;
#[cfg(all(feature = "casc", feature = "client-wowforever", test))]
use sim_loading::blizzard_ui_sync::COMPLETE_MARKER;
use sim_loading::blizzard_ui_sync::CacheProvenance;
use sim_loading::blizzard_ui_sync::EntrySyncResult;
#[cfg(any(
    all(feature = "casc", feature = "client-retail", test),
    all(feature = "casc", feature = "client-wowforever", test)
))]
use sim_loading::blizzard_ui_sync::PROVENANCE_FILE;
pub use sim_loading::blizzard_ui_sync::SyncSummary;
pub use sim_loading::blizzard_ui_sync::cached_blizzard_ui_addons_path;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::casc_available;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::casc_manifest_path_candidates;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::casc_path_reader;
use sim_loading::blizzard_ui_sync::entry_is_present_and_usable;
use sim_loading::blizzard_ui_sync::expected_cache_provenance;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::extract_fdid_from_cdn;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::extract_fdid_with_cdn_fallback;
use sim_loading::blizzard_ui_sync::invalidate_cache_if_provenance_mismatched;
use sim_loading::blizzard_ui_sync::manifest_entry_fdid;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_loading::blizzard_ui_sync::ptr_client_identity;
#[cfg(feature = "casc")]
#[cfg(all(feature = "client-retail", test))]
use sim_loading::blizzard_ui_sync::read_active_build_identity;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::release_cdn_downloader;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::remove_missing_marker;
pub use sim_loading::blizzard_ui_sync::set_allow_ui_version_mismatch;
use sim_loading::blizzard_ui_sync::sync_manifest_entries;
use sim_loading::blizzard_ui_sync::sync_wrath_ui_to;
use sim_loading::blizzard_ui_sync::write_complete_marker;
#[cfg(feature = "casc")]
use sim_loading::blizzard_ui_sync::write_extracted_casc_path;
#[cfg(feature = "casc")]
pub mod dungeon_score_rarity;
#[cfg(feature = "casc")]
pub mod forever_spells;
#[cfg(feature = "casc")]
mod gethe_missing;
mod pinned;
#[cfg(feature = "casc")]
mod pinned_cdn;
#[cfg(feature = "casc")]
mod pinned_download;
use std::path::Path;

pub fn sync_blizzard_ui() -> crate::Result<SyncSummary> {
    let root = default_cache_addons_path()?;
    sync_blizzard_ui_to(&root)
}

pub fn sync_blizzard_ui_to(root: &Path) -> crate::Result<SyncSummary> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return sync_wrath_ui_to(root);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        return pinned::sync_to(root);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        return pinned::sync_retail_to(root);
    }
    let expected_provenance = expected_cache_provenance()?;
    #[cfg(feature = "casc")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        gethe_missing::prepare_pinned_source(expected_provenance.contents())?;
    }
    invalidate_cache_if_provenance_mismatched(root, &expected_provenance)?;
    sync_blizzard_ui_entries(root, sync_manifest_entries(), &expected_provenance)
}

fn sync_blizzard_ui_entries<'a>(
    root: &Path,
    entries: impl Iterator<Item = &'a str>,
    expected_provenance: &CacheProvenance,
) -> crate::Result<SyncSummary> {
    #[cfg(feature = "casc")]
    if !casc_available() {
        return Err(crate::Error::WowInstallNotFound);
    }

    let mut summary = SyncSummary {
        root: root.to_path_buf(),
        total: 0,
        extracted: 0,
        present: 0,
        missing: 0,
    };
    let mut last_missing_entry: Option<String> = None;
    let mut provenance = expected_provenance.clone();

    for entry in entries {
        summary.total += 1;
        match sync_profile_manifest_entry(root, entry, &mut provenance)? {
            EntrySyncResult::Present => summary.present += 1,
            EntrySyncResult::Extracted => summary.extracted += 1,
            EntrySyncResult::Missing => {
                summary.missing += 1;
                last_missing_entry = Some(entry.to_string());
            }
        }
    }

    if summary.missing > 0 {
        return Err(crate::Error::BlizzardUiPartial {
            missing: summary.missing,
            total: summary.total,
            last_error: last_missing_entry
                .unwrap_or_else(|| "unknown extraction failure".to_string()),
        });
    }

    write_complete_marker(root, &provenance)?;
    #[cfg(feature = "casc")]
    release_cdn_downloader()?;
    Ok(summary)
}

#[cfg(feature = "casc")]
fn sync_profile_manifest_entry(
    root: &Path,
    entry: &str,
    provenance: &mut CacheProvenance,
) -> crate::Result<EntrySyncResult> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return gethe_missing::sync_manifest_entry(root, entry, provenance);
    }
    sync_manifest_entry(root, entry)
}

#[cfg(not(feature = "casc"))]
fn sync_profile_manifest_entry(
    root: &Path,
    entry: &str,
    _provenance: &mut CacheProvenance,
) -> crate::Result<EntrySyncResult> {
    sync_manifest_entry(root, entry)
}

fn sync_manifest_entry(root: &Path, entry: &str) -> crate::Result<EntrySyncResult> {
    let out_path = root.join(entry);
    if entry_is_present_and_usable(entry, &out_path) {
        return Ok(EntrySyncResult::Present);
    }

    let fdid = manifest_entry_fdid(entry);
    if extract_manifest_entry(fdid, &out_path)? && entry_is_present_and_usable(entry, &out_path) {
        return Ok(EntrySyncResult::Extracted);
    }

    if extract_manifest_entry_by_path(entry, &out_path)?
        && entry_is_present_and_usable(entry, &out_path)
    {
        return Ok(EntrySyncResult::Extracted);
    }

    Ok(EntrySyncResult::Missing)
}

fn extract_manifest_entry(fdid: Option<u32>, out_path: &Path) -> crate::Result<bool> {
    match fdid {
        Some(fdid) => extract_fdid(fdid, out_path),
        None => Ok(false),
    }
}

#[cfg(feature = "casc")]
pub fn extract_fdid(fdid: u32, out_path: &Path) -> crate::Result<bool> {
    if !casc_available() {
        return Err(casc_unavailable_error());
    }
    remove_missing_marker(out_path);
    extract_fdid_with_cdn_fallback(
        fdid,
        out_path,
        |fdid, out_path| {
            let resolver = crate::asset_resolver_config::resolver();
            Ok(resolver.ensure_cached(fdid, out_path).is_some())
        },
        extract_fdid_from_cdn,
    )
}

#[cfg(not(feature = "casc"))]
pub fn extract_fdid(_fdid: u32, _out_path: &Path) -> crate::Result<bool> {
    Err(casc_feature_error())
}

#[cfg(feature = "casc")]
fn extract_manifest_entry_by_path(entry: &str, out_path: &Path) -> crate::Result<bool> {
    if !casc_available() {
        return Err(casc_unavailable_error());
    }
    remove_missing_marker(out_path);
    let asset_paths = casc_manifest_path_candidates(entry);
    let data = match casc_path_reader()?.read_first_path(&asset_paths) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("CASC path extraction failed for {entry}: {error}");
            return Ok(false);
        }
    };
    write_extracted_casc_path(out_path, &data)?;
    eprintln!(
        "CASC: extracted path {} -> {}",
        asset_paths[0],
        out_path.display()
    );
    Ok(true)
}

#[cfg(not(feature = "casc"))]
fn extract_manifest_entry_by_path(_entry: &str, _out_path: &Path) -> crate::Result<bool> {
    Err(casc_feature_error())
}

#[cfg(not(feature = "casc"))]
fn casc_feature_error() -> crate::Error {
    crate::Error::Other("Blizzard UI CASC sync requires the `casc` feature".to_string())
}

#[cfg(feature = "casc")]
fn casc_unavailable_error() -> crate::Error {
    let product = crate::asset_resolver_config::active_profile_casc_product();
    crate::Error::Other(format!(
        "local WoW CASC data is not available; set WOW_INSTALL_PATH or WOW_DATA_PATH, or add the install path to {}, and make sure WOW_SIM_CASC is not 0",
        crate::install_paths::settings_hint(product)
    ))
}

#[cfg(test)]
mod tests;
