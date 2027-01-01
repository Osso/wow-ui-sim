#[cfg(feature = "casc")]
use std::path::PathBuf;
#[cfg(feature = "casc")]
use std::sync::OnceLock;

#[cfg(feature = "casc")]
static RESOLVER: OnceLock<asset_resolver::CascListfileResolver> = OnceLock::new();
#[cfg(feature = "casc")]
static CASC_RESOLUTION: OnceLock<Option<asset_resolver::casc_cache::CascResolutionCache>> =
    OnceLock::new();

#[cfg(feature = "casc")]
static CASC_SOURCE: OnceLock<CascSource> = OnceLock::new();

/// Where textures and fonts of the game come from in this process.
#[cfg(feature = "casc")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascSource {
    /// `WOW_SIM_CASC=0`: no install and no cache of its files.
    Disabled,
    /// No install: files that an earlier run extracted, read-only.
    ExtractCache,
    Install,
}

#[cfg(feature = "casc")]
impl CascSource {
    fn select(opt_out: Option<&str>, install_found: impl FnOnce() -> bool) -> Self {
        if opt_out == Some("0") {
            Self::Disabled
        } else if install_found() {
            Self::Install
        } else {
            Self::ExtractCache
        }
    }
}

#[cfg(feature = "casc")]
pub fn casc_source() -> CascSource {
    *CASC_SOURCE.get_or_init(|| {
        CascSource::select(std::env::var("WOW_SIM_CASC").ok().as_deref(), || {
            asset_resolver::wow_install_path().is_some()
        })
    })
}

#[cfg(feature = "casc")]
pub(crate) fn casc_asset_key(fdid: u32) -> Option<cascette_crypto::ContentKey> {
    let cache = CASC_RESOLUTION
        .get_or_init(open_texture_resolution_cache)
        .as_ref()?;
    let (content, _) = cache.resolve_fdid(fdid)?;
    Some(cascette_crypto::ContentKey::from_bytes(content))
}

#[cfg(feature = "casc")]
fn open_texture_resolution_cache() -> Option<asset_resolver::casc_cache::CascResolutionCache> {
    configure_casc_product_env();
    let Some(install) = asset_resolver::wow_install_path() else {
        let product = std::env::var_os("WOW_PRODUCT")?;
        return newest_resolution_cache(&cache_root().join("casc").join(product));
    };
    asset_resolver::casc_resolver::open_resolution_cache_for_install(install)
        .map_err(|error| eprintln!("CASC texture content-key validation unavailable; preserving existing bytes: {error}"))
        .ok()
}

/// Without an install the active build is unknown; the newest usable build of
/// the product stands in for it. Opening is read-only and skips stale caches.
#[cfg(feature = "casc")]
pub fn newest_resolution_cache(
    product_dir: &std::path::Path,
) -> Option<asset_resolver::casc_cache::CascResolutionCache> {
    let mut builds: Vec<_> = std::fs::read_dir(product_dir)
        .ok()?
        .filter_map(|entry| {
            let dir = entry.ok()?.path();
            let modified = std::fs::metadata(dir.join("resolution.sqlite"))
                .and_then(|metadata| metadata.modified())
                .ok()?;
            Some((modified, dir))
        })
        .collect();
    builds.sort_unstable();
    builds
        .iter()
        .rev()
        .find_map(|(_, dir)| asset_resolver::casc_cache::CascResolutionCache::open(dir).ok())
}

#[cfg(feature = "casc")]
pub fn resolver() -> &'static asset_resolver::CascListfileResolver {
    configure_casc_product_env();
    RESOLVER.get_or_init(|| asset_resolver::CascListfileResolver::new(config()))
}

#[cfg(feature = "casc")]
pub fn configure_casc_product_env() {
    if std::env::var_os("WOW_PRODUCT").is_none() {
        unsafe {
            std::env::set_var("WOW_PRODUCT", active_profile_casc_product());
        }
    }
}

#[cfg(feature = "casc")]
pub fn active_profile_casc_product() -> &'static str {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Ptr => "wowxptr",
        crate::client_profile::ClientProfile::Wrath
        | crate::client_profile::ClientProfile::Mists => "wow_classic",
        crate::client_profile::ClientProfile::Era
        | crate::client_profile::ClientProfile::Anniversary => "wow_classic_era",
        crate::client_profile::ClientProfile::Retail => "wow",
        crate::client_profile::ClientProfile::WowForever => "wowf",
    }
}

#[cfg(feature = "casc")]
fn config() -> asset_resolver::AssetResolverConfig {
    let cache_root = cache_root();
    asset_resolver::AssetResolverConfig::new()
        .with_cache_root(&cache_root)
        .with_shared_data_root(cache_root.join("data"))
}

#[cfg(feature = "casc")]
fn cache_root() -> PathBuf {
    std::env::var_os("ASSET_RESOLVER_CACHE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(default_cache_root)
}

#[cfg(feature = "casc")]
fn default_cache_root() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("asset-resolver")
}

#[cfg(all(test, feature = "casc"))]
mod tests {
    use super::CascSource;

    #[test]
    fn casc_source_uses_the_extract_cache_only_without_an_install() {
        let select = |opt_out, install| CascSource::select(opt_out, || install);
        assert_eq!(select(None, true), CascSource::Install);
        assert_eq!(select(Some("1"), true), CascSource::Install);
        assert_eq!(select(None, false), CascSource::ExtractCache);
        assert_eq!(select(Some("0"), true), CascSource::Disabled);
        assert_eq!(select(Some("0"), false), CascSource::Disabled);
    }

    #[test]
    fn resolver_can_be_created_without_game_engine_root() {
        let resolver = super::new_test_resolver();

        assert!(resolver.lookup_path("not/a/real/path.blp").is_none());
    }

    #[test]
    #[cfg(feature = "client-wowforever")]
    fn wowforever_profile_selects_wowf_product() {
        assert_eq!(super::active_profile_casc_product(), "wowf");
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_profile_selects_wowxptr_product() {
        assert_eq!(super::active_profile_casc_product(), "wowxptr");
    }
}

#[cfg(all(test, feature = "casc"))]
fn new_test_resolver() -> asset_resolver::CascListfileResolver {
    asset_resolver::CascListfileResolver::new(config())
}
