//! Tests for reputation: factions, expand/collapse, selection.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// The Mists rows are not account-wide, so the row tests supply the rows that they
/// read. Era and Anniversary have no namespace list: tests/classic_reputation_pane.rs.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
fn env_with_rows() -> WowLuaEnv {
    let env = env();
    env.exec(
        r#"
        __wow_reputation_state.factions = {
            { factionID = 0, name = "The War Within", isHeader = true, isCollapsed = false },
            { factionID = 2590, name = "Council of Dornogal", reaction = 6, isChild = true,
              isAccountWide = true, isLegacy = false },
            { factionID = 0, name = "Classic", isHeader = true, isCollapsed = false },
            { factionID = 72, name = "Stormwind", reaction = 8, isChild = true,
              isAccountWide = false, isLegacy = true },
            { factionID = 47, name = "Ironforge", reaction = 8, isChild = true,
              isAccountWide = false, isLegacy = true },
        }
        __wow_reputation_state.watchedFactionID = 2590
        "#,
    )
    .expect("supply faction rows");
    env
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_get_num_factions_positive() {
    let env = env_with_rows();
    let count: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert!(count > 0);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_first_faction_is_header() {
    let env = env_with_rows();
    let is_header: bool = env
        .eval("return C_Reputation.GetFactionDataByIndex(1).isHeader")
        .unwrap();
    assert!(is_header);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_second_faction_is_child() {
    let env = env_with_rows();
    let (name, is_child): (String, bool) = env
        .eval(
            "local d = C_Reputation.GetFactionDataByIndex(2); \
             return d.name, d.isChild",
        )
        .unwrap();
    assert_eq!(name, "Council of Dornogal");
    assert!(is_child);
}

#[cfg(not(vanilla_client_api))]
#[test]
fn test_out_of_range_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionDataByIndex(9999) == nil")
        .unwrap();
    assert!(is_nil);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_faction_by_id() {
    let env = env_with_rows();
    let name: String = env
        .eval("return C_Reputation.GetFactionDataByID(72).name")
        .unwrap();
    assert_eq!(name, "Stormwind");
}

#[cfg(not(vanilla_client_api))]
#[test]
fn test_faction_by_id_unknown() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionDataByID(999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(not(vanilla_client_api))]
#[test]
fn test_selected_faction_returns_zero() {
    let env = env();
    let sel: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(sel, 0);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_watched_faction_data() {
    let env = env_with_rows();
    let has_name: bool = env
        .eval("local d = C_Reputation.GetWatchedFactionData(); return d ~= nil and d.name ~= nil")
        .unwrap();
    assert!(has_name);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_collapse_header_hides_children() {
    let env = env_with_rows();
    env.exec("C_Reputation.ExpandAllFactionHeaders()").unwrap();
    let before: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    env.exec("C_Reputation.CollapseFactionHeader(1)").unwrap();
    let after: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert!(after < before, "after={after} should be < before={before}");
}

#[cfg(not(vanilla_client_api))]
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

#[cfg(not(vanilla_client_api))]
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

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_expand_all_shows_more_than_headers() {
    let env = env_with_rows();
    env.exec("C_Reputation.CollapseAllFactionHeaders()")
        .unwrap();
    env.exec("C_Reputation.ExpandAllFactionHeaders()").unwrap();
    let count: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert!(count > 4, "should have headers + children: {count}");
}

#[test]
fn test_max_reputation_reaction_constant() {
    let env = env();
    let val: i32 = env.eval("return MAX_REPUTATION_REACTION").unwrap();
    assert_eq!(val, 8);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_standing_text_via_gettext() {
    let env = env_with_rows();
    let text: String = env
        .eval(
            "local d = C_Reputation.GetFactionDataByIndex(2); \
             local gender = UnitSex('player'); \
             return GetText('FACTION_STANDING_LABEL' .. d.reaction, gender)",
        )
        .unwrap();
    assert!(!text.is_empty(), "standing text should not be empty");
    assert!(
        [
            "Hated",
            "Hostile",
            "Unfriendly",
            "Neutral",
            "Friendly",
            "Honored",
            "Revered",
            "Exalted"
        ]
        .contains(&text.as_str()),
        "unexpected standing text: {text}"
    );
}

#[cfg(not(vanilla_client_api))]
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

#[cfg(not(vanilla_client_api))]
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

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_account_wide_reputation_for_tww_major_faction() {
    let env = env_with_rows();
    let is_account_wide: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(2590)")
        .unwrap();
    assert!(
        is_account_wide,
        "Council of Dornogal (2590) should be account-wide"
    );
}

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

#[test]
fn test_account_wide_reputation_unknown_faction() {
    let env = env();
    let is_account_wide: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(999999)")
        .unwrap();
    assert!(!is_account_wide);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_faction_data_exposes_is_account_wide() {
    let env = env_with_rows();
    let is_account_wide: bool = env
        .eval(
            "local d = C_Reputation.GetFactionDataByID(2590); \
             return d.isAccountWide",
        )
        .unwrap();
    assert!(is_account_wide);

    let not_account_wide: bool = env
        .eval(
            "local d = C_Reputation.GetFactionDataByID(72); \
             return d.isAccountWide",
        )
        .unwrap();
    assert!(!not_account_wide);
}

// Retail/Forever rows come from explicit host state that starts empty
// (8fd3fd2819, reputation_model::active); tests/reputation_host_consumer.rs
// covers them. These cases supply their own rows (env_with_rows).
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_legacy_marker_on_classic_factions() {
    let env = env_with_rows();
    let stormwind_legacy: bool = env
        .eval("return C_Reputation.GetFactionDataByID(72).isLegacy")
        .unwrap();
    assert!(stormwind_legacy, "Stormwind should be marked legacy");

    let dornogal_legacy: bool = env
        .eval("return C_Reputation.GetFactionDataByID(2590).isLegacy")
        .unwrap();
    assert!(
        !dornogal_legacy,
        "Council of Dornogal should not be marked legacy"
    );
}

#[cfg(not(vanilla_client_api))]
fn classic_toggle_snapshot(env: &WowLuaEnv) -> String {
    env.eval(
        "local d = C_Reputation.GetFactionDataByIndex(2)\n\
         return tostring(d and d.factionID) .. ':' .. tostring(d and d.atWarWith)",
    )
    .expect("read seeded faction row 2")
}

// Classic profiles keep the seeded toggle as a silent no-op (master
// behaviour). The modern writer mutation in reputation_state.rs is
// gated to retail-native semantics only; publication here must equal
// master on Mists, Wrath, Era and Anniversary.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_classic_toggle_faction_at_war_leaves_faction_unchanged() {
    let env = env_with_rows();
    let before = classic_toggle_snapshot(&env);
    env.exec("C_Reputation.ToggleFactionAtWar(2)")
        .expect("toggle");
    assert_eq!(
        classic_toggle_snapshot(&env),
        before,
        "classic ToggleFactionAtWar(2) must leave the seeded faction unchanged"
    );
}

// Classic profiles keep master behaviour for SetSelectedFaction:
// the seeded setter stores the raw index without a visibility check,
// so an oversize index reads back unchanged. The modern sentinel-0
// behaviour is Retail/Forever/PTR only (reputation_state.rs).
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[cfg(not(vanilla_client_api))]
#[test]
fn test_classic_selected_faction_oversize_index_reads_back() {
    let env = env();
    env.exec("C_Reputation.SetSelectedFaction(9999)").unwrap();
    let selected: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(selected, 9999, "classic oversize selection must read back");
}

// Classic profiles keep master behaviour for GetWatchedFactionData:
// an unwatched ID falls back to the first visible row instead of nil.
// The nil-on-unwatch behaviour is Retail/Forever/PTR only. Era and
// Anniversary seed no rows, so the same master fallback yields nil
// there; this selector needs the seeded fixture (Mists, Wrath).
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_classic_unwatched_faction_data_falls_back_to_first_row() {
    let env = env();
    env.exec("C_Reputation.SetWatchedFactionByID(0)").unwrap();
    let is_nil: bool = env
        .eval("return C_Reputation.GetWatchedFactionData() == nil")
        .unwrap();
    assert!(!is_nil, "classic unwatch must fabricate the first row");
    let first_name: String = env
        .eval("return C_Reputation.GetFactionDataByIndex(1).name")
        .unwrap();
    let watched_name: String = env
        .eval("return C_Reputation.GetWatchedFactionData().name")
        .unwrap();
    assert_eq!(watched_name, first_name);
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
