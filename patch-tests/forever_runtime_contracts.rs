#![cfg(feature = "client-wowforever")]

#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "../tests/fixtures/forever_ui_50/cases.rs"]
mod visible_ui_50;

type ChatRecord = (String, String, String, String, String);

fn read_chat_records(env: &WowLuaEnv) -> Vec<ChatRecord> {
    env.state()
        .borrow()
        .message_log
        .iter()
        .map(|entry| {
            (
                entry.kind.clone(),
                entry.prefix.clone(),
                entry.message.clone(),
                entry.channel.clone(),
                entry.target.clone(),
            )
        })
        .collect()
}

#[test]
fn forever_chat_senders_append_ordered_environment_local_records() {
    let env = WowLuaEnv::new().expect("Forever chat environment");
    env.state().borrow_mut().party_group_active = true;
    env.exec(
        r#"
        assert(type(C_ChatInfo.SendAddonMessage) == 'function')
        assert(type(C_ChatInfo.SendAddonMessageLogged) == 'function')
        assert(C_ChatInfo.SendAddonMessage('ACE', 'one') == 0)
        assert(C_ChatInfo.SendAddonMessageLogged('BUG', 'plain text', nil, nil) == 0)
        assert(C_ChatInfo.SendAddonMessage('ACE', 'three', 'WHISPER', 'Bob-Realm') == 0)
        "#,
    )
    .expect("successful Forever sends");

    let expected = [
        ("addon", "ACE", "one", "PARTY", ""),
        ("addon_logged", "BUG", "plain text", "PARTY", ""),
        ("addon", "ACE", "three", "WHISPER", "Bob-Realm"),
    ]
    .map(|(kind, prefix, message, channel, target)| {
        (
            kind.into(),
            prefix.into(),
            message.into(),
            channel.into(),
            target.into(),
        )
    });
    assert_eq!(read_chat_records(&env), expected);

    let other_env = WowLuaEnv::new().expect("independent Forever chat environment");
    assert!(read_chat_records(&other_env).is_empty());
}

#[test]
fn forever_invalid_chat_prefix_preserves_existing_records() {
    let env = WowLuaEnv::new().expect("Forever chat validation environment");
    env.exec("assert(C_ChatInfo.SendAddonMessage('ACE', 'kept', 'WHISPER', 'Bob') == 0)")
        .expect("accepted control message");
    let before = read_chat_records(&env);
    assert_eq!(before.len(), 1);

    env.exec(
        r#"
        assert(C_ChatInfo.SendAddonMessage('', 'rejected', 'WHISPER', 'Bob') == 1)
        assert(C_ChatInfo.SendAddonMessageLogged('', 'rejected', 'WHISPER', 'Bob') == 1)
        "#,
    )
    .expect("empty prefixes return InvalidPrefix");
    assert_eq!(read_chat_records(&env), before);
}

#[test]
fn forever_removed_public_combat_log_getters_are_absent() {
    let env = WowLuaEnv::new().expect("Forever combat-log publication environment");
    env.exec(
        r#"
        assert(rawget(C_CombatLog, 'GetCurrentEventInfo') == nil)
        assert(C_CombatLog.GetCurrentEventInfo == nil)
        assert(rawget(_G, 'CombatLogGetCurrentEventInfo') == nil)
        "#,
    )
    .expect("explicitly removed public combat-log getters");
}

#[path = "../tests/fixtures/voice_members/model.rs"]
mod voice_members;

#[test]
fn forever_original_voice_members_and_controls() {
    let env = WowLuaEnv::new().expect("Forever voice member environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(include_str!(
        "../tests/fixtures/voice_members/snapshot-before.lua"
    ))
    .unwrap();
    voice_members::supply_raid_voice(&env);
    env.exec(include_str!(
        "../tests/fixtures/voice_members/snapshot-after.lua"
    ))
    .unwrap();
    voice_members::supply_voice_members(&env);
    env.exec(include_str!("../tests/fixtures/voice_members/roster.lua"))
        .unwrap();
    env.exec(include_str!("../tests/fixtures/voice_members/activity.lua"))
        .unwrap();
    env.exec(include_str!("../tests/fixtures/voice_members/controls.lua"))
        .unwrap();
}

#[test]
fn forever_kiosk_experience_uses_supplied_session_state() {
    let env = crate::common::forever_game_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_Kiosk'))
        local bc = BlizzCon2026
        local sky = Enum.Bc26Experience.Skyborne
        local dungeon = Enum.Bc26Experience.Dungeon
        A_Admin.SetBlizzCon2026Session(false, sky, true, true)
        assert(not bc:IsActive() and not bc:IsSkyborneExperience() and not bc:IsColdSwapEnabled())
        assert(not C_BlizzCon2026.IsColdSwapFeatureEnabled())
        A_Admin.SetBlizzCon2026Session(true, sky, true, true)
        assert(bc:IsActive() and bc:IsSkyborneExperience() and not bc:IsDungeonExperience())
        assert(bc:IsColdSwapEnabled())
        A_Admin.SetBlizzCon2026Session(true, dungeon, false, true)
        assert(bc:IsDungeonExperience() and not bc:IsSkyborneExperience())
        assert(not bc:IsColdSwapEnabled())
        A_Admin.SetBlizzCon2026Session(true, dungeon, true, false)
        assert(not bc:IsColdSwapEnabled())
    "#,
    )
    .unwrap();
}

#[test]
fn forever_shard_transfer_popup_confirms_current_offer() {
    let env = crate::common::forever_game_env();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        local popup = StaticPopupDialogs.SHARD_TRANSFER_IMMINENT_EVENT
        A_Admin.SetShardTransferOffer('shard-a', 30)
        local dialog = assert(StaticPopup_Show('SHARD_TRANSFER_IMMINENT_EVENT'))
        assert(dialog.timeleft == 30)
        popup.OnButton1(dialog,nil)
        assert(GetEvictionTimeRemaining() == 0)
        A_Admin.SetShardTransferOffer('shard-b', 90)
        popup.OnShow(dialog, nil)
        assert(dialog.timeleft == 90)
        popup.OnButton1(dialog,nil)
        assert(GetEvictionTimeRemaining() == 0)
    "#,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().shard_transfer.confirmed.as_deref(),
        Some("shard-b")
    );
}

#[test]
fn forever_spell_intro_callbacks_consume_pending_spells() {
    let env = crate::common::forever_game_env();
    env.exec(INTRO_CALLBACKS).unwrap();
    assert!(env.state().borrow().spell_intro_queue.is_empty());

    // A changed input style applies at the next start of the UI.
    let env = crate::common::forever_game_env_with(crate::common::start_in_gamepad_style);
    env.exec(GAMEPAD_INTRO_CALLBACKS).unwrap();
    assert!(env.state().borrow().spell_intro_queue.is_empty());
}

const INTRO_CALLBACKS: &str = r#"
        A_Admin.SetManualClock(100)
        local intro = CreateFrame('Frame','Lane17IntroProbe',UIParent,'IconIntroTemplate')
        local function complete(spell,slot)
            intro.icon.spellID, intro.icon.slot = spell, slot
            intro.icon.button = _G['ActionButton'..slot]
            intro.icon.flyin:OnAnimFinished()
        end
        A_Admin.ClearActionSlot(1)
        complete(853,1)
        assert(not HasAction(1), 'an intro-list miss must not place a spell')
        for _,row in ipairs({{133,1},{116,2}}) do
            A_Admin.ClearActionSlot(row[2])
            A_Admin.LearnSpell(row[1])
            complete(row[1],row[2])
            local kind,id=GetActionInfo(row[2])
            assert(kind=='spell' and id==row[1])
        end
    "#;

const GAMEPAD_INTRO_CALLBACKS: &str = r#"
        A_Admin.SetManualClock(100)
        assert(InputUtil.IsGamepadUIEnabled())
        local tracker = GamepadIconIntroTracker
        local page = GamepadMainActionBarFrame.PageUnit:GetCurrentPage()
        tracker.iconList = {}
        for slot=1,32 do tracker.iconList[slot]={icon={page=page,pageUnitSlotID=slot}} end
        local pushed = {}
        local probe = CreateFrame('Frame')
        probe:RegisterEvent('SPELL_PUSHED_TO_ACTIONBAR')
        probe:SetScript('OnEvent', function(_, _, spell, slot) table.insert(pushed, spell..','..slot) end)
        A_Admin.LearnSpell(133)
        A_Admin.LearnSpell(116)
        assert(table.concat(pushed, ' ') == '133,0 116,0', table.concat(pushed, ' '))
    "#;

#[test]
fn forever_cooldown_viewer_subscribes_only_to_supplied_ranged_spells() {
    let env = crate::common::forever_game_env();
    env.exec("A_Admin.SetManualClock(100); A_Admin.SetTarget('Range Target',20,1,true)")
        .unwrap();
    seed_range_cooldowns(&env);
    env.exec(RANGE_SUBSCRIPTIONS).unwrap();
    set_probe_range(&env, false);
    env.exec(r#"
        A_Admin.AdvanceTime(.1)
        assert(#RangeEvents==1 and RangeEvents[1][1]==853 and not RangeEvents[1][2] and RangeEvents[1][3])
        OtherRangeProbe:ResetCooldownData()
    "#).unwrap();
    assert!(env.state().borrow().spell_range_checks.is_empty());
    set_probe_range(&env, true);
    env.exec("A_Admin.AdvanceTime(.1); assert(#RangeEvents==1)")
        .unwrap();
}

const RANGE_SUBSCRIPTIONS: &str = r#"
        CooldownViewerSettings:GetDataProvider():MarkDirty()
        RangedProbe=CreateFrame('Frame',nil,EssentialCooldownViewer,'CooldownViewerEssentialItemTemplate')
        SelfProbe=CreateFrame('Frame',nil,EssentialCooldownViewer,'CooldownViewerEssentialItemTemplate')
        OtherRangeProbe=CreateFrame('Frame',nil,EssentialCooldownViewer,'CooldownViewerEssentialItemTemplate')
        RangedProbe:SetCooldownID(701); OtherRangeProbe:SetCooldownID(701); SelfProbe:SetCooldownID(702)
        assert(RangedProbe.needsRangeCheck and RangedProbe.rangeCheckSpellID==853)
        assert(not SelfProbe.needsRangeCheck)
        RangedProbe:ResetCooldownData()
        RangeEvents={}
        local observer=CreateFrame('Frame')
        observer:RegisterEvent('SPELL_RANGE_CHECK_UPDATE')
        observer:SetScript('OnEvent',function(_,_,spell,inRange,checksRange)
            table.insert(RangeEvents,{spell,inRange,checksRange})
        end)
    "#;

fn seed_range_cooldowns(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::action_spell_range::ActionSpellRange;
    use wow_ui_sim::c_api::c_cooldown_viewer::CooldownViewerCooldown;
    let mut sim = env.state().borrow_mut();
    let guid = sim.current_target.as_ref().unwrap().guid.clone();
    for (id, spell, ranged) in [(701, 853, true), (702, 642, false)] {
        sim.cooldown_viewer_cooldowns.insert(
            id,
            CooldownViewerCooldown {
                cooldown_id: id,
                spell_id: Some(spell),
                is_known: true,
                category: 0,
                ..Default::default()
            },
        );
        sim.action_spell_ranges.insert(
            spell as u32,
            ActionSpellRange {
                has_range_requirements: ranged,
                in_range_by_guid: [(guid.clone(), true)].into(),
            },
        );
    }
}

fn set_probe_range(env: &WowLuaEnv, in_range: bool) {
    env.state()
        .borrow_mut()
        .action_spell_ranges
        .get_mut(&853)
        .unwrap()
        .in_range_by_guid
        .values_mut()
        .for_each(|value| *value = in_range);
}
