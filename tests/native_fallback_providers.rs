use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Lua environment should initialize")
}

#[test]
fn tutorials_enabled_reads_supplied_cvar_values() {
    let env = env();
    let values: (bool, bool) = env
        .eval(
            r#"
            C_CVar.SetCVar("showTutorials", "0")
            local disabled = GetTutorialsEnabled()
            C_CVar.SetCVar("showTutorials", "1")
            return disabled, GetTutorialsEnabled()
            "#,
        )
        .expect("tutorial setting should follow the CVar");

    assert_eq!(values, (false, true));
}

#[test]
fn account_type_queries_follow_two_supplied_records() {
    let env = env();
    let values: (bool, bool, bool, bool, bool, bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            A_Admin.SetAccountType({accountType=4, restricted=false, expansionTrial=true,
                expansionTrialExpiry=10000, restrictedLevel=20, restrictedMoney=0})
            local veteran, trial, restricted = IsVeteranTrialAccount(), IsTrialAccount(),
                IsRestrictedAccount()
            local expansion = IsExpansionTrial()
            local infoEnabled, remaining = GetExpansionTrialInfo()
            A_Admin.SetAccountType({accountType=5, restricted=true, expansionTrial=false,
                expansionTrialExpiry=0, restrictedLevel=10, restrictedMoney=500})
            local disabledInfo = not select(1, GetExpansionTrialInfo())
            return veteran, trial, restricted, expansion, infoEnabled and remaining > 0,
                IsVeteranTrialAccount(), IsTrialAccount(), IsRestrictedAccount(),
                IsExpansionTrial(), disabledInfo
            "#,
        )
        .expect("account queries should follow supplied account records");

    assert_eq!(values, (true, false, false, true, true, false, true, true, false, true));
}

#[test]
fn raid_difficulty_queries_follow_two_supplied_instances() {
    let env = env();
    let values: (i32, i32, i32, i32) = env
        .eval(
            r#"
            A_Admin.SetInstanceInfo("Vault One", "raid", 14, 20)
            local first = GetRaidDifficultyID()
            local legacy = GetLegacyRaidDifficultyID()
            A_Admin.SetInstanceInfo("Vault Two", "raid", 16, 20)
            return first, legacy, GetRaidDifficultyID(), GetLegacyRaidDifficultyID()
            "#,
        )
        .expect("difficulty queries should follow supplied instances");

    // The classic clients read only the selection, which an instance does not change:
    // `docs/specs/classic-difficulty.md`.
    let expected = if cfg!(feature = "client-mists") {
        (4, 0, 4, 0)
    } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        (0, 0, 0, 0)
    } else {
        (14, 3, 16, 3)
    };
    assert_eq!(values, expected);
}

#[test]
fn player_language_queries_follow_two_supplied_races() {
    let env = env();
    let values: (String, i32, i32, bool, String, i32, i32, String, i32, i32) = env
        .eval(
            r#"
            A_Admin.SetPlayerRace(0)
            local humanName, humanID = GetDefaultLanguage()
            local humanCount = GetNumLanguages()
            local humanIndexedName, humanIndexedID = GetLanguageByIndex(1)
            local humanSecond = GetLanguageByIndex(2) == nil
            A_Admin.SetPlayerRace(2)
            local dwarfName, dwarfID = GetDefaultLanguage()
            local alternativeName, alternativeID = GetAlternativeDefaultLanguage()
            local dwarfCount = GetNumLanguages()
            local indexedName, indexedID = GetLanguageByIndex(2)
            return humanName, humanID, humanCount, humanSecond,
                dwarfName, dwarfID, dwarfCount, alternativeName, alternativeID, indexedID
            "#,
        )
        .expect("language queries should follow supplied races");

    assert_eq!(values, ("Common".to_string(), 7, 1, true, "Common".to_string(), 7, 2,
        "Dwarvish".to_string(), 6, 6));
}

/// `docs/specs/player-languages.md` states the client tables of these values.
#[cfg(modern_retail_api)]
#[test]
fn player_languages_follow_the_client_tables() {
    let observed: String = env()
        .eval(
            r#"
            local rows = {}
            for _, race in ipairs({ 4, 7, 8, 9, 10, 13, 14 }) do
                A_Admin.SetPlayerRace(race)
                local name, id = GetDefaultLanguage()
                local otherName, otherID = GetAlternativeDefaultLanguage()
                local row = id .. " " .. name
                if otherID then
                    row = row .. "," .. otherID .. " " .. otherName
                end
                table.insert(rows, row)
            end
            return table.concat(rows, "|")
            "#,
        )
        .expect("language queries should follow the supplied races");

    let expected = if cfg!(feature = "client-wowforever") {
        "1 Orcish,33 Gutterspeak|1 Orcish,14 Troll|1 Orcish|7 Common|7 Common|7 Common|7 Common"
    } else {
        "1 Orcish,33 Forsaken|1 Orcish,14 Zandali|1 Orcish,10 Thalassian|7 Common,35 Draenei|\
         7 Common|7 Common,11 Draconic|7 Common,9 Titan"
    };
    assert_eq!(observed, expected);
}
