//! `CloseQuest` and `DeclineQuest` on every client but Wrath
//! (docs/specs/quest-giver-close.md).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const AVAILABLE_QUEST: u32 = 80_002;
const CLOSED: &str = "QUEST_FINISHED PLAYER_INTERACTION_MANAGER_FRAME_HIDE:4";

/// Records the events; the close events call `CloseQuest` again, as the stock `OnHide` does.
const LISTEN: &str = r#"
local seen = {}
local listener = CreateFrame('Frame')
for _, event in ipairs({'QUEST_FINISHED', 'QUEST_GREETING', 'PLAYER_INTERACTION_MANAGER_FRAME_HIDE',
    'GOSSIP_SHOW', 'GOSSIP_CLOSED'}) do
    listener:RegisterEvent(event)
end
listener:SetScript('OnEvent', function(_, event, kind)
    seen[#seen + 1] = kind and (event .. ':' .. kind) or event
    if event ~= 'QUEST_GREETING' then CloseQuest() end
end)
function TakeEvents()
    local text = table.concat(seen, ' ')
    seen = {}
    return text
end
function HasQuestGiver()
    return UnitExists('questnpc') and true or false
end
"#;

fn greeting_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(LISTEN).unwrap();
    env.exec("A_Admin.OpenMultiQuestNpc() TakeEvents()")
        .unwrap();
    env
}

fn select_offer(env: &WowLuaEnv) {
    env.exec(&format!(
        "C_GossipInfo.SelectAvailableQuest({AVAILABLE_QUEST})"
    ))
    .unwrap();
}

fn assert_events(env: &WowLuaEnv, expected: &str, has_giver: bool) {
    env.exec(&format!(
        "local events = TakeEvents() assert(events == '{expected}', events) \
         assert(HasQuestGiver() == {has_giver})"
    ))
    .unwrap();
}

#[test]
fn close_quest_on_the_greeting_ends_the_quest_giver_once() {
    let env = greeting_env();
    env.exec("assert(C_PlayerInteractionManager.IsInteractingWithNpcOfType(4)) CloseQuest()")
        .unwrap();
    assert_events(&env, CLOSED, false);
    env.exec("assert(not C_PlayerInteractionManager.IsInteractingWithNpcOfType(4)) CloseQuest()")
        .unwrap();
    assert_events(&env, "", false);
}

#[test]
fn close_quest_on_an_offer_drops_it() {
    let env = greeting_env();
    select_offer(&env);
    env.exec("CloseQuest()").unwrap();
    assert_events(&env, CLOSED, false);
    assert!(env.state().borrow().pending_quest_offer.is_none());
}

#[test]
fn a_decline_waits_and_returns_to_the_greeting() {
    let env = greeting_env();
    select_offer(&env);
    env.exec("DeclineQuest() DeclineQuest()").unwrap();
    assert_events(&env, "", true);
    env.fire_on_update(0.1).unwrap();
    assert_events(&env, "QUEST_GREETING", true);
    assert!(env.state().borrow().pending_quest_offer.is_none());
    env.fire_on_update(0.1).unwrap();
    assert_events(&env, "", true);
}

#[test]
fn a_decline_of_the_only_quest_closes_on_the_next_tick() {
    let env = greeting_env();
    env.exec(
        "A_Admin.OpenQuestNpc(80003, 'Only offer') C_GossipInfo.SelectAvailableQuest(80003) \
         TakeEvents() DeclineQuest()",
    )
    .unwrap();
    assert_events(&env, "", true);
    env.fire_on_update(0.1).unwrap();
    assert_events(&env, CLOSED, false);
}

#[test]
fn a_decline_of_an_auto_launched_quest_closes_at_once() {
    let env = greeting_env();
    env.exec(&format!(
        "A_Admin.SetQuestAutoLaunched({AVAILABLE_QUEST}, true)"
    ))
    .unwrap();
    select_offer(&env);
    env.exec("DeclineQuest()").unwrap();
    assert_events(&env, CLOSED, false);
}

#[test]
fn close_quest_cancels_a_pending_decline() {
    let env = greeting_env();
    select_offer(&env);
    env.exec("DeclineQuest() CloseQuest()").unwrap();
    assert_events(&env, CLOSED, false);
    env.fire_on_update(0.1).unwrap();
    assert_events(&env, "", false);
}

#[test]
fn a_new_gossip_npc_is_not_a_quest_giver() {
    let env = greeting_env();
    env.exec("A_Admin.OpenQuestNpc(80003, 'Gossip offer') TakeEvents() CloseQuest()")
        .unwrap();
    assert_events(&env, "", false);
    env.exec("assert(UnitExists('npc'))").unwrap();
}

#[test]
fn a_new_npc_closes_an_open_offer_before_its_own_event() {
    let env = greeting_env();
    select_offer(&env);
    env.exec("A_Admin.OpenQuestNpc(80003, 'Other')").unwrap();
    assert_events(&env, &format!("{CLOSED} GOSSIP_SHOW"), false);
    env.exec("assert(UnitExists('npc'))").unwrap();
    assert!(env.state().borrow().pending_quest_offer.is_none());
}

#[test]
fn close_quest_npc_closes_an_open_offer_once() {
    let env = greeting_env();
    select_offer(&env);
    env.exec("A_Admin.CloseQuestNpc()").unwrap();
    assert_events(&env, &format!("{CLOSED} GOSSIP_CLOSED"), false);
    env.exec("A_Admin.CloseQuestNpc()").unwrap();
    assert_events(&env, "GOSSIP_CLOSED", false);
}
