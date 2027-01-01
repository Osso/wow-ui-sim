use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn tainted_admin_dispatch_preserves_blizzard_and_addon_handler_ownership() {
    let ui = crate::common::panel_fixtures::blizzard_ui_dir();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &[
            "Blizzard_CompactRaidFrames",
            "Blizzard_UnitFrame",
            "Blizzard_AuraContainer",
            "Blizzard_QuickJoin",
            "Blizzard_RaidUI",
            "Blizzard_WorldMap",
        ],
        &[],
    );
    env.apply_post_load_workarounds();
    crate::common::panel_fixtures::fire_startup_events(&env);
    let before = crate::common::panel_fixtures::recorded_lua_errors(&env);
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_CompactRaidFrames'))
        assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitFrame'))
        assert(C_AddOns.IsAddOnLoaded('Blizzard_AuraContainer'))
        assert(CompactRaidFrameContainer and TargetFrame)
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('GROUP_ROSTER_UPDATE')
        listener:RegisterEvent('UNIT_AURA')
        local secureListener = CreateFrame('Frame')
        secureListener:RegisterEvent('UNIT_AURA')
        secureListener:SetScript('OnEvent', function() secureAuraEvent = issecure() end)
        local function onEvent() addonEventTainted = not issecure() end
        local function onUpdate(self) addonUpdateTainted = not issecure(); self:SetScript('OnUpdate', nil) end
        debug.setobjecttaint(onEvent, 'I13TaintTest')
        debug.setobjecttaint(onUpdate, 'I13TaintTest')
        listener:SetScript('OnEvent', onEvent)
        listener:SetScript('OnUpdate', onUpdate)
        local function runTest()
            assert(not issecure(), 'test caller must be addon-tainted')
            A_Admin.SetManualClock(100)
            A_Admin.SetPartySize(0)
            A_Admin.SetPartySize(1)
            A_Admin.SetPartyMember(1, 'I13Member', 1, 80)
            A_Admin.AddBuff(21562, 'Test buff', 135987, 60, 1)
            A_Admin.AdvanceTime(0.1)
            assert(not issecure(), 'caller taint must be restored')
        end
        debug.setobjecttaint(runTest, 'I13TaintTest')
        assert(securecall(pcall, runTest))
        assert(secureAuraEvent, 'native aura dispatch must not inherit addon taint')
        assert(addonEventTainted, 'addon event handler must remain tainted')
        assert(addonUpdateTainted, 'addon OnUpdate handler must remain tainted')
        assert(UnitName('party1') == 'I13Member', 'party state must update')
        local memberUpdated = false
        for _, member in ipairs(CompactPartyFrame.memberUnitFrames) do
            if member.unit == 'party1' and member.name:GetText() == 'I13Member' then
                memberUpdated = true
            end
        end
        assert(memberUpdated, 'original compact party frame must display the member')
        assert(C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL'), 'aura must update')
    "#).unwrap();
    let after = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert_eq!(after, before, "admin dispatch added Lua errors");
}

#[test]
fn buff_caster_controls_aura_ownership() {
    let probe = r#"
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, 'Caster', 1, 80)
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(21562, 'Test buff', 135987, 60, 1, 'party1')
        local aura = C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL')
        assert(aura.sourceUnit == 'party1', 'recorded source projection (R88h269)')
        assert(aura.isFromPlayerOrPlayerPet == false, 'player ownership')
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(21562, 'Test buff', 135987, 60, 1)
        aura = C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL')
        assert(aura.sourceUnit == 'player' and aura.isFromPlayerOrPlayerPet)
    "#;
    WowLuaEnv::new().unwrap().eval::<()>(probe).unwrap();
}

/// Wrath `FrameXML/BuffFrame.lua:125` reads `name, rank, texture, count, debuffType, duration,
/// expirationTime, unitCaster, ...`; the other Classic clients have no `rank`.
#[cfg(not(modern_retail_api))]
#[test]
fn unit_buff_gives_the_caster() {
    let index = if cfg!(feature = "client-wrath") { 8 } else { 7 };
    WowLuaEnv::new()
        .unwrap()
        .exec(&format!(
            r#"
            A_Admin.SetPartySize(1)
            A_Admin.SetPartyMember(1, 'Caster', 1, 80)
            A_Admin.ClearBuffs()
            A_Admin.AddBuff(21562, 'Test buff', 135987, 60, 1, 'party1')
            assert(select({index}, UnitBuff('player', 1)) == 'party1')
            "#
        ))
        .unwrap();
}

#[test]
fn replacing_seeded_party_member_clears_auras() {
    WowLuaEnv::new()
        .unwrap()
        .eval::<()>(
            r#"
        A_Admin.SetPartySize(2)
        local seen = false
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UNIT_AURA')
        listener:SetScript('OnEvent', function(_, _, unit)
            if unit == 'party1' then
                seen = C_UnitAuras.GetAuraDataByIndex('party1', 1, 'HELPFUL') == nil
            end
        end)
        A_Admin.SetPartyMember(1, 'Replacement', 1, 80)
        assert(seen, 'replacement must dispatch UNIT_AURA after clearing')
        assert(C_UnitAuras.GetAuraDataByIndex('party1', 1, 'HELPFUL') == nil, 'old buff remains')
        assert(C_UnitAuras.GetAuraDataByIndex('party1', 1, 'HARMFUL') == nil, 'old debuff remains')
    "#,
        )
        .unwrap();
}

/// Retail publishes `IsPlayerSpell` only from its owner,
/// Blizzard_DeprecatedSpellBook/Deprecated_SpellBook.lua:10-13.
#[cfg(not(feature = "client-wrath"))]
fn spell_membership_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let ui = crate::common::panel_fixtures::blizzard_ui_dir();
    crate::common::load_required_blizzard_addon(&env, &ui, "Blizzard_DeprecatedSpellBook");
    env
}

/// 3.3.5 has `IsSpellKnown` only.
#[cfg(feature = "client-wrath")]
#[test]
fn admin_spell_membership_is_consistent() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local id = 9876543
        assert(not IsSpellKnown(id))
        A_Admin.LearnSpell(id)
        assert(IsSpellKnown(id))
        A_Admin.UnlearnSpell(id)
        assert(not IsSpellKnown(id))
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn admin_spell_membership_is_consistent() {
    let env = spell_membership_env();
    env.exec(
        r#"
        local id = 9876543
        assert(not IsSpellKnown(id) and not IsPlayerSpell(id))
        assert(not C_SpellBook.IsSpellKnown(id) and not C_SpellBook.IsSpellKnownOrInSpellBook(id))
        A_Admin.LearnSpell(id)
        assert(IsSpellKnown(id) and IsPlayerSpell(id), 'legacy spell queries')
        assert(C_SpellBook.IsSpellKnown(id), 'spellbook known')
        assert(C_SpellBook.IsSpellKnownOrInSpellBook(id), 'spellbook membership')
        A_Admin.UnlearnSpell(id)
        assert(not IsSpellKnown(id) and not IsPlayerSpell(id))
        assert(not C_SpellBook.IsSpellKnown(id) and not C_SpellBook.IsSpellKnownOrInSpellBook(id))
    "#,
    )
    .unwrap();
}

#[test]
fn admin_events_expose_new_state() {
    WowLuaEnv::new().unwrap().eval::<()>(r#"
        local events = {}
        local frame = CreateFrame('Frame')
        for _, e in ipairs({'PLAYER_REGEN_DISABLED','PLAYER_REGEN_ENABLED','PLAYER_TARGET_CHANGED','UNIT_MAXHEALTH','UNIT_HEALTH'}) do frame:RegisterEvent(e) end
        frame:SetScript('OnEvent', function(_, e, unit)
            events[#events+1] = {e, unit, unit and UnitHealth(unit), unit and UnitHealthMax(unit), UnitExists('target'), UnitAffectingCombat('player')}
        end)
        A_Admin.SetInCombat(true)
        assert(events[1][1] == 'PLAYER_REGEN_DISABLED' and events[1][6], 'combat event')
        A_Admin.SetInCombat(false)
        assert(events[2][1] == 'PLAYER_REGEN_ENABLED' and not events[2][6], 'combat exit')
        A_Admin.SetTarget('Enemy', 80, 1, true)
        assert(events[3][1] == 'PLAYER_TARGET_CHANGED' and events[3][5], 'target event')
        A_Admin.SetPlayerHealth(12, 123)
        assert(events[4][1] == 'UNIT_HEALTH' and events[4][2] == 'player' and events[4][3] == 12 and events[4][4] == 123)
        assert(events[5][1] == 'UNIT_MAXHEALTH' and events[5][2] == 'player')
        A_Admin.SetTargetHealth(23, 234)
        assert(events[6][1] == 'UNIT_HEALTH' and events[6][2] == 'target' and events[6][3] == 23)
        assert(events[7][1] == 'UNIT_MAXHEALTH' and events[7][2] == 'target')
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, 'Member', 1, 80)
        A_Admin.SetPartyMemberHealth(1, 34, 345)
        assert(events[8][1] == 'UNIT_HEALTH' and events[8][2] == 'party1' and events[8][3] == 34)
        assert(events[9][1] == 'UNIT_MAXHEALTH' and events[9][2] == 'party1')
        A_Admin.KillPartyMember(1)
        assert(events[10][1] == 'UNIT_HEALTH' and events[10][2] == 'party1')
        A_Admin.ResPartyMember(1)
        assert(events[11][1] == 'UNIT_HEALTH' and events[11][2] == 'party1')
        A_Admin.ClearTarget()
        assert(events[12][1] == 'PLAYER_TARGET_CHANGED' and not events[12][5])
    "#).unwrap();
}
