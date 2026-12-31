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
    emit_chat_lockdown_api();
    emit_unit_secrecy_api();
    emit_collections_api();
    emit_scenario_api();
    emit_group_finder_api();
    emit_community_api();
    emit_black_market_api();
    emit_client_map_tables();
    emit_trade_skill_ui_api();
    emit_spell_display_api();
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

/// The clients of `modern_retail_api`, and Mists as the one exception to the native list:
/// the captured `wow_classic` list has no `C_BlackMarket`, but the client registers it
/// in each world Lua state. VERIFIED (clean-room answer 341, Mists 5.5.4.70631).
fn emit_black_market_api() {
    println!("cargo:rustc-check-cfg=cfg(black_market_api)");
    for feature in ["RETAIL_12_1_5", "CLIENT_WOWFOREVER", "CLIENT_MISTS"] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=black_market_api");
        }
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

/// Clients with the modern names of the group finder; 3.3.5a has the old ones.
fn emit_group_finder_api() {
    println!("cargo:rustc-check-cfg=cfg(group_finder_api)");
    for feature in [
        "RETAIL_12_1_5",
        "CLIENT_WOWFOREVER",
        "CLIENT_MISTS",
        "CLIENT_ERA",
        "CLIENT_ANNIVERSARY",
    ] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=group_finder_api");
        }
    }
}

/// Every client but 3.3.5a: they share the communities, the guild news and the guild requests.
fn emit_community_api() {
    println!("cargo:rustc-check-cfg=cfg(community_api)");
    for feature in [
        "RETAIL_12_1_5",
        "CLIENT_WOWFOREVER",
        "CLIENT_MISTS",
        "CLIENT_ERA",
        "CLIENT_ANNIVERSARY",
    ] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=community_api");
        }
    }
}

/// Clients whose `C_Scenario` has the nine functions of the scenario trackers.
/// Era and Anniversary have no scenarios.
fn emit_scenario_api() {
    println!("cargo:rustc-check-cfg=cfg(scenario_api)");
    for feature in ["RETAIL_12_1_5", "CLIENT_WOWFOREVER", "CLIENT_MISTS"] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=scenario_api");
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

/// Clients whose `ChatInfoDocumentation.lua` declares
/// `C_ChatInfo.InChatMessagingLockdown`: all but Wrath, Retail from 12.0.5.
fn emit_chat_lockdown_api() {
    println!("cargo:rustc-check-cfg=cfg(chat_lockdown_api)");
    for feature in [
        "RETAIL_12_0_5",
        "CLIENT_WOWFOREVER",
        "CLIENT_MISTS",
        "CLIENT_ERA",
        "CLIENT_ANNIVERSARY",
    ] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=chat_lockdown_api");
        }
    }
}

/// The clients that give the results of unit functions as secret values.
fn emit_unit_secrecy_api() {
    println!("cargo:rustc-check-cfg=cfg(unit_secrecy_api)");
    for feature in ["RETAIL_12_0_5", "CLIENT_WOWFOREVER"] {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        if std::env::var_os(variable).is_some() {
            println!("cargo:rustc-cfg=unit_secrecy_api");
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

/// Clients whose map list, map art, overlays and map rectangles come from their own
/// table exports (`src/client_map_tables.rs`). Anniversary reads the Era export.
///
/// `client_ui_map_table`: these clients and Mists, whose map list is its own export.
fn emit_client_map_tables() {
    println!("cargo:rustc-check-cfg=cfg(client_map_tables, client_ui_map_table)");
    let enabled = |feature: &str| {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        std::env::var_os(variable).is_some()
    };
    let all_tables = ["CLIENT_WOWFOREVER", "CLIENT_ERA", "CLIENT_ANNIVERSARY"].map(enabled);
    if all_tables.contains(&true) {
        println!("cargo:rustc-cfg=client_map_tables");
    }
    if all_tables.contains(&true) || enabled("CLIENT_MISTS") {
        println!("cargo:rustc-cfg=client_ui_map_table");
    }
}

/// Every client except Era and Anniversary publishes the recipe queries of
/// `C_TradeSkillUI`; those two have only the four functions of 1.15.9.
fn emit_trade_skill_ui_api() {
    println!("cargo:rustc-check-cfg=cfg(trade_skill_ui_api)");
    let vanilla = ["CLIENT_ERA", "CLIENT_ANNIVERSARY"].map(|feature| {
        let variable = format!("CARGO_FEATURE_{feature}");
        println!("cargo:rerun-if-env-changed={variable}");
        std::env::var_os(variable).is_some()
    });
    if !vanilla.contains(&true) {
        println!("cargo:rustc-cfg=trade_skill_ui_api");
    }
}

/// Clients that declare `C_Spell.GetSpellDisplayCount`, `GetSpellChargeDuration` and
/// `GetSpellCooldownDuration`: Retail and PTR from 12.0.5, Forever, Mists, Era and Anniversary.
fn emit_spell_display_api() {
    println!("cargo:rustc-check-cfg=cfg(spell_display_api)");
    let features = [
        "RETAIL_12_0_5",
        "CLIENT_WOWFOREVER",
        "CLIENT_MISTS",
        "CLIENT_ERA",
        "CLIENT_ANNIVERSARY",
    ];
    let variables = features.map(|feature| format!("CARGO_FEATURE_{feature}"));
    for variable in &variables {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    if variables
        .iter()
        .any(|name| std::env::var_os(name).is_some())
    {
        println!("cargo:rustc-cfg=spell_display_api");
    }
}
