//! Shared cfg alias for the Retail-12.1.5/PTR/PTR-era modern API surface plus Forever.
//!
//! The workspace feature graph cannot add a new Cargo feature without changing
//! Cargo.toml, so build scripts emit this alias once from the existing feature
//! set. Profile code uses `#[cfg(modern_retail_api)]` instead of repeating the
//! feature list.

pub fn emit() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_RETAIL_12_1_5");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_CLIENT_WOWFOREVER");
    println!("cargo:rustc-check-cfg=cfg(modern_retail_api)");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_CLIENT_PTR");
    println!("cargo:rustc-check-cfg=cfg(ptr_forever_api)");
    emit_classic_client_api();
    emit_vanilla_client_api();
    emit_collections_api();
    emit_local_channel_api();
    if std::env::var_os("CARGO_FEATURE_RETAIL_12_1_5").is_some()
        || std::env::var_os("CARGO_FEATURE_CLIENT_WOWFOREVER").is_some()
    {
        println!("cargo:rustc-cfg=modern_retail_api");
    }
    if std::env::var_os("CARGO_FEATURE_CLIENT_PTR").is_some()
        || std::env::var_os("CARGO_FEATURE_CLIENT_WOWFOREVER").is_some()
    {
        println!("cargo:rustc-cfg=ptr_forever_api");
    }
}

/// Retail, PTR, Forever and Mists run their collections journal on the shared model:
/// they declare its queries with the same names, arguments and results.
fn emit_collections_api() {
    println!("cargo:rustc-check-cfg=cfg(collections_api)");
    for feature in [
        "CLIENT_RETAIL",
        "CLIENT_PTR",
        "CLIENT_WOWFOREVER",
        "CLIENT_MISTS",
    ] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=collections_api");
        }
    }
}

/// Mists, Era and Anniversary share the current Classic UI branch: their cached
/// combat-audio and aura-visibility declarations and consumers are identical.
fn emit_classic_client_api() {
    println!("cargo:rustc-check-cfg=cfg(classic_client_api)");
    for feature in ["CLIENT_MISTS", "CLIENT_ERA", "CLIENT_ANNIVERSARY"] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=classic_client_api");
        }
    }
}

/// Era and Anniversary run the Vanilla UI.
fn emit_vanilla_client_api() {
    println!("cargo:rustc-check-cfg=cfg(vanilla_client_api)");
    for feature in ["CLIENT_ERA", "CLIENT_ANNIVERSARY"] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=vanilla_client_api");
        }
    }
}

/// The joined-channel display rows, selection and membership queries.
fn emit_local_channel_api() {
    println!("cargo:rustc-check-cfg=cfg(local_channel_api)");
    for feature in [
        "CLIENT_RETAIL",
        "CLIENT_PTR",
        "CLIENT_WOWFOREVER",
        "CLIENT_WRATH",
    ] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=local_channel_api");
        }
    }
}
