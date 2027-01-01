//! Variables that the crates of the simulator core read with `env!`.
use std::path::{Path, PathBuf};

#[path = "locked_rilua.rs"]
mod locked_rilua;

pub fn repository_root(manifest_dir: &Path) -> PathBuf {
    if manifest_dir.join("Cargo.lock").is_file() {
        return manifest_dir.to_path_buf();
    }
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("a crate of the core should be two levels below the repository root")
        .to_path_buf()
}

pub fn publish(root: &Path) {
    println!("cargo:rustc-env=WOW_UI_SIM_SOURCE_ROOT={}", root.display());
    publish_rilua_compiler_revision(root);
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
