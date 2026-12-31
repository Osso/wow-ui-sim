//! Small globals that every client but Wrath has: sound entries, name declension, survey cases
//! (docs/specs/small-client-globals.md).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_sound_kit_of_the_simulator_has_one_entry() {
    check(
        r##"
        assert(GetSoundEntryCount(850) == 1 and GetSoundEntryCount("850") == 1)
        assert(GetSoundEntryCount(850.9) == 1)
        assert(GetSoundEntryCount(4000000) == 0 and GetSoundEntryCount(-1) == 0)
        local ok, message = pcall(GetSoundEntryCount)
        assert(not ok and message:find("Usage: GetSoundEntryCount(soundKitID)", 1, true), message)
        "##,
    );
}

#[test]
fn a_name_has_no_declined_forms_outside_the_russian_client() {
    check(
        r##"
        assert(select("#", DeclineName("Birch", 2, 1)) == 0)
        assert(select("#", DeclineName("Birch", nil, "0")) == 0)
        assert(GetNumDeclensionSets("Birch", 2) == 0 and GetNumDeclensionSets(12) == 0)
        for _, call in ipairs({
            function() DeclineName(nil, 2, 1) end,
            function() DeclineName("Birch", 2) end,
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find("Usage: local (declinedNames)* = DeclineName(name", 1, true), message)
        end
        local ok, message = pcall(GetNumDeclensionSets, {})
        assert(not ok and message:find("Usage: local numDeclensionSets = GetNumDeclensionSets(name", 1, true), message)
        "##,
    );
}

#[test]
fn a_survey_case_is_confirmed_by_its_place_in_the_list() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        AcknowledgeSurvey(0)
        A_Admin.SetSurveyCases(7001, 7002)
        assert(select("#", AcknowledgeSurvey("1")) == 0)
        AcknowledgeSurvey(0.9)
        AcknowledgeSurvey(2)
        AcknowledgeSurvey(-1)
        local ok, message = pcall(AcknowledgeSurvey, {})
        assert(not ok and message:find("Usage: AcknowledgeSurvey(caseIndex)", 1, true), message)
        "##,
    )
    .unwrap();
    assert_eq!(env.state().borrow().survey_cases.acknowledged, [7002, 7001]);
}
