use std::path::{Path, PathBuf};

#[cfg(feature = "native-duration-formatting")]
#[path = "build/intl_native.rs"]
mod intl_native;
#[path = "build/locked_rilua.rs"]
mod locked_rilua;
#[path = "build/modern_retail_api.rs"]
mod modern_retail_api;

fn main() {
    modern_retail_api::emit();
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = repository_root(&manifest_dir);
    println!("cargo:rerun-if-changed={}", root.join("build.rs").display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("build/modern_retail_api.rs").display()
    );
    let package = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    if package == "wow-ui-sim-core" {
        publish_core_build_env(&root);
    }
    if package == "wow-ui-sim" {
        embed_windows_icon(&root);
    }
}

fn repository_root(manifest_dir: &Path) -> PathBuf {
    if manifest_dir.join("Cargo.lock").is_file() {
        return manifest_dir.to_path_buf();
    }
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("core crate should be two levels below the repository root")
        .to_path_buf()
}

fn publish_core_build_env(root: &Path) {
    println!("cargo:rustc-env=WOW_UI_SIM_SOURCE_ROOT={}", root.display());
    publish_rilua_compiler_revision(root);
    #[cfg(feature = "native-duration-formatting")]
    intl_native::build(root);
}

fn publish_rilua_compiler_revision(root: &Path) {
    let path = root.join("Cargo.lock");
    println!("cargo:rerun-if-changed={}", path.display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("build/locked_rilua.rs").display()
    );
    let lock = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {} for compiler identity: {error}", path.display()));
    let revision = locked_rilua::parse_locked_rilua_revision(&lock)
        .unwrap_or_else(|error| panic!("{} compiler identity: {error}", path.display()));
    println!("cargo:rustc-env=WOW_SIM_RILUA_COMPILER_REVISION={revision}");
}

fn embed_windows_icon(root: &Path) {
    let icon = root.join("installer/wow-sim.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon.to_str().expect("icon path is UTF-8"));
    if let Err(error) = res.compile() {
        println!("cargo:warning=failed to embed Windows icon resource: {error}");
    }
}
