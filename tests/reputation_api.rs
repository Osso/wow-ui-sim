//! Tests for `C_Reputation`: the list members exist on Retail, PTR and Forever only.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_out_of_range_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionDataByIndex(9999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_faction_by_id_unknown() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionDataByID(999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_selected_faction_returns_zero() {
    let env = env();
    let sel: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(sel, 0);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_expand_header_restores_children() {
    let env = env();
    env.exec("C_Reputation.ExpandAllFactionHeaders()").unwrap();
    let full: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    env.exec("C_Reputation.CollapseFactionHeader(1)").unwrap();
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    let restored: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert_eq!(full, restored);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_collapse_all_shows_only_headers() {
    let env = env();
    env.exec("C_Reputation.ExpandAllFactionHeaders()").unwrap();
    env.exec("C_Reputation.CollapseAllFactionHeaders()")
        .unwrap();
    let count: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    let headers: i32 = env
        .eval(
            "local h = 0; \
             for i = 1, C_Reputation.GetNumFactions() do \
                 if C_Reputation.GetFactionDataByIndex(i).isHeader then h = h + 1 end \
             end; \
             return h",
        )
        .unwrap();
    assert_eq!(count, headers);
}

#[test]
fn test_max_reputation_reaction_constant() {
    let env = env();
    let val: i32 = env.eval("return MAX_REPUTATION_REACTION").unwrap();
    assert_eq!(val, 8);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_reputation_sort_type_persists() {
    let env = env();
    let initial: i32 = env
        .eval("return C_Reputation.GetReputationSortType()")
        .unwrap();
    assert_eq!(initial, 0, "default sort type should be None (0)");

    env.exec("C_Reputation.SetReputationSortType(1)").unwrap();
    let after: i32 = env
        .eval("return C_Reputation.GetReputationSortType()")
        .unwrap();
    assert_eq!(after, 1, "sort type should persist as Account (1)");

    env.exec("C_Reputation.SetReputationSortType(2)").unwrap();
    let character: i32 = env
        .eval("return C_Reputation.GetReputationSortType()")
        .unwrap();
    assert_eq!(character, 2, "sort type should persist as Character (2)");
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_legacy_reputations_shown_persists() {
    let env = env();
    let initial: bool = env
        .eval("return C_Reputation.AreLegacyReputationsShown()")
        .unwrap();
    assert!(initial, "legacy reps should be shown by default");

    env.exec("C_Reputation.SetLegacyReputationsShown(false)")
        .unwrap();
    let after: bool = env
        .eval("return C_Reputation.AreLegacyReputationsShown()")
        .unwrap();
    assert!(!after, "legacy reps shown should persist as false");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_account_wide_reputation_for_classic_faction() {
    let env = env();
    let is_account_wide: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(72)")
        .unwrap();
    assert!(
        !is_account_wide,
        "Stormwind (72) should be character-only, not account-wide"
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_account_wide_reputation_unknown_faction() {
    let env = env();
    let is_account_wide: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(999999)")
        .unwrap();
    assert!(!is_account_wide);
}

// `Enum.ReputationSortType` is absent from the Classic documentation.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_reputation_sort_type_enum_values() {
    let env = env();
    let none: i32 = env.eval("return Enum.ReputationSortType.None").unwrap();
    let account: i32 = env.eval("return Enum.ReputationSortType.Account").unwrap();
    let character: i32 = env
        .eval("return Enum.ReputationSortType.Character")
        .unwrap();
    assert_eq!(none, 0);
    assert_eq!(account, 1);
    assert_eq!(character, 2);
}
