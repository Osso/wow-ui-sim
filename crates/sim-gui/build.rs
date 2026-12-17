use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let icon = Path::new("../../installer/wow-sim.ico");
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
