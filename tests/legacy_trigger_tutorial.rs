use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn trigger_tutorial_publication_matches_pinned_legacy_consumers() {
    let env = WowLuaEnv::new().expect("environment");
    let published: bool = env
        .eval("return type(rawget(_G, 'TriggerTutorial')) == 'function'")
        .expect("raw publication query");
    // Forever: Camelot/MainMenuBarBagButtons.lua:137 calls TriggerTutorial(50);
    // 8b25ba6a21 (R88fh) publishes the recorder there.
    let has_consumer = matches!(
        ACTIVE,
        ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::Wrath
    );
    // Retail and PTR (12.1.5 model) publish `_G.TriggerTutorial` (VERIFIED R88y row, e93399f5e3).
    let retail_published = cfg!(feature = "retail-12-1-5");
    assert_eq!(published, has_consumer || retail_published);
    assert!(env.state().borrow().triggered_tutorials.is_empty());
}

/// Clean-room answer 255: a seen tutorial does not start again. Mists marks the tutorial before
/// the event; Retail marks it only when `showTutorials` is zero, which sends no event.
#[test]
fn trigger_tutorial_marks_and_fires_by_the_rule_of_the_client() {
    let env = WowLuaEnv::new().expect("environment");
    let event_marks = cfg!(classic_client_api);
    env.exec(&format!("EVENT_MARKS = {event_marks}"))
        .expect("client rule");
    env.exec(
        r##"
        local events, flagged_in_event = {}, {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TUTORIAL_TRIGGER")
        listener:SetScript("OnEvent", function(_, _, id, forceShow)
            events[#events + 1] = id .. ":" .. tostring(forceShow)
            flagged_in_event[#events] = IsTutorialFlagged(id)
        end)
        ResetTutorials()

        SetCVar("showTutorials", "0")
        assert(select("#", TriggerTutorial(5)) == 0, "no result")
        assert(#events == 0, "tutorials are off")
        assert(IsTutorialFlagged(5) and CanResetTutorials(), "the tutorial is marked")

        SetCVar("showTutorials", "1")
        TriggerTutorial(5)
        FlagTutorial(3)
        TriggerTutorial(3)
        TriggerTutorial(0)
        TriggerTutorial(66)
        assert(#events == 0, "a seen or unknown tutorial does nothing")

        TriggerTutorial(2)
        assert(table.concat(events, ",") == "2:false", table.concat(events, ","))
        assert(flagged_in_event[1] == EVENT_MARKS and IsTutorialFlagged(2) == EVENT_MARKS)
        TriggerTutorial(2)
        assert(#events == (EVENT_MARKS and 1 or 2), "an unseen tutorial starts again")
        local count = #events
        FlagTutorial(2)
        TriggerTutorial(2)
        assert(#events == count, "the tutorial is seen")

        ResetTutorials()
        TriggerTutorial(2)
        assert(#events == count + 1, "the reset clears the mark")
        "##,
    )
    .expect("tutorial trigger");
}

/// Clean-room answer 255: the previous and the next tutorial follow the order in which the
/// player saw them, not the IDs. Answer 256: the native result is the neighbor plus 1.
#[test]
fn the_neighbors_of_a_tutorial_follow_the_order_of_the_flags() {
    let env = WowLuaEnv::new().expect("environment");
    let last_tutorial = if cfg!(classic_client_api) { 61 } else { 65 };
    env.exec(&format!("LAST_TUTORIAL = {last_tutorial}"))
        .expect("last tutorial of the client");
    env.exec(
        r##"
        SetCVar("showTutorials", "0")
        ResetTutorials()
        local previous, next = GetPrevCompleatedTutorial, GetNextCompleatedTutorial
        local function has_no_value(...) return select("#", ...) == 0 end
        for _, id in ipairs({ 5, 9, 2, 5 }) do FlagTutorial(id) end
        assert(next(5) == 10 and next(9) == 3 and previous(2) == 10 and previous(9.8) == 6)
        assert(has_no_value(next(2)) and has_no_value(previous(5)), "the ends of the list")
        assert(has_no_value(next(7)) and has_no_value(previous(7)), "not in the list")
        TriggerTutorial(7)
        assert(next(2) == 8, "a marked tutorial goes to the end")
        FlagTutorial(LAST_TUTORIAL)
        FlagTutorial(1)
        assert(has_no_value(next(7)), "the last tutorial is no next one")
        assert(previous(1) == LAST_TUTORIAL + 1)
        for name, query in pairs({ Prev = previous, Next = next }) do
            local ok, message = pcall(query, "text")
            local usage = "Usage: Get" .. name .. 'CompleatedTutorial("tutorial")'
            assert(not ok and message:find(usage, 1, true), message)
        end
        ResetTutorials()
        assert(has_no_value(next(5)), "the reset empties the list")
        "##,
    )
    .expect("tutorial neighbors");
}
