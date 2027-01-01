//! Build script of `sim-base` and of the parts of the simulator core above it.
use std::path::Path;

#[path = "core_env.rs"]
mod core_env;
#[path = "modern_retail_api.rs"]
mod modern_retail_api;

fn main() {
    modern_retail_api::emit();
    let root = core_env::repository_root(Path::new(env!("CARGO_MANIFEST_DIR")));
    for file in ["sim_crate.rs", "core_env.rs", "modern_retail_api.rs"] {
        println!(
            "cargo:rerun-if-changed={}",
            root.join("build").join(file).display()
        );
    }
    core_env::publish(&root);
}
