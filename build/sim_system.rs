//! Build script of `sim-system`: the only crate that builds the native ICU bridge.
use std::path::Path;

#[path = "core_env.rs"]
mod core_env;
#[cfg(feature = "native-duration-formatting")]
#[path = "intl_native.rs"]
mod intl_native;
#[path = "modern_retail_api.rs"]
mod modern_retail_api;

fn main() {
    modern_retail_api::emit();
    let root = core_env::repository_root(Path::new(env!("CARGO_MANIFEST_DIR")));
    for file in ["sim_system.rs", "core_env.rs", "modern_retail_api.rs"] {
        println!(
            "cargo:rerun-if-changed={}",
            root.join("build").join(file).display()
        );
    }
    core_env::publish(&root);
    #[cfg(feature = "native-duration-formatting")]
    intl_native::build(&root);
}
