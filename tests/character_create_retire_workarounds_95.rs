#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-95: on Retail/Forever the race lookups and
//! model-alpha pair are Rust functions in `c_character_creation`, not
//! temporary Lua closures. See
//! docs/specs/character-create-retire-workarounds-95.md. PTR compiles the
//! same Rust lookups over its own 12.1.7 ChrRaces rows.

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
    assert(race.enabled == true and type(race.disabledReason) == "number",
        "enabled rows publish the Q35 default disabledReason")
    assert(race.isAlliedRace == false)
    assert(race.startingLevel == nil, "startingLevel must stay absent (UNKNOWN, base parity)")
    assert(type(race.racialAbilities) == "table" and race.alternateFormRaceData == nil)
    assert(race.hasHeritageArmor == false, "roster rows keep the base-supplied heritage value")
    local first, second = C_CharacterCreation.GetAvailableRaces(), C_CharacterCreation.GetAvailableRaces()
    assert(first ~= second and first[1] ~= second[1])
"#;

#[cfg(not(feature = "client-wowforever"))]
const ROSTER_LUA: &str = r#"
    local race = C_CharacterCreation.GetRaceDataByID(1)
    local found = {}
    for _, row in ipairs(C_CharacterCreation.GetAvailableRaces()) do found[row.raceID] = row end
    assert(found[27].isAlliedRace and not found[52].isNeutralRace and not found[52].isAlliedRace,
        "Q35 FINAL: 52 mask3 -> not neutral; bit19 clear -> not allied")
    assert(type(found[1].disabledReason) == "number"
        and found[1].disabledReason == race.disabledReason
        and found[52].disabledReason == race.disabledReason,
        "available-list rows publish the same disabledReason as the ID lookup")
    assert(found[27].uiDisplayOrder == 1, "allied row publishes the pinned order column")
    assert(found[10].uiDisplayOrder == 9)
    assert(found[27].hasHeritageArmor == false, "roster allied row keeps the base-supplied heritage value")
    local ids = {}
    for index, row in ipairs(C_CharacterCreation.GetAvailableRaces()) do
        ids[index] = row.raceID
        assert(row.createScreenIconAtlas, "no icon for race " .. row.raceID)
    end
    ids = table.concat(ids, ",")
    assert(ids == "1,2,3,4,5,6,7,8,9,10,11,22,24,27,28,29,30,31,32,34,35,36,37,52,70,84,85,86,91", ids)
    -- Races with one name and a row for each faction.
    for _, pair in ipairs({ { 52, 70, "Dracthyr" }, { 85, 84, "Earthen" }, { 86, 91, "Haranir" } }) do
        local alliance, horde, name = found[pair[1]], found[pair[2]], pair[3]
        assert(alliance.name == name and horde.name == name)
        assert(alliance.factionInternalName == "Alliance" and horde.factionInternalName == "Horde")
        assert(not alliance.isNeutralRace and not horde.isNeutralRace)
    end
    assert(found[84].isAlliedRace and found[91].isAlliedRace and not found[70].isAlliedRace)
"#;

/// The `ChrRaces` rows whose flags have no bit of 0x1000201; each has an icon.
#[cfg(feature = "client-wowforever")]
const ROSTER_LUA: &str = r#"
    local ids = {}
    for index, row in ipairs(C_CharacterCreation.GetAvailableRaces()) do
        ids[index] = row.raceID
        assert(row.createScreenIconAtlas, "no icon for race " .. row.raceID)
        assert(row.disabledReason == C_CharacterCreation.GetRaceDataByID(row.raceID).disabledReason)
    end
    assert(table.concat(ids, ",") == "1,2,3,4,5,6,7,8,95,96", table.concat(ids, ","))
"#;

// VERIFIED (pinned ChrRaces UiDisplayOrder, Q13a): non-zero column wins,
// else int8(raceID). Retail: 1->0 col ->1, 10->9, 84->3. Forever:
// 1->1, 2->5, 5->6, 10->9, 84->3, 95->0 col ->95.
// VERIFIED (pinned FactionID->FactionTemplate mask->FactionGroup, Q14):
// mask3=(Alliance,Alliance), mask5=(Horde,Horde), mask1=("",Player).
// Forever races with FactionID 0 have no template row -> two empty
// strings (Q36; push count UNKNOWN).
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
    -- Q35 FINAL computed fields + Q26 miss arities.
    assert(api.GetRaceDataByID(1).disabledReason == 8, "Q35 Retail default reason 8")
    assert(api.GetRaceDataByID(24).isNeutralRace == true, "Retail 24 mask1 -> neutral")
    assert(api.GetRaceDataByID(52).isNeutralRace == false and api.GetRaceDataByID(52).factionInternalName == "Alliance")
    assert(api.GetRaceDataByID(27).isAlliedRace == true and api.GetRaceDataByID(1).isAlliedRace == false)
    assert(select("#", api.GetRaceDataByID(999999)) == 1 and api.GetRaceDataByID(999999) == nil)
    assert(select("#", api.GetNameForRace(999999)) == 0, "Q26: GetNameForRace miss -> zero values")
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
    -- Q36 template miss: two initial empty strings (push count UNKNOWN).
    local e1, e2 = pair(10) assert(e1 == "" and e2 == "")
    e1, e2 = pair(24) assert(e1 == "" and e2 == "")
    assert(select("#", api.GetFactionForRace(999999)) == 0)
    -- Q35 FINAL computed fields + Q26 miss arities. Race 52 mask3 ->
    -- non-neutral Alliance (bit19 clear). Race 11 FactionID 0 -> the
    -- Q36 empty-strings pair (runtime FactionID UNKNOWN; see spec).
    assert(api.GetRaceDataByID(1).disabledReason == 9, "Q35 Forever default reason 9")
    assert(api.GetRaceDataByID(52).isNeutralRace == false and api.GetRaceDataByID(52).isAlliedRace == false
        and api.GetRaceDataByID(52).factionInternalName == "Alliance")
    assert(api.GetRaceDataByID(27).isAlliedRace == true and api.GetRaceDataByID(1).isAlliedRace == false)
    assert(api.GetRaceDataByID(11).factionInternalName == "" and api.GetRaceDataByID(11).factionName == ""
        and api.GetRaceDataByID(11).isNeutralRace == false,
        "Forever 11: FactionID 0 -> Q36 empty-strings pair, neutral false")
    assert(select("#", api.GetRaceDataByID(999999)) == 1 and api.GetRaceDataByID(999999) == nil)
    assert(select("#", api.GetNameForRace(999999)) == 0, "Q26: GetNameForRace miss -> zero values")
"##;

fn assert_race_rows(env: &WowLuaEnv) {
    env.exec(RACE_ROWS_LUA)
        .expect("race rows should publish modelled fields");
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    env.exec(ORDER_CASES_LUA)
        .expect("uiDisplayOrder must match the pinned ChrRaces column");
    env.exec(ROSTER_LUA)
        .expect("the list has the offered races");
}

/// Full-catalog lookups (blocker 1): `GetRaceDataByID`, `GetNameForRace`
/// and `GetFactionForRace` resolve races of the whole catalog. `ROSTER_LUA`
/// checks which of them the player can select. Arguments are (raceID, name,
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
        assert(race.enabled == true and type(race.disabledReason) == "number",
            "catalog rows: enabled=true with the Q35 default disabledReason")
        assert(type(race.isAlliedRace) == "boolean" and type(race.isNeutralRace) == "boolean",
            "catalog rows publish the computed allied/neutral map (Q35 FINAL)")
        local rname, rfile = api.GetNameForRace({race_id})
        assert(rname == "{name}" and rfile == "{file_name}",
            "GetNameForRace must use the full catalog")
        local _, finternal = api.GetFactionForRace({race_id})
        assert(finternal ~= nil and select("#", api.GetFactionForRace({race_id})) == 2,
            "GetFactionForRace must resolve catalog races from pinned data (Q14)")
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
        assert(select("#", api.GetNameForRace(999999)) == 0,
            "Q26: GetNameForRace miss -> zero values")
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
        -- "oRc" is unique on both exports; "Human" matches IDs 1 and 23
        -- (UNKNOWN native winner, not asserted).
        assert(api.GetRaceIDFromName("oRc") == 2 and api.GetRaceIDFromName("SCOURGE") == 5)
        assert(select("#", api.GetRaceIDFromName("NoSuchRace")) == 1 and api.GetRaceIDFromName("NoSuchRace") == 0,
            "Q26: GetRaceIDFromName miss -> one numeric 0")
        assert(api.GetClassIDFromName("PALADIN") == 2 and api.GetClassIDFromName("mage") == 8)
        assert(select("#", api.GetClassIDFromName("NoSuchClass")) == 1 and api.GetClassIDFromName("NoSuchClass") == 0)
        assert(select("#", api.FinalizeReincarnation()) == 0)
        -- Only the kiosk file of PTR and Forever calls it.
        assert((api.SetCharacterTemplateSetID ~= nil) == {})
        assert(not api.SetCharacterTemplateSetID or select("#", api.SetCharacterTemplateSetID(257)) == 0)
        assert(api.GetCurrentRaceMode == nil, "no client registers it")
        assert(api.GetModelAlpha() == 0.5)
        api.SetModelAlpha(2.5) assert(api.GetModelAlpha() == 0)
        api.SetModelAlpha(0 / 0) assert(api.GetModelAlpha() == 0)
    "##,
        cfg!(feature = "client-wowforever")
    ))
    .expect("Glue-only lookups should be Rust-backed on Glue screens");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_glue_lookups_absent_in_game(env: &WowLuaEnv) {
    env.exec(
        r#"
        local api = C_CharacterCreation
        for _, name in ipairs({"GetRaceIDFromName", "GetModelAlpha", "GetClassIDFromName",
            "FinalizeReincarnation", "SetCharacterTemplateSetID"}) do
            assert(api[name] == nil, name .. " must be absent again in Game")
        end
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

/// Value-level catalog assertions (review): actual derived values,
/// not field presence. Retail 84 Earthen: bit19 allied, mask 5
/// Horde; Forever 95 Skyborne: bit19 clear, mask 3 Alliance.
#[cfg(feature = "client-retail")]
fn assert_catalog_84_values(env: &WowLuaEnv) {
    env.exec(
        r#"
        local race = C_CharacterCreation.GetRaceDataByID(84)
        assert(race.isAlliedRace == true and race.isNeutralRace == false)
        assert(race.factionName == "Horde" and race.factionInternalName == "Horde")
        assert(race.uiDisplayOrder == 3 and race.disabledReason == 8)
        "#,
    )
    .expect("Retail catalog race 84 must publish derived values");
}

/// Forever 95: bit19 clear (not allied), mask 3 Alliance.
#[cfg(feature = "client-wowforever")]
fn assert_catalog_95_values(env: &WowLuaEnv) {
    env.exec(
        r#"
        local race = C_CharacterCreation.GetRaceDataByID(95)
        assert(race.isAlliedRace == false and race.isNeutralRace == false)
        assert(race.factionName == "Alliance" and race.factionInternalName == "Alliance")
        assert(race.uiDisplayOrder == 95 and race.disabledReason == 9)
        "#,
    )
    .expect("Forever catalog race 95 must publish derived values");
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_catalog_race_84_resolves_with_its_derived_values() {
    let env = env();
    assert_catalog_race(&env, 84, "Earthen", "EarthenDwarf");
    assert_catalog_84_values(&env);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_catalog_race_95_resolves_with_its_derived_values() {
    let env = env();
    assert_catalog_race(&env, 95, "High Order Skyborne", "Skyborne");
    assert_catalog_95_values(&env);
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

// VERIFIED (vendor cache): SelectOtherRaceAvailable() reads the FIRST
// GetFactionForRace return and selects the DEFAULT race of the CURRENT
// faction: "Alliance" -> HUMAN_RACE_ID, "Horde" -> ORC_RACE_ID. It is
// not a faction toggler. SetCharacterRace only calls SetSelectedRace
// when the frame's selectedRaceID differs, so each leg starts from a
// NON-default race of that faction and expects the default:
// Dwarf (3, Alliance) -> Human (1); Troll (8, Horde) -> Orc (2).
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

// VERIFIED (vendor cache, both profiles): the normal evoker-warning
// opener is StaticPopup_Show('EVOKER_NEW_PLAYER_WARNING'); its first
// button's OnAccept calls SelectOtherRaceAvailable()
// (GlueDialogDefs.lua EVOKER_NEW_PLAYER_WARNING.OnAccept). The dialog
// button click goes through the real GlueDialog button script
// (StaticPopup_OnClick(dialog, 1)). After the click, SetCharacterRace
// has already refreshed the race buttons, so the Human button must be
// checked and the Dwarf button unchecked BEFORE any manual refresh.
const EVOKER_POPUP_OPENER_LUA: &str = r##"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    local function activeButton(faction, raceID)
        local template = "CharacterCreate" .. faction .. "ButtonTemplate"
        for button in frame.buttonPool:EnumerateActiveByTemplate(template) do
            if button.raceData ~= nil and button.raceData.raceID == raceID then
                return button
            end
        end
        return nil
    end
    C_CharacterCreation.SetSelectedRace(3)
    frame:UpdateState()
    assert(C_CharacterCreation.GetSelectedRace() == 3)
    assert(activeButton("Alliance", 3):GetChecked(), "Dwarf starts checked")
    local dialog = StaticPopup_Show("EVOKER_NEW_PLAYER_WARNING")
    assert(dialog ~= nil and dialog.which == "EVOKER_NEW_PLAYER_WARNING",
        "EVOKER_NEW_PLAYER_WARNING dialog must show through the normal opener")
    dialog.Container.Button1:Click()
    assert(C_CharacterCreation.GetSelectedRace() == 1,
        "popup button1 OnAccept must run SelectOtherRaceAvailable (current faction default)")
    local human = activeButton("Alliance", 1)
    local dwarf = activeButton("Alliance", 3)
    assert(human ~= nil and dwarf ~= nil, "Human and Dwarf buttons must stay active")
    assert(human:GetChecked() and not dwarf:GetChecked(),
        "active buttons must already show the switch before any manual refresh")
"##;

// VERIFIED (vendor cache): step 1 of CharacterUpgradeFlow is the
// heritage-armor character-select step (AutoAdvance, Next=false,
// Popup inherited from CharacterSelectBlockBase:ShouldShowPopup()
// == false) per CharacterServicesCharacterSelector.lua:75-77,83-121:
// there is no 'next' button; clicking an eligible character calls
// SaveResultInfo, then CharacterServicesMaster_Update, which
// auto-advances past the step without showing the warning.
// Eligibility runs through the real
// IsBoostFlowValidForCharacter predicate (level < flowData.level);
// the seeded roster is below level 71, so the test boosts to 71. The
// click is contained with pcall: step-2 spec setup downstream reads
// basic-info fields the headless account model does not carry
// (genderID), and step-1 advancement completes before that setup.
// No CharacterServicesMasterNextButton_OnClick /
// CharacterServicesMaster_Advance call is made; the frame's bound
// OnClick (CharacterServicesOnClick) is dispatched directly.
// The pcall success flag is checked: only the known downstream
// genderID arithmetic failure in step-2 setup is contained, and
// only after step-1 advancement is verified; any other error fails.
// CharacterUpgradeFlow:OnAdvance reads the advancing character's
// faction group via C_CharacterServices.GetFactionGroupByIndex,
// which the headless simulator leaves nil; the documented upstream
// value is supplied here only so the real handler can run.
const HERITAGE_STEP_ADVANCES_LUA: &str = r##"
    local master = CharacterServicesMaster
    assert(CharacterServicesMasterNextButton_OnClick ~= nil,
        "hidden Next handler exists in vendor code (classified disabled, never called)")
    if C_CharacterServices.GetFactionGroupByIndex == nil then
        C_CharacterServices.GetFactionGroupByIndex = function() return "Alliance" end
    end
    local block = CharacterUpgradeFlow.Steps[1]
    assert(block.Popup == "BOOST_ALLIED_RACE_HERITAGE_ARMOR_WARNING",
        "step 1 must be the heritage-armor popup step")
    assert(block.AutoAdvance == true and block.Next == false,
        "step 1 auto-advances with no next button")
    assert(block:ShouldShowPopup() == false,
        "heritage step inherits the disabled ShouldShowPopup")
    CharacterUpgradeFlow:SetTarget({ boostType = 1, level = 71, icon = "", flowTitle = "" })
    CharacterServicesMaster_SetFlow(master, CharacterUpgradeFlow)
    local selector = CharacterServicesCharacterSelector
    assert(selector ~= nil, "character selector mixin must load")
    local chosen
    CharacterSelectListUtil.ForEachCharacterDo(function(frame)
        chosen = chosen or frame
    end)
    assert(chosen ~= nil, "a real character frame must be populated for the click")
    selector:ProcessCharacterFromBlock(chosen)
    local bound = chosen:GetScript("OnClick")
    assert(bound ~= nil, "selector must bind the character OnClick script")
    local before = CharacterUpgradeFlow.step
    local ok, clickErr = pcall(bound, chosen)
    assert(block.charid ~= nil, "SaveResultInfo must record the clicked character")
    assert(CharacterUpgradeFlow.step > before,
        "eligible-character click must auto-advance past step 1 (step=" ..
        tostring(CharacterUpgradeFlow.step) .. " before=" .. tostring(before) ..
        ", click ok=" .. tostring(ok) .. " error=" .. tostring(clickErr) .. ")")
    assert(ok or tostring(clickErr):find("genderID", 1, true) ~= nil,
        "only the known downstream genderID failure may be contained, got: " ..
        tostring(clickErr))
    local shown = StaticPopup_Visible("BOOST_ALLIED_RACE_HERITAGE_ARMOR_WARNING")
    assert(not shown, "heritage warning must not show on the disabled path")
"##;

/// Every icon name comes from `ChrRacesCreateScreenIcon` by race and sex.
#[test]
fn race_rows_carry_the_create_screen_icon_of_the_selected_sex() {
    env()
        .exec(
            r#"
        local api = C_CharacterCreation
        local function icon(raceID) return api.GetRaceDataByID(raceID).createScreenIconAtlas end
        api.SetSelectedSex(0)
        assert(icon(1) == "raceicon128-human-male", icon(1))
        assert(icon(5) == "raceicon128-undead-male", icon(5))
        api.SetSelectedSex(1)
        assert(icon(1) == "raceicon128-human-female", icon(1))
        assert(api.GetAvailableRaces()[2].createScreenIconAtlas == "raceicon128-orc-female")
        "#,
        )
        .expect("race rows carry the icon of the race and sex");
}

#[test]
fn every_offered_race_can_be_selected() {
    env()
        .exec(
            r#"
        local api = C_CharacterCreation
        for _, race in ipairs(api.GetAvailableRaces()) do
            api.SetSelectedRace(race.raceID)
            assert(api.GetSelectedRace() == race.raceID, "not selected: " .. race.raceID)
        end
        api.SetSelectedRace(2)
        api.SetSelectedRace(12)
        assert(api.GetSelectedRace() == 1, "a race that is not offered selects the first one")
        "#,
        )
        .expect("each race of the list can be selected");
}

/// A race row for both sexes (3), here outside the selectable list.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn an_icon_row_for_both_sexes_serves_each_sex() {
    env()
        .exec(
            r#"
        local api = C_CharacterCreation
        for sex = 0, 1 do
            api.SetSelectedSex(sex)
            assert(api.GetRaceDataByID(71).createScreenIconAtlas == "dragonriding-barbershop-icon-drake")
        end
        "#,
        )
        .expect("an icon row for both sexes serves each sex");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_race_icons_follow_the_sd_setting() {
    env()
        .exec(
            r#"
        local api = C_CharacterCreation
        api.SetSelectedSex(0)
        C_GameRules.SetSDHDToggleValue(true, Enum.SdToggleUsageLocationUI.OptionsMenu)
        assert(api.GetRaceDataByID(1).createScreenIconAtlas == "raceicon-sd-human-male")
        C_GameRules.SetSDHDToggleValue(false, Enum.SdToggleUsageLocationUI.OptionsMenu)
        assert(api.GetRaceDataByID(1).createScreenIconAtlas == "raceicon128-human-male")
        assert(api.GetRaceDataByID(10).createScreenIconAtlas == nil, "no icon row, no name")
        "#,
        )
        .expect("the SD setting selects the second icon column");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const RACE_BUTTON_ICON_LUA: &str = r#"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    for button in frame.buttonPool:EnumerateActiveByTemplate("CharacterCreateAllianceButtonTemplate") do
        if button.raceData and button.raceData.raceID == 3 then
            local atlas = button:GetNormalTexture():GetAtlas()
            assert(atlas == button.raceData.createScreenIconAtlas and atlas:find("^raceicon128%-dwarf%-"), atlas)
            return
        end
    end
    error("no Dwarf button")
"#;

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
    env.exec(RACE_BUTTON_ICON_LUA)
        .expect("the stock race button draws the icon of its race");
    #[cfg(feature = "client-retail")]
    env.exec(RETAIL_SET_RACE_LUA)
        .expect("original Retail SetRace should display the Rust race row");
    #[cfg(feature = "client-wowforever")]
    env.exec(FOREVER_SET_RACE_LUA)
        .expect("original Forever Camelot SetRace should store the Rust race row");
    env.exec(SELECT_OTHER_RACE_LUA)
        .expect("SelectOtherRaceAvailable must switch the selected race visibly");
    env.exec(EVOKER_POPUP_OPENER_LUA)
        .expect("EVOKER popup opener button1 must switch the active buttons");
    env.exec(HERITAGE_STEP_ADVANCES_LUA)
        .expect("heritage step must advance through the bound character click");
}

#[cfg(feature = "client-wowforever")]
const FOREVER_UI_CLICKS_LUA: &str = r##"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    local function findButton(raceID)
        for _, faction in ipairs({ "Alliance", "Horde" }) do
            local template = "CharacterCreate" .. faction .. "ButtonTemplate"
            for button in frame.buttonPool:EnumerateActiveByTemplate(template) do
                if button.raceData ~= nil and button.raceData.raceID == raceID then
                    return button, faction
                end
            end
        end
        return nil, nil
    end
    for raceID, faction in pairs({ [95] = "Alliance", [96] = "Horde" }) do
        local button, side = findButton(raceID)
        assert(button and side == faction and button.faction == faction, "one button on the race's side")
        button:Click()
        assert(frame.selectedRaceID == raceID and frame.selectedFaction == faction)
        -- The click acquires the pool buttons again.
        assert(findButton(raceID):GetChecked(), "checked after the click refresh")
    end
    assert(findButton(52) == nil and findButton(11) == nil, "races that Forever does not offer")
"##;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_race_button_clicks_match_derived_factions() {
    let env = load_character_create();
    env.exec(FOREVER_UI_CLICKS_LUA)
        .expect("real Forever race/class button clicks must match derived fields");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_race_publication_has_names_and_factions() {
    let env = env();
    env.exec(
        r#"
        local api = C_CharacterCreation
        local human = api.GetRaceDataByID(1)
        assert(human.name == "Human" and human.fileName == "Human", human.name)
        assert(human.factionInternalName == "Alliance", tostring(human.factionInternalName))
        assert(api.GetRaceDataByID(2).name == "Orc")
        assert(api.GetNameForRace(1) == "Human")
        local _, faction = api.GetFactionForRace(2)
        assert(faction == "Horde", tostring(faction))
        -- PTR model-alpha registration stays UNKNOWN; base Lua noop only.
        assert(type(api.SetModelAlpha) == "function" and api.GetModelAlpha == nil)
        "#,
    )
    .expect("PTR race lookups should publish PTR names and factions");
}
