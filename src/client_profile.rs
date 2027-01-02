//! WoW client profile selection — retail, PTR, wrath, mists, era, anniversary, Forever.
//!
//! Exactly one client profile marker must be enabled. The active profile
//! determines which profile-scoped Blizzard UI cache the addon loader reads;
//! cumulative retail epoch features select the exposed API version separately.

#[cfg(all(
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    not(feature = "client-ptr"),
    feature = "profile-retail",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-ptr",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wrath",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-mists",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-anniversary"),
    feature = "client-era",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    feature = "client-anniversary",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wowforever",
))]
pub use sim_base::client_profile::ACTIVE;
pub use sim_base::client_profile::ACTIVE_INTERFACE_VERSION;
#[cfg(feature = "retail-12-1-5")]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(all(not(feature = "retail-12-1-5"), feature = "retail-12-1-0"))]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    feature = "retail-12-0-7"
))]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    not(feature = "retail-12-0-7"),
    feature = "retail-12-0-5"
))]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    not(feature = "retail-12-0-7"),
    not(feature = "retail-12-0-5"),
    feature = "retail-12-0-0"
))]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(not(feature = "retail-12-0-0"))]
pub use sim_base::client_profile::ACTIVE_RETAIL_API_EPOCH;
#[cfg(not(feature = "client-ptr"))]
pub(crate) use sim_base::client_profile::CLIENT_BUILD;
pub(crate) use sim_base::client_profile::CLIENT_BUILD_DATE;
#[cfg(not(feature = "client-ptr"))]
pub(crate) use sim_base::client_profile::CLIENT_VERSION;
pub use sim_base::client_profile::ClientProfile;
pub use sim_base::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
pub(crate) use sim_base::client_profile::HAS_VECTOR_GRAPHICS;
pub use sim_base::client_profile::LEARNS_FROM_CLASS_DATA;
pub use sim_base::client_profile::RETAIL_API_INTERFACE_VERSION;
pub use sim_base::client_profile::RetailApiEpoch;
pub use sim_base::client_profile::SIMULATOR_LOCALE;
use sim_base::client_profile::blizzard_ui_addons_dir_under_with_cache;
pub use sim_base::client_profile::has_secure_publication_table;
pub use sim_base::client_profile::is_active_retail_12_1_5;
pub use sim_base::client_profile::is_retail_profile;
pub use sim_base::client_profile::registers_retail_12_1_models;
pub(crate) use sim_system::client_profile::CLIENT_INTERFACE;
pub use sim_system::client_profile::EXPANSION_LEVEL_CAPS;
use std::path::{Path, PathBuf};

pub(crate) fn client_identity() -> crate::Result<(String, String)> {
    #[cfg(feature = "client-ptr")]
    {
        let identity = crate::blizzard_ui_sync::ptr_client_identity()?;
        return Ok((identity.version, identity.build));
    }

    #[cfg(not(feature = "client-ptr"))]
    Ok((CLIENT_VERSION.to_owned(), CLIENT_BUILD.to_owned()))
}

/// Path to the AddOns directory for the active profile.
///
/// Prefer a completed cache-managed Blizzard UI source tree for every client
/// profile, otherwise return the profile-scoped default cache path so startup
/// can sync it from the profile's configured source.
pub fn blizzard_ui_addons_dir() -> PathBuf {
    blizzard_ui_addons_dir_under_with_cache(
        &PathBuf::from(env!("WOW_UI_SIM_SOURCE_ROOT")),
        crate::blizzard_ui_sync::cached_blizzard_ui_addons_path(),
    )
}

/// Absolute path to the AddOns directory for the active profile, anchored at `root`.
///
/// Tests typically pass `Path::new(env!("WOW_UI_SIM_SOURCE_ROOT"))` so the path resolves
/// regardless of the test's current working directory.
pub fn blizzard_ui_addons_dir_under(root: &Path) -> PathBuf {
    blizzard_ui_addons_dir_under_with_cache(
        root,
        crate::blizzard_ui_sync::cached_blizzard_ui_addons_path(),
    )
}

/// Path to the FrameXML.toc under the active profile, if it exists on disk.
///
/// Wrath ships its UI as a flat `Interface/FrameXML/` tree alongside `Interface/AddOns/`;
/// retail and mists collapsed FrameXML into `Blizzard_*` addons and have no top-level
/// FrameXML directory. Callers use this to load a synthetic "FrameXML" addon before
/// the regular Blizzard_* discovery pass.
pub fn blizzard_ui_framexml_toc() -> Option<PathBuf> {
    let addons_dir = blizzard_ui_addons_dir();
    [
        addons_dir.join("FrameXML").join("FrameXML.toc"),
        addons_dir
            .parent()
            .unwrap_or(&addons_dir)
            .join("FrameXML")
            .join("FrameXML.toc"),
    ]
    .into_iter()
    .find(|toc| toc.exists())
}

#[cfg(test)]
#[cfg_attr(not(feature = "client-mists"), allow(unused_imports))]
mod tests {
    use super::*;

    /// The bundled addons ship with the simulator, so their TOCs list every
    /// interface number it can report; the loader requires an exact match.
    /// The identity in this module must match the Blizzard UI that is loaded.
    #[test]
    fn client_identity_matches_blizzard_ui_cache_provenance() {
        let addons = crate::blizzard_ui_sync::default_cache_addons_path().unwrap();
        let provenance =
            std::fs::read_to_string(addons.join(".wow-ui-sim-blizzard-ui-provenance")).unwrap();
        let cached = provenance
            .lines()
            .find_map(|line| line.strip_prefix("version="));
        let (version, build) = client_identity().unwrap();
        if ACTIVE == ClientProfile::Wrath {
            assert_eq!(cached, None, "Wrath records only a Gethe revision");
            assert_eq!((version.as_str(), build.as_str()), ("3.3.5", "12340"));
        } else {
            assert_eq!(cached, Some(format!("{version}.{build}").as_str()));
        }
    }
}
