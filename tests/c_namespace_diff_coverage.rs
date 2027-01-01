use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(not(classic_client_api))]
fn diff_c_namespaces_path(file_name: &str) -> PathBuf {
    PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
        .join("docs")
        .join("wow-client-diff")
        .join(file_name)
}

#[cfg(not(classic_client_api))]
fn read_diff_namespaces(file_name: &str) -> BTreeSet<String> {
    fs::read_to_string(diff_c_namespaces_path(file_name))
        .unwrap_or_else(|_| panic!("failed to read {file_name}"))
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[cfg(not(classic_client_api))]
#[cfg(feature = "optional-tests")]
#[test]
fn diff_c_namespaces_missing_file_excludes_seeded_namespace_stubs() {
    let missing = read_diff_namespaces("diff_c_namespaces_missing.txt");
    let expected_absent = [
        "C_AccountServices",
        "C_ArrowCalloutManager",
        "C_EncounterEvents",
        "C_PrototypeDialog",
        "C_Reincarnation",
        "C_TableUtil",
        "C_TradeSkillUI",
        "C_Tutorial",
    ];

    for namespace in expected_absent {
        assert!(
            !missing.contains(namespace),
            "{namespace} should not remain in diff_c_namespaces_missing.txt"
        );
    }
}

#[cfg(not(classic_client_api))]
#[cfg(feature = "optional-tests")]
#[test]
fn diff_c_namespaces_extra_file_excludes_documented_blizzard_namespaces() {
    let extra = read_diff_namespaces("diff_c_namespaces_extra.txt");
    let expected_absent = [
        "C_CinematicList",
        "C_CombatLogSecure",
        "C_Console",
        "C_GMTicketInfo",
        "C_Guild",
        "C_Login",
        "C_MacOptions",
        "C_PingSecure",
        "C_PrivateAuras",
        "C_UnitAurasPrivate",
        "C_Who",
    ];

    for namespace in expected_absent {
        assert!(
            !extra.contains(namespace),
            "{namespace} should not remain in diff_c_namespaces_extra.txt"
        );
    }
}

#[test]
// C_TableUtil is documented only by Era, Mists and Anniversary, and the pinned
// GMTicketInfoDocumentation declares events only, so neither has a function to
// require here (APIs are published per generated docs).
fn seeded_missing_c_namespace_tables_exist_with_representative_methods() {
    let env = env();
    // The older clients have no C_PrototypeDialog and no C_Tutorial.
    env.exec(&format!("LATER_NAMESPACES = {}", cfg!(modern_retail_api)))
        .unwrap();
    let result: String = env
        .eval(
            r#"
            local expectations = {
                { "C_AccountServices", "SaveAccountData" },
                { "C_ArrowCalloutManager", "AcknowledgeCallout" },
                { "C_EncounterEvents", "GetEventList" },
                { "C_Reincarnation", "StartReincarnation" },
                { "C_TradeSkillUI", "GetTradeSkillTexture" },
            }
            if LATER_NAMESPACES then
                table.insert(expectations, { "C_PrototypeDialog", "SelectOption" })
                table.insert(expectations, { "C_Tutorial", "ReturnToTutorialArea" })
            end

            for _, expectation in ipairs(expectations) do
                local namespace = _G[expectation[1]]
                if type(namespace) ~= "table" then
                    return expectation[1] .. ":missing_namespace"
                end
                if type(namespace[expectation[2]]) ~= "function" then
                    return expectation[1] .. ":missing_method:" .. expectation[2]
                end
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "seeded namespace tables should exist with representative methods"
    );
}

#[test]
// No profile's generated docs or UI declare C_Console, C_Guild, C_PrivateAuras
// or C_Who; the documented forms are ConsoleGetAllCommands, IsInGuild and
// C_FriendList.SendWho, so those namespaces have no method to require here.
fn documented_extra_c_namespace_tables_exist_with_representative_methods() {
    let env = env();
    // No file of the 3.3.5 client names C_MacOptions.
    let source = EXTRA_NAMESPACE_PROBE
        .replace(
            "SECURE_PUBLICATION",
            &cfg!(all(feature = "profile-retail", feature = "retail-12-1-5")).to_string(),
        )
        .replace(
            "LATER_NAMESPACES",
            &cfg!(not(classic_client_api)).to_string(),
        )
        // VERIFIED on Retail, PTR and Forever (clean room answer 311, C).
        .replace(
            "PRIVATE_AURAS_ARE_SECURE",
            &cfg!(not(feature = "client-wrath")).to_string(),
        )
        .replace("COMBAT_LOG_IS_SECURE", &cfg!(modern_retail_api).to_string())
        .replace(
            "MAC_OPTIONS",
            &cfg!(not(feature = "client-wrath")).to_string(),
        );
    let result: String = env.eval(&source).unwrap();
    assert_eq!(
        result, "ok",
        "documented Blizzard namespaces should exist with representative methods"
    );
    #[cfg(not(classic_client_api))]
    assert_ping_secure_publication(&env);
}

const EXTRA_NAMESPACE_PROBE: &str = r#"
            local expectations = {
                { "C_CombatLogSecure", "GetEntryCount", true },
                { "C_Login", "GetState" },
            }
            -- 3.3.5 has no private auras.
            if PRIVATE_AURAS_ARE_SECURE then
                table.insert(expectations, { "C_UnitAurasPrivate", "GetAllPrivateAuras" })
            end
            if LATER_NAMESPACES then
                table.insert(expectations, { "C_CinematicList", "GetUICinematicList" })
            end
            if MAC_OPTIONS then
                table.insert(expectations, { "C_MacOptions", "GetGameBundleName" })
            elseif C_MacOptions ~= nil then
                return "C_MacOptions:unexpected_namespace"
            end

            for _, expectation in ipairs(expectations) do
                local secureOnly = expectation[3] and SECURE_PUBLICATION
                if expectation[1] == "C_CombatLogSecure" then secureOnly = COMBAT_LOG_IS_SECURE end
                if expectation[1] == "C_UnitAurasPrivate" then secureOnly = true end
                local root = secureOnly and __secureenv or _G
                local namespace = root[expectation[1]]
                if secureOnly and _G[expectation[1]] and type(_G[expectation[1]][expectation[2]]) == "function" then
                    return expectation[1] .. ":unexpected_ordinary_method"
                end
                if type(namespace) ~= "table" then
                    return expectation[1] .. ":missing_namespace"
                end
                if type(namespace[expectation[2]]) ~= "function" then
                    return expectation[1] .. ":missing_method:" .. expectation[2]
                end
            end

            return "ok"
            "#;

#[cfg(not(classic_client_api))]
fn assert_ping_secure_publication(env: &WowLuaEnv) {
    // Retail 12.1.5, PTR and WoW Forever expose this namespace only in the secure environment.
    // See docs/specs/ping-secure-publication.md and PingManagerSecureDocumentation.lua:3-6.
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let secure = ACTIVE.uses_retail_model() && cfg!(feature = "retail-12-1-5")
        || ACTIVE == ClientProfile::WowForever;
    let ping: String = env
        .eval(if secure {
            "return type(__secureenv.C_PingSecure and __secureenv.C_PingSecure.CreateFrame)"
        } else {
            "return type(C_PingSecure and C_PingSecure.CreateFrame)"
        })
        .unwrap();
    assert_eq!(ping, "function", "C_PingSecure.CreateFrame");
}
