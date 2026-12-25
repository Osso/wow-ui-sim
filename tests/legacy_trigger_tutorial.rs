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

/// Clean-room answer 253: the first call marks the tutorial, and the event follows only while
/// `showTutorials` is not zero.
#[test]
fn trigger_tutorial_marks_once_and_fires_only_with_tutorials_on() {
    let env = WowLuaEnv::new().expect("environment");
    env.exec(
        r##"
        local events = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TUTORIAL_TRIGGER")
        listener:SetScript("OnEvent", function(_, _, id, forceShow)
            events[#events + 1] = id .. ":" .. tostring(forceShow)
        end)
        ResetTutorials()

        SetCVar("showTutorials", "0")
        assert(select("#", TriggerTutorial(5)) == 0, "no result")
        assert(#events == 0, "tutorials are off")
        assert(CanResetTutorials(), "the tutorial is marked")

        SetCVar("showTutorials", "1")
        TriggerTutorial(5)
        assert(#events == 0, "the tutorial was marked before")
        TriggerTutorial(2)
        assert(table.concat(events, ",") == "2:false", table.concat(events, ","))
        TriggerTutorial(2)
        assert(#events == 1, "the second call does nothing")

        assert(not IsTutorialFlagged(2), "only the window flags a tutorial as seen")
        FlagTutorial(3)
        TriggerTutorial(3)
        TriggerTutorial(0)
        TriggerTutorial(66)
        assert(#events == 1, "a seen or unknown tutorial does nothing")

        ResetTutorials()
        TriggerTutorial(2)
        assert(#events == 2, "the reset clears the mark")
        "##,
    )
    .expect("tutorial trigger");
}
