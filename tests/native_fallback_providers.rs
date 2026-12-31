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

/// An account without a supplied record is a full account. No stock 3.3.5 file uses these
/// functions, so Wrath does not have them.
#[test]
fn account_type_queries_describe_a_full_account_by_default() {
    let probe = if cfg!(feature = "client-wrath") {
        r#"
        for _, name in ipairs({"IsTrialAccount", "IsVeteranTrialAccount", "IsRestrictedAccount",
            "IsExpansionTrial", "GetExpansionTrialInfo", "GetRestrictedAccountData",
            "UnitTrialXP", "UnitTrialBankedLevels", "GameLimitedMode_IsBankedXPActive",
            "GameLimitedMode_GetLevelLimit"}) do
            assert(rawget(_G, name) == nil, name)
        end
        "#
    } else {
        r#"
        assert(IsTrialAccount() == false, "trial")
        assert(IsVeteranTrialAccount() == false, "veteran trial")
        assert(IsRestrictedAccount() == false, "restricted")
        assert(IsExpansionTrial() == false, "expansion trial")
        local active, remaining = GetExpansionTrialInfo()
        assert(active == false and remaining == nil, "expansion trial info")
        "#
    };
    env().exec(probe).unwrap();
}

#[cfg(not(feature = "client-wrath"))]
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

    assert_eq!(
        values,
        (
            true, false, false, true, true, false, true, true, false, true
        )
    );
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
    // `docs/specs/difficulty-selection.md`.
    let expected = if cfg!(feature = "client-mists") {
        (4, 0, 4, 0)
    } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        (0, 0, 0, 0)
    } else {
        (14, 3, 16, 3)
    };
    assert_eq!(values, expected);
}

/// Per race: the default language, then the known languages in the order of their indices.
const LANGUAGES_BY_RACE: &str = r#"
    local function languages_of(race)
        A_Admin.SetPlayerRace(race)
        local known = {}
        for index = 1, GetNumLanguages() do
            local name, id = GetLanguageByIndex(index)
            table.insert(known, id .. " " .. name)
        end
        local name, id = GetDefaultLanguage()
        return id .. " " .. name .. ": " .. table.concat(known, ",")
    end
"#;

fn languages_of_races(env: &WowLuaEnv, races: std::ops::RangeInclusive<i32>) -> Vec<String> {
    races
        .map(|race| {
            env.eval(&format!("{LANGUAGES_BY_RACE} return languages_of({race})"))
                .expect("language queries should follow the supplied race")
        })
        .collect()
}

/// `docs/specs/player-languages.md` states the client tables of these values.
#[test]
fn player_languages_follow_the_race_of_the_player() {
    let new_names = cfg!(any(feature = "client-mists", feature = "retail-12-1-5"));
    let (undead, troll) = if new_names {
        (
            "1 Orcish: 1 Orcish,33 Forsaken",
            "1 Orcish: 1 Orcish,14 Zandali",
        )
    } else {
        (
            "1 Orcish: 1 Orcish,33 Gutterspeak",
            "1 Orcish: 1 Orcish,14 Troll",
        )
    };
    assert_eq!(
        languages_of_races(&env(), 0..=7),
        [
            "7 Common: 7 Common",
            "1 Orcish: 1 Orcish",
            "7 Common: 6 Dwarvish,7 Common",
            "7 Common: 2 Darnassian,7 Common",
            undead,
            "1 Orcish: 1 Orcish,3 Taurahe",
            "7 Common: 7 Common,13 Gnomish",
            troll,
        ]
    );
}

/// The default of a Forever Goblin is not in its own list; the neutral Pandaren knows no language.
#[cfg(feature = "client-wowforever")]
#[test]
fn player_languages_of_the_later_races() {
    assert_eq!(
        languages_of_races(&env(), 8..=14),
        [
            "1 Orcish: 1 Orcish",
            "7 Common: 7 Common",
            "7 Common: 7 Common",
            "7 Common: 1 Orcish",
            "42 Pandaren: ",
            "7 Common: 7 Common",
            "7 Common: 7 Common",
        ]
    );
}

#[cfg(any(feature = "client-mists", feature = "retail-12-1-5"))]
#[test]
fn player_languages_of_the_later_races() {
    assert_eq!(
        languages_of_races(&env(), 8..=12),
        [
            "1 Orcish: 1 Orcish,10 Thalassian",
            "7 Common: 7 Common,35 Draenei",
            "7 Common: 7 Common",
            "1 Orcish: 1 Orcish,40 Goblin",
            "42 Pandaren: 42 Pandaren",
        ]
    );
    #[cfg(feature = "retail-12-1-5")]
    assert_eq!(
        languages_of_races(&env(), 13..=14),
        [
            "7 Common: 7 Common,11 Draconic",
            "7 Common: 7 Common,9 Titan"
        ]
    );
}

#[test]
fn player_language_queries_read_their_arguments_as_the_client_does() {
    env()
        .exec(
            r##"
            A_Admin.SetPlayerRace(7)
            for _, argument in ipairs({ "target", "nobody", {}, false }) do
                assert(select(2, GetDefaultLanguage(argument)) == 1)
            end
            assert(select("#", GetDefaultLanguage(nil)) == 2)

            assert(select(2, GetLanguageByIndex(2.9)) == 14, "a fraction is cut")
            for _, index in ipairs({ 0, -1, 3 }) do
                assert(select("#", GetLanguageByIndex(index)) == 0, "no values at " .. index)
            end
            for _, call in ipairs({
                function() GetLanguageByIndex() end,
                function() GetLanguageByIndex("first") end,
                function() GetLanguageByIndex({}) end,
            }) do
                local ok, message = pcall(call)
                assert(not ok and message:find("Usage: GetLanguageByIndex(index)", 1, true), message)
            end
            "##,
        )
        .expect("language queries should follow clean-room answer 280");
}

/// The 3.3.5 client registers no `GetAlternativeDefaultLanguage`.
#[test]
fn alternative_default_language_is_the_default_language() {
    let observed: String = env()
        .eval(
            r#"
            if not GetAlternativeDefaultLanguage then return "absent" end
            A_Admin.SetPlayerRace(7)
            local name, id = GetAlternativeDefaultLanguage("target")
            return id .. " " .. name
            "#,
        )
        .unwrap();
    let expected = if cfg!(feature = "client-wrath") {
        "absent"
    } else {
        "1 Orcish"
    };
    assert_eq!(observed, expected);
}
