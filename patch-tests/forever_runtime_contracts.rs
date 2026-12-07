#![cfg(feature = "client-wowforever")]

#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

use wow_ui_sim::lua_api::WowLuaEnv;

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
        local source = debug.getinfo(BlizzCon2026.IsDungeonExperience, 'S').source
        assert(source:find('BlizzCon2026/Utils.lua', 1, true), source)
        local bc = BlizzCon2026
        local sky = Enum.Bc26Experience.Skyborne
        local dungeon = Enum.Bc26Experience.Dungeon
        A_Admin.SetBlizzCon2026Session(false, sky, false, false)
        assert(not bc:IsActive() and not bc:IsSkyborneExperience())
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
        local source = debug.getinfo(popup.OnButton1,'S').source
        assert(source:find('Blizzard_StaticPopup_Game/GameDialogDefs.lua',1,true),source)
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
    env.exec(
        r#"
        local intro = CreateFrame('Frame','Lane17IntroProbe',UIParent,'IconIntroTemplate')
        local source = debug.getinfo(IconIntroFlyinAnimMixin.OnAnimFinished,'S').source
        assert(source:find('Blizzard_FrameXML/IconIntroAnimation.lua',1,true),source)
        local function complete(spell,slot)
            intro.icon.spellID, intro.icon.slot = spell, slot
            intro.icon.button = _G['ActionButton'..slot]
            intro.icon.flyin:OnAnimFinished()
        end
        for _,row in ipairs({{853,1},{635,2}}) do
            A_Admin.ClearActionSlot(row[2])
            A_Admin.SetPendingSpellIntro(row[1])
            complete(row[1],row[2])
            local kind,id=GetActionInfo(row[2])
            assert(kind=='spell' and id==row[1])
        end
        A_Admin.SetUsingGamepad(true); A_Admin.AdvanceTime(.6)
        assert(InputUtil.IsGamepadUIEnabled())
        local tracker = GamepadIconIntroTracker
        source = debug.getinfo(tracker.OnEvent,'S').source
        assert(source:find('Blizzard_GamepadActionBars/IconIntro.lua',1,true),source)
        local page = GamepadMainActionBarFrame.PageUnit:GetCurrentPage()
        tracker.iconList = {}
        for slot=1,32 do tracker.iconList[slot]={icon={page=page,pageUnitSlotID=slot}} end
        for _,spell in ipairs({853,635}) do
            A_Admin.SetPendingSpellIntro(spell)
            tracker:OnEvent('SPELL_PUSHED_TO_ACTIONBAR',spell)
        end
    "#,
    )
    .unwrap();
    assert!(env.state().borrow().pending_spell_intros.is_empty());
}

#[test]
fn forever_cooldown_viewer_subscribes_only_to_supplied_ranged_spells() {
    use wow_ui_sim::c_api::action_spell_range::ActionSpellRange;
    use wow_ui_sim::c_api::c_cooldown_viewer::CooldownViewerCooldown;
    let env = crate::common::forever_game_env();
    env.exec("A_Admin.SetTarget('Range Target',20,1,true)")
        .unwrap();
    {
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
    env.exec(r#"
        local source=debug.getinfo(CooldownViewerCooldownItemMixin.OnCooldownIDSet,'S').source
        assert(source:find('Blizzard_CooldownViewer/CooldownViewer.lua',1,true),source)
        CooldownViewerSettings:GetDataProvider():MarkDirty()
        RangedProbe=CreateFrame('Frame',nil,EssentialCooldownViewer,'CooldownViewerEssentialItemTemplate')
        SelfProbe=CreateFrame('Frame',nil,EssentialCooldownViewer,'CooldownViewerEssentialItemTemplate')
        RangedProbe:SetCooldownID(701); SelfProbe:SetCooldownID(702)
        assert(RangedProbe.needsRangeCheck and RangedProbe.rangeCheckSpellID==853)
        assert(not SelfProbe.needsRangeCheck)
        RangeEvents={}
        local observer=CreateFrame('Frame')
        observer:RegisterEvent('SPELL_RANGE_CHECK_UPDATE')
        observer:SetScript('OnEvent',function(_,_,spell,inRange,checksRange)
            table.insert(RangeEvents,{spell,inRange,checksRange})
        end)
    "#).unwrap();
    {
        let mut sim = env.state().borrow_mut();
        assert_eq!(
            sim.spell_range_checks.keys().copied().collect::<Vec<_>>(),
            vec![853]
        );
        sim.action_spell_ranges
            .get_mut(&853)
            .unwrap()
            .in_range_by_guid
            .values_mut()
            .for_each(|value| *value = false);
    }
    env.exec(r#"
        A_Admin.AdvanceTime(.1)
        assert(#RangeEvents==1 and RangeEvents[1][1]==853 and not RangeEvents[1][2] and RangeEvents[1][3])
        RangedProbe:ResetCooldownData()
    "#).unwrap();
    assert!(env.state().borrow().spell_range_checks.is_empty());
}
