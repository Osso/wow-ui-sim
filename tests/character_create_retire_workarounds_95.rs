#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-95: on Retail/Forever the five race lookups are Rust
//! functions in `c_character_creation`, not temporary Lua closures. See
//! docs/specs/character-create-retire-workarounds-95.md. PTR keeps the
//! temporary Lua publication unchanged (preservation selector).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

const IS_LUA_CLOSURE: &str = r#"
    local function isLuaClosure(value)
        return type(value) == "function"
            and debug.getinfo(value, "S").source == "=(string)"
    end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn race_lookups_are_rust_backed_on_model_profiles() {
    let env = env();
    env.exec(&format!(
        r#"
        {IS_LUA_CLOSURE}
        local api = C_CharacterCreation
        for _, name in ipairs({{"GetAvailableRaces", "GetRaceDataByID",
            "GetFactionForRace", "GetNameForRace", "GetRaceIDFromName"}}) do
            assert(type(api[name]) == "function", name .. " must be published")
            assert(not isLuaClosure(api[name]), name .. " must not be a Lua closure")
        end
        local race = api.GetRaceDataByID(1)
        assert(race.raceID == 1 and race.fileName == "Human")
        assert(race.factionInternalName == "Alliance" and race.enabled == true)
        assert(race.isNeutralRace == false and race.isAlliedRace == false)
        assert(type(race.racialAbilities) == "table")
        local listed = api.GetAvailableRaces()
        assert(#listed >= 20)
        local found = {{}}
        for _, row in ipairs(listed) do found[row.raceID] = row end
        assert(found[1] ~= nil and found[24].isNeutralRace == true)
        assert(found[27].isAlliedRace == true)
        assert(api.GetFactionForRace(2) == "Horde")
        assert(api.GetRaceIDFromName("Human") == 1)
        assert(api.GetRaceIDFromName("Scourge") == 5)
        assert(api.GetRaceDataByID(999999) == nil)
        local first, second = api.GetAvailableRaces(), api.GetAvailableRaces()
        assert(first ~= second and first[1] ~= second[1])
        "#
    ))
    .expect("race lookups should be Rust-backed with modelled rows");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_consumers_read_rust_race_rows() {
    let env = env();
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::CharacterCreate);
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be synced");
    for (name, toc_path) in
        wow_ui_sim::loader::discover_blizzard_addons_for_screen(&ui, wow_ui_sim::screen::ScreenKind::CharacterCreate)
    {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }
    env.apply_post_load_workarounds();
    env.exec(
        r#"
        local frame = CharacterCreateFrame.RaceAndClassFrame
        frame:UpdateState()
        assert(frame.selectedRaceData.raceID == C_CharacterCreation.GetSelectedRace())
        assert(frame.selectedRaceData.factionInternalName ~= nil)
        SelectOtherRaceAvailable()
        assert(C_CharacterCreation.GetSelectedRace() == 1
            or C_CharacterCreation.GetSelectedRace() == 2)
        local popup = CharacterSelectBlockBase.GetPopupText
        assert(type(popup) == "function")
        local race = C_CharacterCreation.GetRaceDataByID(
            C_CharacterCreation.GetRaceIDFromName("BloodElf"))
        assert(race.raceID == 10 and race.factionInternalName == "Horde")
        "#,
    )
    .expect("original consumers should read Rust race rows after full startup");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_race_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        local api = C_CharacterCreation
        -- Base PTR publication: the temporary Lua fallback stays in place.
        assert(type(api.GetAvailableRaces) == "function")
        assert(type(api.GetRaceDataByID) == "function")
        assert(type(api.GetFactionForRace) == "function")
        assert(api.GetRaceDataByID(1) ~= nil)
        "#,
    )
    .expect("PTR base race publication should be preserved");
}
