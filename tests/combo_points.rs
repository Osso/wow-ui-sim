//! Target-bound Forever combo points; native lifecycle choices remain simulator guesses.
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_two_targets() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec("TargetUnit('enemy1')").unwrap();
    {
        let mut state = env.state().borrow_mut();
        let mut first = state.current_target.clone().unwrap();
        first.guid = "Creature-0-0-0-0-448-000101".into();
        let mut second = first.clone();
        second.name = "Second enemy".into();
        second.guid = "Creature-0-0-0-0-448-000102".into();
        state.current_target = Some(first.clone());
        state.enemy_pool = vec![first, second];
    }
    env
}

#[test]
fn combo_points_read_updates_and_zero_from_the_player_power_input() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        assert(select('#', GetComboPoints('player', 'target')) == 1)
        assert(GetComboPoints('player', 'target') == 0)
        for _, count in ipairs({3, 5, 1, 0}) do
            A_Admin.SetPlayerPower(count, 5, Enum.PowerType.ComboPoints)
            assert(GetComboPoints('player', 'target') == count)
            assert(UnitPower('player', Enum.PowerType.ComboPoints) == count)
        end
        A_Admin.SetPlayerPower(4, 5, Enum.PowerType.ComboPoints)
        A_Admin.SetPlayerPower(73, 100, Enum.PowerType.Energy)
        assert(GetComboPoints('player', 'target') == 4)
        assert(UnitPower('player') == 73)
        assert(GetComboPoints('absent', 'target') == 0)
        assert(GetComboPoints('player', 'absent') == 0)
        assert(not pcall(GetComboPoints))
        assert(not pcall(GetComboPoints, 'player'))
        "#,
    )
    .expect("the legacy result follows the existing combo power pool, not primary energy");
}

#[test]
fn combo_points_target_change_does_not_reuse_the_stale_unit_power_snapshot() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
        local seen = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('PLAYER_TARGET_CHANGED')
        frame:SetScript('OnEvent', function()
            seen[#seen + 1] = {
                GetComboPoints('player', 'target'),
                UnitPower('player', Enum.PowerType.ComboPoints),
            }
        end)
        TargetUnit('enemy2')
        assert(#seen == 1)
        assert(seen[1][1] == 0 and seen[1][2] == 3,
            'target-change callback must not display the previous target count')
        assert(GetComboPoints('player', 'enemy1') == 3)
        A_Admin.SetPlayerPower(2, 5, Enum.PowerType.ComboPoints)
        assert(GetComboPoints('player', 'target') == 2)
        assert(GetComboPoints('player', 'enemy1') == 0,
            'a new power input replaces the single target assignment')
        ClearTarget()
        assert(GetComboPoints('player', 'target') == 0)
        assert(UnitPower('player', Enum.PowerType.ComboPoints) == 2)
        "#,
    )
    .expect("target identity changes before the next power update");
}

/// Clean room 403: without game rule 112 the points do not depend on the target.
#[test]
fn combo_points_follow_the_player_without_rule_112() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
        TargetUnit('enemy2')
        assert(GetComboPoints('player', 'target') == 0)
        A_Admin.SetGameRule('SingleTargetComboPoints', nil)
        assert(GetComboPoints('player', 'target') == 3)
        A_Admin.SetGameRule('SingleTargetComboPoints', true)
        assert(GetComboPoints('player', 'target') == 0)
        TargetUnit('enemy1')
        assert(GetComboPoints('player', 'target') == 3)
        "#,
    )
    .unwrap();
}

/// A rogue with Eviscerate on the first slot, energy for it and three combo points on `enemy1`.
fn env_with_finisher() -> WowLuaEnv {
    let env = env_with_two_targets();
    env.exec(
        r#"
        A_Admin.SetPlayerClass(4)
        A_Admin.LearnSpell(2098)
        A_Admin.SetActionSlot(1, 2098)
        A_Admin.SetPlayerPower(100, 100, Enum.PowerType.Energy)
        A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
        EVENTS = {}
        local frame = CreateFrame('Frame')
        for _, event in ipairs({'PLAYER_TARGET_CHANGED', 'ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE',
            'SPELL_UPDATE_USABLE', 'UI_ERROR_MESSAGE', 'UNIT_SPELLCAST_FAILED', 'UNIT_SPELLCAST_SENT'}) do
            frame:RegisterEvent(event)
        end
        frame:SetScript('OnEvent', function(_, event, _, text)
            EVENTS[#EVENTS + 1] = event == 'UI_ERROR_MESSAGE' and text or event
        end)
        function expect_events(...)
            local actual, expected = table.concat(EVENTS, ','), table.concat({...}, ',')
            EVENTS = {}
            assert(actual == expected, actual .. ' is not ' .. expected)
        end
        function expect_usable(usable, short)
            for name, query in pairs({spell = C_Spell.IsSpellUsable, action = C_ActionBar.IsUsableAction}) do
                local a, b = query(name == 'spell' and 2098 or 1)
                assert(a == usable and b == short, name .. ' ' .. tostring(a) .. ' ' .. tostring(b))
            end
        end
        "#,
    )
    .expect("a rogue with a finisher");
    env.fire_on_update(0.016).expect("first refresh");
    env.exec("EVENTS = {}").unwrap();
    env
}

/// Clean room answer 707.
#[test]
fn a_finisher_needs_the_unit_with_the_combo_points() {
    let env = env_with_finisher();
    env.exec(
        r#"
        expect_usable(true, false)
        A_Admin.SetPlayerPower(0, 100, Enum.PowerType.Energy)
        expect_usable(false, true)
        TargetUnit('enemy2')
        expect_usable(false, false)
        A_Admin.SetPlayerPower(100, 100, Enum.PowerType.Energy)
        expect_usable(false, false)
        assert(UnitPower('player', Enum.PowerType.ComboPoints) == 3)
        A_Admin.SetGameRule('SingleTargetComboPoints', nil)
        expect_usable(true, false)
        A_Admin.SetGameRule('SingleTargetComboPoints', true)
        ClearTarget()
        expect_usable(false, false)
        TargetUnit('enemy1')
        expect_usable(true, false)
        "#,
    )
    .expect("usable only on the unit with the points");
    env.fire_on_update(0.016).expect("refresh");
    env.exec("EVENTS = {} TargetUnit('enemy2')").unwrap();
    env.fire_on_update(0.016).expect("refresh");
    env.exec(
        "expect_events('PLAYER_TARGET_CHANGED', 'ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE')",
    )
    .expect("the target change, then the refresh");
}

#[test]
fn a_finisher_on_another_unit_is_refused() {
    let env = env_with_finisher();
    env.exec(
        r#"
        TargetUnit('enemy2')
        EVENTS = {}
        CastSpellByID(2098)
        expect_events(SPELL_FAILED_NO_COMBO_POINTS, 'UNIT_SPELLCAST_FAILED')
        TargetUnit('enemy1')
        EVENTS = {}
        CastSpellByID(2098)
        assert(EVENTS[1] == 'UNIT_SPELLCAST_SENT', EVENTS[1])
        "#,
    )
    .expect("sent only to the unit with the points");
}

#[test]
fn combo_points_compare_target_guids_and_keep_queries_read_only() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        A_Admin.SetPlayerPower(4, 5, Enum.PowerType.ComboPoints)
        FocusUnit('target')
        TargetUnit('enemy2')
        assert(GetComboPoints('player', 'focus') == 4)
        assert(GetComboPoints('player', 'target') == 0)
        TargetUnit('enemy1')
        assert(GetComboPoints('self', 'target') == 4)
        FocusUnit('player')
        assert(GetComboPoints('focus', 'target') == 4)
        A_Admin.SetPlayerPower(0, 5, Enum.PowerType.ComboPoints)
        assert(GetComboPoints('player', 'target') == 0)
        "#,
    )
    .expect("aliases share a GUID and changing selection does not mutate point storage");
}

#[test]
fn combo_points_without_a_target_do_not_attach_to_a_later_selection() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        ClearTarget()
        A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
        assert(GetComboPoints('player', 'target') == 0)
        TargetUnit('enemy1')
        assert(GetComboPoints('player', 'target') == 0)
        assert(UnitPower('player', Enum.PowerType.ComboPoints) == 3)
        A_Admin.SetPlayerPower(2, 5, Enum.PowerType.ComboPoints)
        assert(GetComboPoints('player', 'target') == 2)
        "#,
    )
    .expect("an unassigned snapshot is not implicitly credited to a new target");
}

#[test]
fn combo_points_report_unmodeled_nonplayer_ownership_instead_of_faking_a_count() {
    let env = env_with_two_targets();
    env.exec(
        r#"
        assert(GetComboPoints('target', 'absent') == 0)
        local ok, message = pcall(GetComboPoints, 'target', 'player')
        assert(not ok)
        assert(string.find(message, 'player owner', 1, true), message)
        "#,
    )
    .expect("other resolved units have no modeled combo-point ownership");
}

#[test]
fn combo_points_native_frame_updates_with_the_cvar_enabled() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    env.exec("SetCVar('comboPointLocation', '1')").unwrap();
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_AuraContainer", "Blizzard_UnitFrame"],
        &[],
    );
    env.exec(
        r#"
        assert(ComboFrame and ComboFrame.maxComboPoints)
        assert(ComboFrame:IsEventRegistered('PLAYER_TARGET_CHANGED'))
        TargetUnit('enemy1')
        -- Current pinned Camelot consumer handles events through its mixin;
        -- the superseded ComboFrame_Update/COMBO_FRAME_LAST_NUM_POINTS globals
        -- are not part of this shipped consumer.
        local function filled_points()
            local count = 0
            for _, point in ipairs(ComboFrame.ComboPoints) do
                if point:IsShown() and point.isFull then count = count + 1 end
            end
            return count
        end
        local onEvent = ComboFrame:GetScript('OnEvent')
        assert(type(onEvent) == 'function')
        A_Admin.SetPlayerPower(3, 5, Enum.PowerType.ComboPoints)
        onEvent(ComboFrame, 'PLAYER_ENTERING_WORLD')
        assert(ComboFrame:IsShown())
        assert(filled_points() == 3)
        A_Admin.SetPlayerPower(0, 5, Enum.PowerType.ComboPoints)
        onEvent(ComboFrame, 'PLAYER_ENTERING_WORLD')
        assert(not ComboFrame:IsShown())
        assert(filled_points() == 0)
        "#,
    )
    .expect("unchanged native ComboFrame consumes zero and nonzero modeled values");
    assert!(env.state().borrow().lua_errors.is_empty());
}
