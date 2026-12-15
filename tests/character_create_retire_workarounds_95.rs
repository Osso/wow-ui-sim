#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-95: on Retail/Forever the five race lookups and
//! model-alpha pair are Rust functions in `c_character_creation`, not
//! temporary Lua closures. See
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

const RACE_ROWS_LUA: &str = r#"
    local race = C_CharacterCreation.GetRaceDataByID(1)
    assert(race.raceID == 1 and race.fileName == "Human" and race.enabled == true)
    assert(race.factionInternalName == "Alliance" and not race.isNeutralRace)
    assert(type(race.racialAbilities) == "table" and race.alternateFormRaceData == nil)
    local found = {}
    for _, row in ipairs(C_CharacterCreation.GetAvailableRaces()) do found[row.raceID] = row end
    assert(found[24].isNeutralRace and found[27].isAlliedRace)
    local first, second = C_CharacterCreation.GetAvailableRaces(), C_CharacterCreation.GetAvailableRaces()
    assert(first ~= second and first[1] ~= second[1])
"#;

fn assert_race_rows(env: &WowLuaEnv) {
    env.exec(RACE_ROWS_LUA)
        .expect("race rows should publish modelled fields");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn race_lookups_are_rust_backed_on_model_profiles() {
    let env = env();
    assert_race_rows(&env);
    env.exec(&format!(
        r##"
        {IS_LUA_CLOSURE}
        local api = C_CharacterCreation
        for _, name in ipairs({{"GetAvailableRaces", "GetRaceDataByID",
            "GetFactionForRace", "GetNameForRace", "GetRaceIDFromName",
            "SetModelAlpha", "GetModelAlpha"}}) do
            assert(type(api[name]) == "function" and not isLuaClosure(api[name]), name)
        end
        local _, finternal = api.GetFactionForRace(2)
        assert(finternal == "Horde" and select("#", api.GetFactionForRace(2)) == 2)
        assert(select("#", api.GetFactionForRace(999999)) == 0)
        local rname, rfile = api.GetNameForRace(5)
        assert(rname == "Undead" and rfile == "Scourge")
        assert(api.GetRaceIDFromName("human") == 1 and api.GetRaceIDFromName("SCOURGE") == 5)
        assert(api.GetRaceIDFromName("NoSuchRace") == 0)
        assert(api.GetRaceDataByID(999999) == nil)
        assert(select("#", api.SetModelAlpha(0.5)) == 0 and api.GetModelAlpha() == 0.5)
        api.SetModelAlpha(2.5) assert(api.GetModelAlpha() == 0)
        api.SetModelAlpha(0 / 0) assert(api.GetModelAlpha() == 0)
    "##
    ))
    .expect("race lookups should be Rust-backed with modelled rows");
}

fn load_character_create() -> WowLuaEnv {
    let env = env();
    let screen = wow_ui_sim::screen::ScreenKind::CharacterCreate;
    env.set_screen_mode(screen);
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be synced");
    for (name, toc_path) in wow_ui_sim::loader::discover_blizzard_addons_for_screen(&ui, screen) {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }
    env.apply_post_load_workarounds();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_consumers_read_rust_race_rows() {
    let env = load_character_create();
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
        -- PTR model-alpha registration stays UNKNOWN; base Lua noop only.
        assert(type(api.SetModelAlpha) == "function" and api.GetModelAlpha == nil)
        "#,
    )
    .expect("PTR base race publication should be preserved");
}
