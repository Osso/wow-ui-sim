#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::MovementState;

const QUEST_CHOICE_REQUIRED: &str = r#"
    local observed = {}
    local observer = CreateFrame('Frame')
    observer:RegisterEvent('UI_ERROR_MESSAGE')
    observer:SetScript('OnEvent', function(_, _, code, text)
        observed[#observed + 1] = {code, text}
    end)
    for _, count in ipairs({2, 3}) do
        local questID = 80001
        A_Admin.SetQuestLogEntry(questID, 'Reward choice', true)
        local choices = {}
        for i = 1, count do
            choices[i] = {name = 'Reward ' .. i, texture = 'Interface\\Icons\\INV_Sword_04', count = 1, quality = 3, isUsable = true}
        end
        A_Admin.SetQuestRewardChoices(questID, choices)
        A_Admin.OpenMultiQuestNpc()
        C_GossipInfo.SelectActiveQuest(questID)
        assert(GetNumQuestChoices() == count, 'supplied active reward choices')
        QuestInfoFrame.itemChoice = 0
        local before = #observed
        QuestRewardCompleteButton_OnClick()
        assert(#observed == before + 1, 'missing choice must produce an error')
        assert(observed[#observed][1] == LE_GAME_ERR_QUEST_MUST_CHOOSE)
        assert(observed[#observed][2] == ERR_QUEST_MUST_CHOOSE)
        assert(C_QuestLog.GetLogIndexForQuestID(questID))
        QuestInfoFrame.itemChoice = count
        QuestRewardCompleteButton_OnClick()
        assert(#observed == before + 1, 'valid choice must not produce an error')
        assert(C_QuestLog.GetLogIndexForQuestID(questID) == nil)
    end
"#;

prefork_full_ui_case! {
fn quest_completion_requires_a_reward_choice(env: &WowLuaEnv) {
    env.exec(QUEST_CHOICE_REQUIRED).unwrap();
}
}

const WHO_ZONE_QUERY: &str = r#"
    for _, zone in ipairs({{'Westfall', 40}, {'Elwynn Forest', 12}, {'Alexston Farmstead', 219}, {'', 999999}}) do
        A_Admin.SetZone('Cached zone label', zone[2])
        A_Admin.SetSubZone('Cached subzone label')
        local level = UnitLevel('player')
        local expected = WHO_TAG_ZONE .. '"' .. zone[1] .. '" ' .. math.max(1, level - 3) .. '-' .. math.min(level + 3, GetMaxPlayerLevel())
        assert(WhoFrame_GetDefaultWhoCommand() == expected, 'default Who query must use supplied area')
    end
"#;

prefork_full_ui_case! {
fn default_who_query_tracks_player_area(env: &WowLuaEnv) {
    env.exec(WHO_ZONE_QUERY).unwrap();
}
}

const GLYPH_START: &str = r#"
    local ok, why = C_AddOns.LoadAddOn('Blizzard_PlayerSpells'); assert(ok, why)
    Gap80GlyphItem = CreateFrame('Frame', nil, UIParent, 'SpellBookItemTemplate')
    Gap80GlyphItem.elementData = {slotIndex = 1}
    Gap80GlyphItem.spellBookItemInfo = {itemType = Enum.SpellBookItemType.Spell, actionID = 133}
    Gap80GlyphItem:ShowGlyphActivation()
    assert(Gap80GlyphItem.Button.GlyphIcon:IsShown(), 'application predicts glyph icon')
"#;

prefork_full_ui_case! {
fn spellbook_glyph_icon_tracks_cast_lifecycle(env: &WowLuaEnv) {
    env.exec(GLYPH_START).unwrap();
    env.state().borrow_mut().glyph.glyph_cast_spells.insert(800123);
    env.exec(r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetCasting(800123, 'Glyph application', '', 2)
        Gap80GlyphItem:UpdateGlyphState()
        assert(Gap80GlyphItem.Button.GlyphIcon:IsShown(), 'glyph cast retains prediction')
        A_Admin.AdvanceTime(2)
        Gap80GlyphItem:UpdateGlyphState()
        assert(not Gap80GlyphItem.Button.GlyphIcon:IsShown(), 'deadline clears prediction')
        Gap80GlyphItem:ShowGlyphActivation()
        A_Admin.SetCasting(133, 'Fireball', '', 2)
        Gap80GlyphItem:UpdateGlyphState()
        assert(not Gap80GlyphItem.Button.GlyphIcon:IsShown(), 'ordinary spell is not a glyph cast')
    "#).unwrap();
}
}

/// The stock spellbook calls `ShowGlyphActivation` on `ACTIVATE_GLYPH`
/// (`Blizzard_SpellBookFrame.lua:139-144, 274-292`).
const GLYPH_ACTIVATION_EVENT: &str = r#"
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('ACTIVATE_GLYPH')
    listener:SetScript('OnEvent', function(_, _, spellID)
        assert(spellID == 133, 'the event has the spell ID')
        Gap80GlyphItem:ShowGlyphActivation()
    end)
"#;

prefork_full_ui_case! {
fn spellbook_shows_glyph_activation_from_attach_call(env: &WowLuaEnv) {
    env.exec(GLYPH_START).unwrap();
    env.exec(GLYPH_ACTIVATION_EVENT).unwrap();
    for (removal, icon_shown) in [(false, true), (true, false)] {
        {
            let mut state = env.state().borrow_mut();
            state.glyph.pending_glyph_name = Some("Glyph".to_string());
            state.glyph.pending_glyph_removal = removal;
        }
        let shown: bool = env.eval(r#"
            Gap80GlyphItem.Button.GlyphActivateHighlight:Hide()
            AttachGlyphToSpell(133)
            assert(Gap80GlyphItem.Button.GlyphActivateHighlight:IsShown(), 'activation starts')
            return Gap80GlyphItem.Button.GlyphIcon:IsShown()
        "#).unwrap();
        assert_eq!(shown, icon_shown, "predicted icon, removal={removal}");
    }
}
}

const SHARE_QUEST: &str = r#"
    A_Admin.SetPartySize(1)
    A_Admin.SetPartyMember(1, 'Quest Partner', 1, 30)
    for _, questID in ipairs({88001, 88002}) do
        A_Admin.SetQuestLogEntry(questID, 'Share quest ' .. questID, false)
        A_Admin.SetQuestShareable(questID, true)
        assert(C_QuestLog.GetLogIndexForQuestID(questID))
        QuestMapQuestOptions_ShareQuest(questID)
        assert(A_Admin.GetLastQuestShareRequest() == questID, 'share selected quest, not log index')
    end
    A_Admin.SetQuestShareable(88001, false)
    QuestMapQuestOptions_ShareQuest(88001)
    assert(A_Admin.GetLastQuestShareRequest() == 88002, 'unshareable quest must not submit')
    A_Admin.SetQuestShareable(88001, true)
    A_Admin.SetPartySize(0)
    QuestMapQuestOptions_ShareQuest(88001)
    assert(A_Admin.GetLastQuestShareRequest() == 88002, 'solo quest must not submit')
"#;

prefork_full_ui_case! {
fn quest_map_share_submits_the_selected_shareable_quest(env: &WowLuaEnv) {
    env.exec(SHARE_QUEST).unwrap();
}
}

fn binding(env: &WowLuaEnv, command: &str, phase: &str) {
    env.exec(&format!("RunBinding('{command}', '{phase}')"))
        .unwrap();
}

fn supply_movement(env: &WowLuaEnv, movement: MovementState) {
    env.state().borrow_mut().player.movement = movement;
}

fn movement(env: &WowLuaEnv) -> MovementState {
    let movement = env.state().borrow().player.movement.clone();
    let moving = env.eval::<bool>("return IsPlayerMoving()").unwrap();
    assert_eq!(moving, movement.moving);
    movement
}

prefork_full_ui_case! {
fn start_autorun_binding_preserves_manual_movement(env: &WowLuaEnv) {
    for manual in [false, true] {
        supply_movement(env, MovementState { moving: manual, manual_moving: manual, ..Default::default() });
        binding(env, "STARTAUTORUN", "down");
        let actual = movement(env);
        assert!(actual.auto_running && actual.moving, "autorun start");
        assert_eq!(actual.manual_moving, manual);
    }
}
}

prefork_full_ui_case! {
fn stop_autorun_binding_preserves_manual_movement(env: &WowLuaEnv) {
    for manual in [false, true] {
        supply_movement(env, MovementState { moving: true, auto_running: true, manual_moving: manual, ..Default::default() });
        binding(env, "STOPAUTORUN", "down");
        let actual = movement(env);
        assert!(!actual.auto_running, "autorun stop");
        assert_eq!(actual.moving, manual);
    }
}
}

prefork_full_ui_case! {
fn toggle_autorun_binding_switches_the_latched_state(env: &WowLuaEnv) {
    for active in [false, true] {
        supply_movement(env, MovementState { moving: active, auto_running: active, ..Default::default() });
        binding(env, "TOGGLEAUTORUN", "down");
        let actual = movement(env);
        assert_eq!(actual.auto_running, !active);
        assert_eq!(actual.moving, !active);
    }
}
}

prefork_full_ui_case! {
fn move_and_steer_press_starts_translation(env: &WowLuaEnv) {
    for auto in [false, true] {
        supply_movement(env, MovementState { moving: auto, auto_running: auto, ..Default::default() });
        binding(env, "MOVEANDSTEER", "down");
        let actual = movement(env);
        assert!(actual.steering && actual.moving, "move-and-steer press");
        assert_eq!(actual.auto_running, auto);
    }
}
}

prefork_full_ui_case! {
fn move_and_steer_release_preserves_autorun(env: &WowLuaEnv) {
    for auto in [false, true] {
        supply_movement(env, MovementState { moving: true, steering: true, auto_running: auto, ..Default::default() });
        binding(env, "MOVEANDSTEER", "up");
        let actual = movement(env);
        assert!(!actual.steering, "move-and-steer release");
        assert_eq!(actual.moving, auto);
    }
}
}

prefork_full_ui_case! {
fn sit_stand_binding_requests_descent_independently_of_stance(env: &WowLuaEnv) {
    supply_movement(env, MovementState::default());
    binding(env, "SITORSTAND", "down");
    let grounded = movement(env);
    assert!(grounded.sitting, "grounded player sits");
    assert!(grounded.descending && !grounded.moving, "grounded press requests descent without translation");
    binding(env, "SITORSTAND", "down");
    assert!(!movement(env).sitting, "seated player stands");
    for flying in [false, true] {
        supply_movement(env, MovementState { flying, swimming: !flying, ..Default::default() });
        binding(env, "SITORSTAND", "down");
        let actual = movement(env);
        assert!(actual.descending && actual.moving, "airborne or swimming player descends");
        assert_eq!(actual.sitting, !flying, "flight alone suppresses the stance request");
    }
}
}

prefork_full_ui_case! {
fn descend_release_preserves_other_translation(env: &WowLuaEnv) {
    for manual in [false, true] {
        supply_movement(env, MovementState { moving: true, flying: true, descending: true, manual_moving: manual, ..Default::default() });
        binding(env, "SITORSTAND", "up");
        let actual = movement(env);
        assert!(!actual.descending, "release descent");
        assert_eq!(actual.moving, manual);
    }
}
}
