use crate::common;
use crate::common::blizzard_ui_dir;

use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_quests() -> WowLuaEnv {
    let env = common::env_with_shared_xml();
    #[cfg(feature = "client-wowforever")]
    crate::quest_scenario::supply(&env);
    env
}

fn env_with_object_api() -> WowLuaEnv {
    let env = env_with_quests();
    let ui = blizzard_ui_dir();

    let colors_toc =
        find_toc_file(&ui.join("Blizzard_Colors")).expect("Blizzard_Colors TOC should exist");
    load_addon(&env.loader_env(), &colors_toc).expect("Failed to load Blizzard_Colors");

    let object_api_toc =
        find_toc_file(&ui.join("Blizzard_ObjectAPI")).expect("Blizzard_ObjectAPI TOC should exist");
    load_addon(&env.loader_env(), &object_api_toc).expect("Failed to load Blizzard_ObjectAPI");

    env
}

post_wrath_ui_fixture! {
#[cfg(modern_retail_api)]
#[test]
fn request_load_quest_by_id_fires_result_event() {
    let env = env_with_object_api();

    let (seen, quest_id, success): (bool, i32, bool) = env
        .eval(
            r#"
            local seen, got_id, got_success = false, 0, false
            local f = CreateFrame("Frame")
            f:RegisterEvent("QUEST_DATA_LOAD_RESULT")
            f:SetScript("OnEvent", function(_, event, id, ok)
                if event == "QUEST_DATA_LOAD_RESULT" then
                    seen = true
                    got_id = id
                    got_success = ok
                end
            end)

            C_QuestLog.RequestLoadQuestByID(80000)
            return seen, got_id, got_success
            "#,
        )
        .unwrap();

    assert!(seen, "QUEST_DATA_LOAD_RESULT should fire");
    assert_eq!(quest_id, 80000);
    assert!(success, "known quest IDs should report success");
}
}

// `Classic/AsyncCallbackSystem.lua` declares no `QuestEventListener`.
retail_ptr_forever_toc_fixture! {
#[test]
fn quest_event_listener_callback_runs_from_request_load() {
    let env = env_with_object_api();

    let callback_fired: bool = env
        .eval(
            r#"
            local fired = false
            QuestEventListener:AddCallback(80001, function()
                fired = true
            end)

            C_QuestLog.RequestLoadQuestByID(80001)
            return fired
            "#,
        )
        .unwrap();

    assert!(
        callback_fired,
        "QuestEventListener callbacks should run via QUEST_DATA_LOAD_RESULT"
    );
}
}

#[cfg(modern_retail_api)]
#[test]
fn request_load_unknown_quest_reports_failure() {
    let env = env_with_object_api();

    let (seen, quest_id, success, callback_fired): (bool, i32, bool, bool) = env
        .eval(
            r#"
            local seen, got_id, got_success = false, 0, true
            local callbackFired = false

            local f = CreateFrame("Frame")
            f:RegisterEvent("QUEST_DATA_LOAD_RESULT")
            f:SetScript("OnEvent", function(_, event, id, ok)
                if event == "QUEST_DATA_LOAD_RESULT" then
                    seen = true
                    got_id = id
                    got_success = ok
                end
            end)

            QuestEventListener:AddCallback(99999, function()
                callbackFired = true
            end)

            C_QuestLog.RequestLoadQuestByID(99999)
            return seen, got_id, got_success, callbackFired
            "#,
        )
        .unwrap();

    assert!(seen, "unknown quest requests should still resolve");
    assert_eq!(quest_id, 99999);
    assert!(!success, "unknown quest IDs should report failure");
    assert!(
        !callback_fired,
        "failed quest loads should clear callbacks without executing them"
    );
}

post_wrath_ui_fixture! {
#[test]
fn spell_event_listener_callback_runs_from_request_load() {
    let env = env_with_object_api();

    let callback_fired: bool = env
        .eval(
            r#"
            local fired = false
            local spell = Spell:CreateFromSpellID(19750)
            spell:ContinueOnSpellLoad(function()
                fired = true
            end)

            C_Spell.RequestLoadSpellData(19750)
            return fired
            "#,
        )
        .unwrap();

    assert!(
        callback_fired,
        "SpellEventListener callbacks should run via SPELL_DATA_LOAD_RESULT"
    );
}
}

/// `Classic/Spell.lua:47` reads the description through the global function.
#[cfg(classic_client_api)]
#[test]
fn a_loaded_spell_gives_its_description() {
    let env = env_with_object_api();
    let description: String = env
        .eval(
            r#"
            local description
            local spell = Spell:CreateFromSpellID(8690)
            spell:ContinueOnSpellLoad(function() description = spell:GetSpellDescription() end)
            assert(description == C_Spell.GetSpellDescription(8690))
            return description
            "#,
        )
        .unwrap();
    assert!(!description.is_empty());
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_spell_load_callbacks_distinguish_catalog_membership() {
    let env = env_with_object_api();
    let fired: String = env
        .eval(
            r#"
        local fired = {}
        for _, spellID in ipairs({19750, 116}) do
            Spell:CreateFromSpellID(spellID):ContinueOnSpellLoad(function(id, success)
                fired[#fired + 1] = spellID .. ':' .. tostring(id) .. ':' .. tostring(success)
            end)
        end
        assert(Spell:CreateFromSpellID(2147483647):IsSpellEmpty())
        SpellEventListener:AddCallback(2147483647, function() fired[#fired + 1] = 'unknown' end)
        return table.concat(fired, ',')
    "#,
        )
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        "19750:19750:true,116:116:true"
    } else {
        "19750:nil:nil,116:nil:nil"
    };
    assert_eq!(fired, expected);
    let rejected =
        env.exec("Spell:CreateFromSpellID(2147483647):ContinueOnSpellLoad(function() end)");
    assert!(rejected.unwrap_err().to_string().contains("NonEmptySpell"));
}

post_wrath_ui_fixture! {
#[test]
fn item_event_listener_callback_runs_from_request_load() {
    let env = env_with_object_api();

    let callback_fired: bool = env
        .eval(
            r#"
            local fired = false
            local item = Item:CreateFromItemID(6948)
            item:ContinueOnItemLoad(function()
                fired = true
            end)

            C_Item.RequestLoadItemDataByID(6948)
            return fired
            "#,
        )
        .unwrap();

    assert!(
        callback_fired,
        "ItemEventListener callbacks should run via ITEM_DATA_LOAD_RESULT"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn spell_cancel_callback_is_spent_after_sync_load() {
    let env = env_with_object_api();

    let (callback_fired, cancel_result): (bool, bool) = env
        .eval(
            r#"
            local fired = false
            local spell = Spell:CreateFromSpellID(19750)
            local cancel = spell:ContinueWithCancelOnSpellLoad(function()
                fired = true
            end)

            return fired, cancel()
            "#,
        )
        .unwrap();

    assert!(
        callback_fired,
        "Spell callback should fire through the ObjectAPI listener"
    );
    assert!(
        !cancel_result,
        "cancel should report false once the synchronous load already consumed the callback"
    );
}
}

#[cfg(not(classic_client_api))]
const SECOND_CONTINUABLE: &str = "Spell:CreateFromSpellID(19750)";
/// The container calls `IsDataEvictable`, which `Classic/Spell.lua` does not declare.
#[cfg(classic_client_api)]
const SECOND_CONTINUABLE: &str = "Item:CreateFromItemID(2589)";

post_wrath_ui_fixture! {
#[test]
fn continuable_container_satisfies_mixed_item_and_spell_loads() {
    let env = env_with_object_api();

    let (callback_count, outstanding_after): (i32, i32) = env
        .eval(&format!(
            r#"
            local callbackCount = 0
            local container = ContinuableContainer:Create()
            container:AddContinuable(Item:CreateFromItemID(6948))
            container:AddContinuable({SECOND_CONTINUABLE})
            container:ContinueOnLoad(function()
                callbackCount = callbackCount + 1
            end)

            return callbackCount, container:GetNumOutstandingLoads()
            "#
        ))
        .unwrap();

    assert_eq!(
        callback_count, 1,
        "ContinuableContainer should resolve once both loads complete"
    );
    assert_eq!(
        outstanding_after, 0,
        "ContinuableContainer should not leave outstanding loads after completion"
    );
}
}

#[cfg(modern_retail_api)]
#[test]
fn quest_load_result_reports_a_listener_error() {
    let env = env_with_quests();
    let (calls, error): (i32, String) = env
        .eval(
            r#"
            local calls, reported = 0, ''
            seterrorhandler(function(message) reported = tostring(message) end)
            local failing = CreateFrame('Frame')
            failing:RegisterEvent('QUEST_DATA_LOAD_RESULT')
            failing:SetScript('OnEvent', function() error('listener failed') end)
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('QUEST_DATA_LOAD_RESULT')
            listener:SetScript('OnEvent', function() calls = calls + 1 end)
            C_QuestLog.RequestLoadQuestByID(80000)
            return calls, reported
            "#,
        )
        .unwrap();
    assert_eq!(calls, 1, "the next listener still receives the event");
    assert!(error.contains("listener failed"), "reported: {error}");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
/// The event is not a callback event (docs/specs/global-event-callbacks.md), so only frames get it.
#[test]
fn quest_load_result_goes_to_frames_and_not_to_event_callbacks() {
    let env = env_with_object_api();
    let (quest_id, success): (i32, bool) = env
        .eval(
            r#"
            local quest, loaded
            local ok, message = pcall(RegisterEventCallback, 'QUEST_DATA_LOAD_RESULT', print)
            assert(not ok and message:find('unknown event "QUEST_DATA_LOAD_RESULT"', 1, true), message)
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('QUEST_DATA_LOAD_RESULT')
            listener:SetScript('OnEvent', function(_, _, id, success)
                quest, loaded = id, success
            end)
            C_QuestLog.RequestLoadQuestByID(80000)
            return quest, loaded
            "#,
        )
        .unwrap();
    assert_eq!((quest_id, success), (80000, true));
}
