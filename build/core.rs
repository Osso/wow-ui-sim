//! Build script of `wow-ui-sim-core`.
use std::path::{Path, PathBuf};

#[cfg(feature = "native-duration-formatting")]
#[path = "intl_native.rs"]
mod intl_native;
#[path = "locked_rilua.rs"]
mod locked_rilua;
#[path = "modern_retail_api.rs"]
mod modern_retail_api;

fn main() {
    modern_retail_api::emit();
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("core crate should be two levels below the repository root");
    for file in ["core.rs", "modern_retail_api.rs"] {
        println!(
            "cargo:rerun-if-changed={}",
            root.join("build").join(file).display()
        );
    }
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
