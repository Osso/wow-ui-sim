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
#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-mists"
    ),
    test
))]
pub(crate) use sim_base::client_profile::CLIENT_BUILD;
#[cfg(not(feature = "client-ptr"))]
#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-mists"
    ),
    test
))]
pub(crate) use sim_base::client_profile::CLIENT_VERSION;
pub use sim_base::client_profile::ClientProfile;
pub use sim_base::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
pub(crate) use sim_base::client_profile::HAS_VECTOR_GRAPHICS;
pub use sim_base::client_profile::RetailApiEpoch;
pub use sim_base::client_profile::SIMULATOR_LOCALE;
#[cfg(test)]
use sim_base::client_profile::blizzard_ui_addons_dir_under_with_cache;
pub use sim_base::client_profile::has_secure_publication_table;
pub use sim_base::client_profile::is_active_retail_12_1_5;
pub use sim_base::client_profile::registers_retail_12_1_models;
#[cfg(test)]
use std::path::Path;
#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-mists"
    ),
    test
))]
use std::path::PathBuf;

/// Player level cap of each expansion index. Forever has a level at index 0 only:
/// every other index has cap 0 (clean-room request 139).
pub const EXPANSION_LEVEL_CAPS: &[(i32, i32)] = match ACTIVE {
    ClientProfile::WowForever => &[(0, DEFAULT_MAX_PLAYER_LEVEL)],
    _ => PINNED_EXPANSION_LEVEL_CAPS,
};

/// Pinned Classic FrameXMLBase caps; Retail and PTR also supply the last two expansion caps.
const PINNED_EXPANSION_LEVEL_CAPS: &[(i32, i32)] = &[
    (0, 60),
    (1, 70),
    (2, 80),
    (3, 85),
    (4, 90),
    #[cfg(feature = "retail-12-1-5")]
    (10, 80),
    #[cfg(feature = "retail-12-1-5")]
    (11, DEFAULT_MAX_PLAYER_LEVEL),
];

/// Expansion that the client shows. VERIFIED (clean-room request 141): the client
/// reads `Locale.ClientDisplayExpansion`, which is 0 for Forever 1.60.1.70707
/// enUS and 11 for Retail 12.1.5.70783 and PTR 12.1.7.70493 enUS. INFERRED for
/// the other clients: the expansion that they run.
#[cfg(not(feature = "client-wrath"))]
pub(crate) const CLIENT_DISPLAY_EXPANSION_LEVEL: u32 = ACTIVE.current_expansion_level() as u32;

pub const CLIENT_INTERFACE: u32 =
    if matches!(ACTIVE, ClientProfile::Retail) && !cfg!(feature = "retail-12-1-0") {
        // Historical Retail epochs keep the 12.0.7 identity above.
        120007
    } else {
        ACTIVE_INTERFACE_VERSION
    };

#[cfg(test)]
#[cfg_attr(not(feature = "client-mists"), allow(unused_imports))]
mod tests {
    use super::*;

    #[cfg(not(modern_retail_api))]
    #[test]
    fn classic_player_cap_is_the_cap_of_the_running_expansion() {
        let running = (ACTIVE.current_expansion_level(), DEFAULT_MAX_PLAYER_LEVEL);
        assert!(EXPANSION_LEVEL_CAPS.contains(&running), "{running:?}");
    }

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_prefers_completed_cache_over_default_cache_path() {
        let root = tempfile::tempdir().expect("tempdir");
        let cache_path = root.path().join("cache/blizzard-ui/mists/AddOns");
        let resolved =
            blizzard_ui_addons_dir_under_with_cache(root.path(), Some(cache_path.clone()));

        assert_eq!(resolved, cache_path);
    }

    #[test]
    fn missing_cache_resolves_to_profile_scoped_cache_path() {
        let root = tempfile::tempdir().expect("tempdir");
        let resolved = blizzard_ui_addons_dir_under_with_cache(root.path(), None);

        assert!(
            resolved.ends_with(Path::new(ACTIVE.cache_subdir()).join("AddOns")),
            "Blizzard UI fallback path should be profile-scoped cache AddOns root, got {}",
            resolved.display()
        );
    }

    #[cfg(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-mists"
    ))]
    mod classic_tables {
        use super::*;

        /// Each Classic table records the build of its client's UI files, in its
        /// path or in its text (header or provenance file).
        #[test]
        fn classic_tables_record_the_client_build() {
            let root = Path::new(env!("WOW_UI_SIM_SOURCE_ROOT"));
            // Anniversary reads the Era tables.
            let client = if cfg!(feature = "client-mists") {
                "mists"
            } else {
                "era"
            };
            let mut recorded = Vec::new();
            for dir in [
                "data/blizzard",
                "data/third-party",
                "crates/sim-data-profile/data",
            ] {
                collect_recorded_builds(root, &root.join(dir), client, &mut recorded);
            }
            assert!(!recorded.is_empty(), "no {client} table records a build");
            recorded.retain(|(_, build)| build != CLIENT_BUILD);
            assert!(
                recorded.is_empty(),
                "not build {CLIENT_BUILD}: {recorded:?}"
            );
        }

        fn collect_recorded_builds(
            root: &Path,
            dir: &Path,
            client: &str,
            recorded: &mut Vec<(PathBuf, String)>,
        ) {
            for entry in std::fs::read_dir(dir).expect("data directory") {
                let path = entry.expect("data directory entry").path();
                if path.is_dir() {
                    collect_recorded_builds(root, &path, client, recorded);
                    continue;
                }
                let file = path.strip_prefix(root).expect("path under the source root");
                let name = file.to_string_lossy();
                if name.split(['/', '_', '.', '-']).any(|part| part == client) {
                    let builds = recorded_builds(root, file);
                    recorded.extend(builds.into_iter().map(|build| (file.into(), build)));
                }
            }
        }

        /// Builds of `CLIENT_VERSION` in the path and text of one file.
        fn recorded_builds(root: &Path, file: &Path) -> Vec<String> {
            let mut record = file.to_string_lossy().into_owned();
            // CSV and binary tables record their build in the path and provenance file.
            if !file.extension().is_some_and(|e| e == "csv" || e == "bin") {
                record += &std::fs::read_to_string(root.join(file)).expect("text table");
            }
            record
                .split(&format!("{CLIENT_VERSION}."))
                .skip(1)
                .map(|rest| {
                    rest.chars()
                        .take_while(char::is_ascii_digit)
                        .collect::<String>()
                })
                .filter(|build| !build.is_empty())
                .collect()
        }
    }
}
