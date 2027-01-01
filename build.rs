use std::path::Path;

#[path = "build/modern_retail_api.rs"]
mod modern_retail_api;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/modern_retail_api.rs");
    modern_retail_api::emit();
    embed_windows_icon();
}

fn embed_windows_icon() {
    let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join("installer/wow-sim.ico");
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
