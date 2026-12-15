#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-95: on Retail/Forever the race lookups and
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
    assert(race.startingLevel == nil, "startingLevel must stay absent (UNKNOWN, base parity)")
    assert(type(race.racialAbilities) == "table" and race.alternateFormRaceData == nil)
    assert(race.hasHeritageArmor == false, "roster rows keep the base-supplied heritage value")
    local found = {}
    for _, row in ipairs(C_CharacterCreation.GetAvailableRaces()) do found[row.raceID] = row end
    assert(found[24].isNeutralRace and found[27].isAlliedRace)
    assert(found[27].uiDisplayOrder == 1, "allied row publishes the pinned order column")
    assert(found[10].uiDisplayOrder == 9)
    assert(found[27].hasHeritageArmor == false, "roster allied row keeps the base-supplied heritage value")
    assert(#C_CharacterCreation.GetAvailableRaces() == 24, "selectable list stays the 24-row roster")
    local first, second = C_CharacterCreation.GetAvailableRaces(), C_CharacterCreation.GetAvailableRaces()
    assert(first ~= second and first[1] ~= second[1])
"#;

// VERIFIED (pinned ChrRaces UiDisplayOrder, Q13a): non-zero column wins,
// else int8(raceID). Retail: 1->0 col ->1, 10->9, 84->3. Forever:
// 1->1, 2->5, 5->6, 10->9, 84->3, 95->0 col ->95.
// VERIFIED (pinned FactionID->FactionTemplate mask->FactionGroup, Q14):
// mask3=(Alliance,Alliance), mask5=(Horde,Horde), mask1=("",Player).
// Forever races with FactionID 0 have no template row -> zero values.
#[cfg(feature = "client-retail")]
const ORDER_CASES_LUA: &str = r##"
    local api = C_CharacterCreation
    assert(api.GetRaceDataByID(1).uiDisplayOrder == 1)
    assert(api.GetRaceDataByID(10).uiDisplayOrder == 9)
    assert(api.GetRaceDataByID(84).uiDisplayOrder == 3)
    local function pair(id) return api.GetFactionForRace(id) end
    local n, t = pair(1) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(2) assert(n == "Horde" and t == "Horde")
    n, t = pair(24) assert(n == "" and t == "Player" and select("#", pair(24)) == 2)
    assert(api.GetRaceDataByID(24).factionInternalName == "Player")
    n, t = pair(52) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(84) assert(n == "Horde" and t == "Horde")
    n, t = pair(85) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(95) assert(n == "Alliance" and t == "Alliance")
    assert(select("#", api.GetFactionForRace(999999)) == 0)
"##;

#[cfg(feature = "client-wowforever")]
const ORDER_CASES_LUA: &str = r##"
    local api = C_CharacterCreation
    assert(api.GetRaceDataByID(1).uiDisplayOrder == 1)
    assert(api.GetRaceDataByID(2).uiDisplayOrder == 5)
    assert(api.GetRaceDataByID(5).uiDisplayOrder == 6)
    assert(api.GetRaceDataByID(10).uiDisplayOrder == 9)
    assert(api.GetRaceDataByID(84).uiDisplayOrder == 3)
    assert(api.GetRaceDataByID(95).uiDisplayOrder == 95)
    local function pair(id) return api.GetFactionForRace(id) end
    local n, t = pair(1) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(2) assert(n == "Horde" and t == "Horde")
    n, t = pair(52) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(84) assert(n == "Horde" and t == "Horde")
    n, t = pair(85) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(95) assert(n == "Alliance" and t == "Alliance")
    n, t = pair(96) assert(n == "Horde" and t == "Horde")
    assert(select("#", api.GetFactionForRace(10)) == 0,
        "missing FactionTemplate row must return zero values")
    assert(select("#", api.GetFactionForRace(24)) == 0)
    assert(select("#", api.GetFactionForRace(999999)) == 0)
"##;

fn assert_race_rows(env: &WowLuaEnv) {
    env.exec(RACE_ROWS_LUA)
        .expect("race rows should publish modelled fields");
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    env.exec(ORDER_CASES_LUA)
        .expect("uiDisplayOrder must match the pinned ChrRaces column");
}

/// Full-catalog lookups (blocker 1): `GetRaceDataByID`, `GetNameForRace`
/// and `GetFactionForRace` resolve catalog races outside the selectable
/// roster, matching base a05aed0517. Arguments are (raceID, name,
/// fileName) from the profile JSON catalog (VERIFIED exports).
fn assert_catalog_race(env: &WowLuaEnv, race_id: i64, name: &str, file_name: &str) {
    env.exec(&format!(
        r##"
        local api = C_CharacterCreation
        local race = api.GetRaceDataByID({race_id})
        assert(race ~= nil and race.raceID == {race_id}, "catalog race row must resolve")
        assert(race.name == "{name}" and race.fileName == "{file_name}")
        assert(type(race.racialAbilities) == "table")
        assert(race.hasHeritageArmor == false,
            "catalog rows publish the verified offline hasHeritageArmor=false (Q15: empty server availability)")
        assert(type(race.uiDisplayOrder) == "number")
        local rname, rfile = api.GetNameForRace({race_id})
        assert(rname == "{name}" and rfile == "{file_name}",
            "GetNameForRace must use the full catalog")
        local _, finternal = api.GetFactionForRace({race_id})
        assert(finternal ~= nil and select("#", api.GetFactionForRace({race_id})) == 2,
            "GetFactionForRace must resolve catalog races from pinned data (Q14)")
        local available = false
        for _, row in ipairs(api.GetAvailableRaces()) do
            if row.raceID == {race_id} then available = true end
        end
        assert(not available, "catalog race must stay out of the selectable list")
        "##
    ))
    .expect("full-catalog race lookups should resolve");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_game_race_surface(env: &WowLuaEnv) {
    env.exec(&format!(
        r##"
        {IS_LUA_CLOSURE}
        local api = C_CharacterCreation
        -- Game surface: the four unconditional lookups plus SetModelAlpha
        -- are Rust functions. GetRaceIDFromName and GetModelAlpha are
        -- Glue-only (VERIFIED Retail CSV) and absent in Game until the
        -- screen switches to Glue below.
        for _, name in ipairs({{"GetAvailableRaces", "GetRaceDataByID",
            "GetFactionForRace", "GetNameForRace", "SetModelAlpha"}}) do
            assert(type(api[name]) == "function" and not isLuaClosure(api[name]), name)
        end
        assert(api.GetRaceIDFromName == nil and api.GetModelAlpha == nil,
            "Glue-only lookups must be absent in Game")
        local _, finternal = api.GetFactionForRace(2)
        assert(finternal == "Horde" and select("#", api.GetFactionForRace(2)) == 2)
        assert(select("#", api.GetFactionForRace(999999)) == 0)
        local rname, rfile = api.GetNameForRace(5)
        assert(rname == "Undead" and rfile == "Scourge")
        assert(select("#", api.GetRaceDataByID(999999)) == 1
            and api.GetRaceDataByID(999999) == nil)
        assert(select("#", api.SetModelAlpha(0.5)) == 0)
    "##
    ))
    .expect("race lookups should be Rust-backed with modelled rows");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_glue_race_surface(env: &WowLuaEnv) {
    env.exec(&format!(
        r##"
        {IS_LUA_CLOSURE}
        local api = C_CharacterCreation
        for _, name in ipairs({{"GetRaceIDFromName", "GetModelAlpha"}}) do
            assert(type(api[name]) == "function" and not isLuaClosure(api[name]), name)
        end
        assert(api.GetRaceIDFromName("human") == 1 and api.GetRaceIDFromName("SCOURGE") == 5)
        assert(api.GetRaceIDFromName("NoSuchRace") == 0)
        assert(api.GetModelAlpha() == 0.5)
        api.SetModelAlpha(2.5) assert(api.GetModelAlpha() == 0)
        api.SetModelAlpha(0 / 0) assert(api.GetModelAlpha() == 0)
    "##
    ))
    .expect("Glue-only lookups should be Rust-backed on Glue screens");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_glue_lookups_absent_in_game(env: &WowLuaEnv) {
    env.exec(
        r#"
        local api = C_CharacterCreation
        assert(api.GetRaceIDFromName == nil and api.GetModelAlpha == nil,
            "Glue-only lookups must be absent again in Game")
        "#,
    )
    .expect("Glue-only lookups should be absent after returning to Game");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn race_lookups_are_rust_backed_on_model_profiles() {
    let env = env();
    assert_race_rows(&env);
    assert_game_race_surface(&env);
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::CharacterCreate);
    assert_glue_race_surface(&env);
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Game);
    assert_glue_lookups_absent_in_game(&env);
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_catalog_race_84_resolves_outside_selectable_list() {
    let env = env();
    assert_catalog_race(&env, 84, "Earthen", "EarthenDwarf");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_catalog_race_95_resolves_outside_selectable_list() {
    let env = env();
    assert_catalog_race(&env, 95, "High Order Skyborne", "Skyborne");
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
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

#[cfg(feature = "client-retail")]
const RETAIL_SET_RACE_LUA: &str = r#"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    local button
    for candidate in frame.buttonPool:EnumerateActiveByTemplate("CharacterCreateAllianceButtonTemplate") do
        if candidate.raceData ~= nil and candidate.raceData.raceID == 3 then
            button = candidate
            break
        end
    end
    assert(button ~= nil, "original Retail race button for Dwarf must exist")
    assert(debug.getinfo(button.SetRace, "S").source:find("Blizzard_CharacterCreate.lua", 1, true),
        "SetRace must be the original Retail mixin")
    local race = C_CharacterCreation.GetRaceDataByID(3)
    assert(race ~= nil and race.raceID == 3)
    button:SetRace(race, C_CharacterCreation.GetSelectedRace(), "Alliance", 1)
    assert(button.raceData.raceID == 3)
    assert(button.RaceName.Text:GetText() == race.name,
        "Retail SetRace must display the Rust race name")
    assert(button.RaceName.Text:GetText() == "Dwarf")
"#;

#[cfg(feature = "client-wowforever")]
const FOREVER_SET_RACE_LUA: &str = r#"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    local button
    for candidate in frame.buttonPool:EnumerateActiveByTemplate("CharacterCreateAllianceButtonTemplate") do
        if candidate.raceData ~= nil and candidate.raceData.raceID == 3 then
            button = candidate
            break
        end
    end
    assert(button ~= nil, "original Forever race button for Dwarf must exist")
    assert(debug.getinfo(button.SetRace, "S").source:find("Blizzard_CharacterCreate.lua", 1, true),
        "SetRace must be the original Camelot mixin")
    local race = C_CharacterCreation.GetRaceDataByID(3)
    assert(race ~= nil and race.raceID == 3)
    local selected = C_CharacterCreation.GetSelectedRace()
    button:SetRace(race, selected, "Alliance", 1)
    assert(button.raceData.raceID == 3)
    assert(button:GetChecked() == (selected == 3))
"#;

// VERIFIED (vendor cache, both profiles): the heritage-armor popup
// opener is disabled. `CharacterSelectBlockBase:ShouldShowPopup()`
// returns false (body commented out) and both CharacterSelect callers
// gate GetPopupText behind it, so no reachable original action calls
// GetPopupText. This check documents the disabled path; it does not
// claim opener coverage.
const DISABLED_POPUP_PATH_LUA: &str = r#"
    local block = { charid = 1 }
    setmetatable(block, { __index = CharacterSelectBlockBase })
    assert(block:ShouldShowPopup() == false,
        "heritage popup opener must stay disabled (ShouldShowPopup false)")
"#;

// VERIFIED (vendor cache): SelectOtherRaceAvailable() reads the FIRST
// GetFactionForRace return and selects the DEFAULT race of the CURRENT
// faction: "Alliance" -> SetCharacterRace(HUMAN=1), "Horde" ->
// SetCharacterRace(ORC=2); it is not a faction toggler. SetCharacterRace
// only calls SetSelectedRace when the frame's selectedRaceID differs,
// so each leg starts from a NON-default race of that faction and expects
// the default: Dwarf (3, Alliance) -> Human (1); Troll (8, Horde) ->
// Orc (2). A no-op faction lookup cannot produce either switch
// (probe-verified 95c). Upstream 95b asserted selected==1-or-2 after the
// call, which the initial Human default (state.rs:1393) satisfied
// without any switch.
const SELECT_OTHER_RACE_LUA: &str = r##"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    C_CharacterCreation.SetSelectedRace(3)
    frame:UpdateState()
    assert(C_CharacterCreation.GetSelectedRace() == 3)
    assert(frame.selectedRaceData.raceID == 3)
    SelectOtherRaceAvailable()
    assert(C_CharacterCreation.GetSelectedRace() == 1,
        "non-default Alliance race must switch to Human via SelectOtherRaceAvailable")
    frame:UpdateState()
    assert(frame.selectedRaceData.raceID == 1,
        "UpdateState must republish the switched Human race row")
    C_CharacterCreation.SetSelectedRace(8)
    frame:UpdateState()
    assert(C_CharacterCreation.GetSelectedRace() == 8)
    assert(frame.selectedRaceData.raceID == 8)
    SelectOtherRaceAvailable()
    assert(C_CharacterCreation.GetSelectedRace() == 2,
        "non-default Horde race must switch to Orc via SelectOtherRaceAvailable")
    frame:UpdateState()
    assert(frame.selectedRaceData.raceID == 2)
"##;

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
        "#,
    )
    .expect("original consumers should read Rust race rows after full startup");
    #[cfg(feature = "client-retail")]
    env.exec(RETAIL_SET_RACE_LUA)
        .expect("original Retail SetRace should display the Rust race row");
    #[cfg(feature = "client-wowforever")]
    env.exec(FOREVER_SET_RACE_LUA)
        .expect("original Forever Camelot SetRace should store the Rust race row");
    env.exec(SELECT_OTHER_RACE_LUA)
        .expect("SelectOtherRaceAvailable must switch the selected race visibly");
    env.exec(DISABLED_POPUP_PATH_LUA)
        .expect("heritage popup path must stay disabled");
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
