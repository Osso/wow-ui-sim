//! Integration tests for CASC asset loading (textures + fonts).
//!
//! These tests require a real WoW install discoverable by
//! [`asset_resolver::wow_install_path`] (`WOW_INSTALL_PATH` /
//! `WOW_DATA_PATH` env, otherwise the built-in candidate list). When no
//! install is found they print a skip message and pass — CI without CASC
//! is expected to skip rather than fail. The two atlas tests write their own
//! install.
//!
//! Tests are gated on the `casc` Cargo feature; with `--no-default-features`
//! the file compiles to nothing.

#![cfg(feature = "casc")]

use wow_ui_sim::{font::WowFontSystem, texture::TextureManager};

fn casc_available() -> bool {
    if std::env::var("WOW_SIM_CASC").ok().as_deref() == Some("0") {
        eprintln!("skipping: WOW_SIM_CASC=0");
        return false;
    }
    let Some(install) = asset_resolver::wow_install_path() else {
        eprintln!("skipping: no WoW install discovered");
        return false;
    };
    eprintln!("CASC tests using install at {}", install.display());
    true
}

fn casc_resolution_contains_fdid(fdid: u32) -> bool {
    let Some(install) = asset_resolver::wow_install_path() else {
        return false;
    };
    asset_resolver::casc_resolver::open_resolution_cache_for_install(install)
        .ok()
        .is_some_and(|cache| cache.resolve_fdid(fdid).is_some())
}

#[cfg(feature = "client-retail")]
const CAMPSITE_ATLAS: &str = "Interface/Collections/UICampCollection.blp";
#[cfg(feature = "client-retail")]
const EXTRACT_CASE: &str = "casc_loading::casc_extracts_two_installed_atlas_fdids";
#[cfg(feature = "client-retail")]
const CACHE_CASE: &str = "casc_loading::casc_cache_rejects_stale_texture_and_crop";
/// The FileDataID and the side length of `CAMPSITE_ATLAS` and of a quest background.
#[cfg(feature = "client-retail")]
const ATLASES: [(u32, u32); 2] = [(6375814, 1024), (4635827, 512)];

#[path = "common/bounded_process.rs"]
mod bounded_process;
#[cfg(feature = "client-retail")]
#[path = "common/gui_casc_cache.rs"]
mod gui_casc_cache;

/// Run `case` as a child that sees only a written install with the two atlases.
/// `root` is its cache directory.
#[cfg(feature = "client-retail")]
fn run_with_private_install(case: &str, root: &std::path::Path) {
    let install = root.join("install");
    let assets = ATLASES.map(|(id, side)| (id, dxt1_texture(side)));
    gui_casc_cache::write_install(
        &install,
        gui_casc_cache::Options {
            archived_assets: &assets,
            ..Default::default()
        },
    );
    let catalog = root.join("catalog");
    std::fs::create_dir_all(&catalog).unwrap();
    std::fs::write(catalog.join("community-listfile.csv"), b"").unwrap();
    let result = bounded_process::output(
        90,
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", case, "--nocapture"])
            .env("WOW_SIM_CASC_PRIVATE_INSTALL", "1")
            .env("WOW_SIM_CASC", "1")
            .env("WOW_PRODUCT", "wow")
            .env("WOW_INSTALL_PATH", install)
            .env_remove("WOW_DATA_PATH")
            .env("ASSET_RESOLVER_DATA_DIR", catalog)
            .env("ASSET_RESOLVER_CACHE_DIR", root.join("resolver"))
            .env("XDG_CACHE_HOME", root),
    )
    .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(feature = "client-retail")]
fn in_private_install() -> bool {
    std::env::var_os("WOW_SIM_CASC_PRIVATE_INSTALL").is_some()
}

#[cfg(feature = "client-retail")]
#[test]
fn casc_extracts_two_installed_atlas_fdids() {
    let root = tempfile::tempdir().unwrap();
    if !in_private_install() {
        return run_with_private_install(EXTRACT_CASE, root.path());
    }
    for (id, side) in ATLASES {
        let path = wow_ui_sim::asset_resolver_config::resolver()
            .ensure_cached(id, &root.path().join(format!("{id}.blp")))
            .expect("fresh CASC extraction");
        assert_eq!(
            sim_texture::read_texture_dimensions(&path).unwrap(),
            (side, side)
        );
        assert!(std::fs::read(&path).unwrap() == dxt1_texture(side), "{id}");
    }
}

#[cfg(feature = "client-retail")]
fn seed_stale_atlas(root: &std::path::Path) {
    use sim_texture::resolve::{CROP_CACHE_VERSION, store_persistent_sub_region_cache};
    let relative = "interface/collections/uicampcollection.blp";
    let extract_root = root.join("wow-ui-sim/casc-extract");
    let stale_path = extract_root.join(relative);
    let stale_bytes = dxt1_texture(ATLASES[1].1);
    let stale_key = cascette_crypto::ContentKey::from_data(&stale_bytes);
    let recorded = extract_root
        .join("by-content")
        .join(stale_key.to_string())
        .join(relative);
    for path in [stale_path, recorded] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &stale_bytes).unwrap();
    }
    let normalized = wow_ui_sim::texture::normalize_wow_path(CAMPSITE_ATLAS);
    let key = format!("{normalized}#0_0_2_2#v{CROP_CACHE_VERSION}");
    let stale_crop = wow_ui_sim::texture::TextureData {
        width: 1,
        height: 1,
        pixels: std::sync::Arc::from([0, 0, 0, 255]),
    };
    store_persistent_sub_region_cache(&root.join("wow-ui-sim/crop-cache"), &key, &stale_crop);
}

#[cfg(feature = "client-retail")]
fn assert_fresh_atlas_and_crop() {
    let mut manager = TextureManager::new();
    let crop = manager.load_sub_region(CAMPSITE_ATLAS, 0, 0, 2, 2).unwrap();
    assert_eq!((crop.width, crop.height), (2, 2));
    let texture = manager.load(CAMPSITE_ATLAS).unwrap();
    assert_eq!((texture.width, texture.height), (1024, 1024));
}

#[cfg(feature = "client-retail")]
#[test]
fn casc_cache_rejects_stale_texture_and_crop() {
    if in_private_install() {
        return assert_fresh_atlas_and_crop();
    }
    let root = tempfile::tempdir().unwrap();
    seed_stale_atlas(root.path());
    run_with_private_install(CACHE_CASE, root.path());
}

#[test]
fn casc_resolves_baseline_textures() {
    if !casc_available() {
        return;
    }

    let mut mgr = TextureManager::new();
    let probes = [
        ("Interface\\Buttons\\UI-Panel-Button-Up", 128, 32),
        ("Interface\\DialogFrame\\UI-DialogBox-Background", 64, 64),
        ("Interface\\Icons\\INV_Misc_QuestionMark", 64, 64),
    ];

    for (path, want_w, want_h) in probes {
        let td = mgr
            .load(path)
            .unwrap_or_else(|| panic!("CASC failed to resolve {path}"));
        assert_eq!(
            (td.width, td.height),
            (want_w, want_h),
            "{path}: dims mismatch"
        );
    }
}

#[test]
fn casc_resolves_legacy_encoding_key_fallback_textures() {
    if !casc_available() {
        return;
    }

    let mut mgr = TextureManager::new();
    let probes = [
        "Interface\\Common\\CurrencyWindow",
        "Interface\\FrameGeneral\\UIFrameMetal2x",
        "Interface\\FrameGeneral\\UIFrameMetalHorizontal2x",
        "Interface\\FrameGeneral\\UIFrameMetalVertical2x",
        "Interface\\FrameGeneral\\UIFrameTabs",
        "Interface\\Options\\OptionsExpandListButton",
        "Interface\\PaperDollInfoFrame\\PaperDollInfoPart1",
    ];

    for path in probes {
        let td = mgr
            .load(path)
            .unwrap_or_else(|| panic!("CASC fallback failed to resolve {path}"));
        assert!(td.width > 0, "{path}: expected non-zero width");
        assert!(td.height > 0, "{path}: expected non-zero height");
    }
}

#[test]
fn casc_resolves_baseline_fonts() {
    if !casc_available() {
        return;
    }

    let probes = [
        "Fonts/FRIZQT__.TTF",
        "Fonts/ARIALN.TTF",
        "Fonts/FRIZQT___CYR.TTF",
    ];
    let resolver = wow_ui_sim::asset_resolver_config::resolver();
    for path in probes {
        let fdid = resolver
            .lookup_path(path)
            .unwrap_or_else(|| panic!("listfile miss for {path}"));
        if !casc_resolution_contains_fdid(fdid) {
            eprintln!("skipping {path}: fdid {fdid} missing from CASC resolution cache");
            continue;
        }
        let bytes = resolver
            .resolve_bytes(fdid)
            .unwrap_or_else(|| panic!("resolve_bytes failed for {path} (fdid {fdid})"));
        assert!(
            !bytes.is_empty(),
            "{path} (fdid {fdid}) returned empty bytes"
        );
    }

    let fs = WowFontSystem::new();
    let friz = fs.family_name(Some("Fonts\\FRIZQT__.TTF")).unwrap();
    let arialn = fs.family_name(Some("Fonts\\ARIALN.TTF")).unwrap();
    let friz_cyr = fs.family_name(Some("Fonts\\FRIZQT___CYR.TTF")).unwrap();

    assert_ne!(friz, arialn, "FRIZQT__ should not use ARIALN fallback");
    assert_ne!(friz, friz_cyr, "FRIZQT__ should not use Cyrillic fallback");
    assert_ne!(
        arialn, friz_cyr,
        "ARIALN should not use the Cyrillic fallback"
    );
}

const CACHED_TEXTURE: &str = "Interface\\DialogFrame\\UI-DialogBox-Background";
const CACHED_TEXTURE_FILE: &str = "interface/dialogframe/ui-dialogbox-background.blp";
const CACHED_TEXTURE_CASE: &str = "casc_loading::extract_cache_serves_textures_without_an_install";
const CACHED_TEXTURE_MESSAGE: &str = "No WoW install found; using cached textures";

/// A black DXT1 texture of `side` x `side` pixels with one mip.
fn dxt1_texture(side: u32) -> Vec<u8> {
    const MIP_OFFSET: u32 = 148 + 1024;
    let mip_size = side.div_ceil(4).pow(2) * 8;
    let mut blp = vec![0u8; (MIP_OFFSET + mip_size) as usize];
    blp[..12].copy_from_slice(b"BLP2\x01\0\0\0\x02\0\0\x01");
    blp[12..16].copy_from_slice(&side.to_le_bytes());
    blp[16..20].copy_from_slice(&side.to_le_bytes());
    blp[20..24].copy_from_slice(&MIP_OFFSET.to_le_bytes());
    blp[84..88].copy_from_slice(&mip_size.to_le_bytes());
    blp
}

fn write_cached_texture(cache: &std::path::Path) -> std::path::PathBuf {
    let path = cache
        .join("wow-ui-sim/casc-extract")
        .join(CACHED_TEXTURE_FILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, dxt1_texture(4)).unwrap();
    path
}

fn files_below(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files_below(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// Run the child case and return its stderr and the number of persistent crops.
fn run_cached_texture_case(casc: &str, install: Option<&std::path::Path>) -> (String, usize) {
    let cache = tempfile::tempdir().unwrap();
    let texture = write_cached_texture(cache.path());
    let expected = if casc == "0" { "missing" } else { "found" };
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", CACHED_TEXTURE_CASE, "--nocapture"])
        .env("WOW_SIM_CACHED_TEXTURE_FIXTURE", expected)
        .env("WOW_SIM_CASC", casc)
        .env("XDG_CACHE_HOME", cache.path())
        .env("ASSET_RESOLVER_CACHE_DIR", cache.path().join("resolver"));
    if let Some(install) = install {
        command.env("WOW_INSTALL_PATH", install);
    }
    let output = bounded_process::output(90, &mut command).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");
    let extract_root = cache.path().join("wow-ui-sim/casc-extract");
    assert_eq!(files_below(&extract_root), [texture]);
    let crops = files_below(&cache.path().join("wow-ui-sim/crop-cache")).len();
    (stderr, crops)
}

fn assert_cached_texture_fixture(expected: &str) {
    let mut manager = TextureManager::new();
    let size = manager
        .load(CACHED_TEXTURE)
        .map(|data| (data.width, data.height));
    let crop = manager
        .load_sub_region(CACHED_TEXTURE, 0, 0, 2, 2)
        .map(|data| (data.width, data.height));
    let found = expected == "found";
    assert_eq!(size, found.then_some((4, 4)));
    assert_eq!(crop, found.then_some((2, 2)));
}

#[test]
fn extract_cache_serves_textures_without_an_install() {
    if let Ok(expected) = std::env::var("WOW_SIM_CACHED_TEXTURE_FIXTURE") {
        return assert_cached_texture_fixture(&expected);
    }
    // An install without textures: a real one can hold the texture as a loose file.
    let install = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(install.path().join("Data/data")).unwrap();
    let (stderr, crops) = run_cached_texture_case("0", Some(install.path()));
    assert!(!stderr.contains(CACHED_TEXTURE_MESSAGE), "{stderr}");
    assert_eq!(crops, 0);

    let (stderr, crops) = run_cached_texture_case("1", Some(install.path()));
    assert!(!stderr.contains(CACHED_TEXTURE_MESSAGE), "{stderr}");
    assert_eq!(crops, 1, "an install keeps the persistent crop cache");

    if asset_resolver::wow_install_path().is_some() {
        eprintln!("skipping the no-install case: a WoW install was discovered");
        return;
    }
    let (stderr, crops) = run_cached_texture_case("1", None);
    assert_eq!(
        stderr.matches(CACHED_TEXTURE_MESSAGE).count(),
        1,
        "{stderr}"
    );
    assert_eq!(crops, 0, "crops of an unknown version are not persisted");
}

const CACHED_FONT_CASE: &str = "casc_loading::font_cache_serves_fonts_without_an_install";

/// Run the child case with `ascii.ttf` as the only font in the cache.
fn run_cached_font_case(casc: &str) {
    let cache = tempfile::tempdir().unwrap();
    let font = cache.path().join("wow-ui-sim/fonts/FRIZQT__.TTF");
    std::fs::create_dir_all(font.parent().unwrap()).unwrap();
    std::fs::write(&font, include_bytes!("fixtures/overhang_font/ascii.ttf")).unwrap();
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", CACHED_FONT_CASE, "--nocapture"])
        .env("WOW_SIM_CACHED_FONT_FIXTURE", casc)
        .env("WOW_SIM_CASC", casc)
        .env("XDG_CACHE_HOME", cache.path())
        .env("ASSET_RESOLVER_CACHE_DIR", cache.path().join("resolver"));
    let output = bounded_process::output(90, &mut command).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(files_below(cache.path()), [font], "the cache is read-only");
}

#[test]
fn font_cache_serves_fonts_without_an_install() {
    if let Ok(casc) = std::env::var("WOW_SIM_CACHED_FONT_FIXTURE") {
        let fonts = WowFontSystem::new();
        let family = fonts.family_name(Some("Fonts\\FRIZQT__.TTF"));
        assert_eq!(family == Some("Test Ascii"), casc == "1", "{family:?}");
        return;
    }
    run_cached_font_case("0");
    if asset_resolver::wow_install_path().is_some() {
        eprintln!("skipping the no-install case: a WoW install was discovered");
        return;
    }
    run_cached_font_case("1");
}
