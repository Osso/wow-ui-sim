//! Integration tests for the 6 targeting globals migrated off GLOBAL_NIL_STUBS.
//!
//! Covers: TargetUnit, FocusUnit, ClearTarget, TargetLastTarget,
//! TargetNearestFriend, TargetNearestEnemy.

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
#[test]
fn panel_addons_load_narration_before_shared_xml_consumes_its_slider_mixin() {
    let ui = crate::common::panel_fixtures::blizzard_ui_dir();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::panel_fixtures::load_panel_addons(&env);

    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    for error in &errors {
        eprintln!("panel addon Lua error: {error}");
    }

    let (narration_loaded, formatter_published): (bool, bool) = env
        .eval(
            r#"return C_AddOns.IsAddOnLoaded("Blizzard_Narration"),
                type(NarrationSliderMixin) == "table"
                and type(NarrationSliderMixin.SetNarrationValueFormatter) == "function""#,
        )
        .expect("narration dependency probe should return");
    assert!(
        narration_loaded && formatter_published,
        "SharedXML requires the loaded Narration slider formatter publisher; baseline Lua errors: {errors:#?}",
    );
    assert!(
        !errors
            .iter()
            .any(|error| error.contains("SetNarrationValueFormatter")),
        "SharedXML must not initialize a slider before its Narration formatter is available; baseline Lua errors: {errors:#?}",
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn panel_addons_initialize_target_frame_private_aura_groups() {
    let ui = crate::common::panel_fixtures::blizzard_ui_dir();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::panel_fixtures::load_panel_addons(&env);

    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    for error in &errors {
        eprintln!("panel addon Lua error: {error}");
    }

    let (loaded, public_util, secure_util, private_onload_secure, aura_exists, buffs, debuffs): (
        bool,
        String,
        String,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local secure = __secureenv
            local mixin = secure and secure.TargetFrameAuraContainerPrivateMixin
            local onload = mixin and mixin.OnLoad
            local aura = TargetFrame and TargetFrame.TargetFrameContent
                and TargetFrame.TargetFrameContent.TargetFrameContentContextual
                and TargetFrame.TargetFrameContent.TargetFrameContentContextual.Auras
            local private = aura and (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(aura)
            return C_AddOns.IsAddOnLoaded("Blizzard_AuraContainer"),
                type(AuraContainerUtil),
                type(secure and secure.AuraContainerUtil),
                type(onload) == "function" and getfenv(onload) == secure,
                aura ~= nil,
                private ~= nil and private.buffAuraGroup ~= nil,
                private ~= nil and private.debuffAuraGroup ~= nil
            "#,
        )
        .expect("target aura state should be introspectable after panel loading");
    eprintln!(
        "target aura diagnostics: Blizzard_AuraContainer loaded={loaded}, public AuraContainerUtil={public_util}, secure AuraContainerUtil={secure_util}, private OnLoad secure env={private_onload_secure}, aura exists={aura_exists}, buff group={buffs}, debuff group={debuffs}"
    );
    assert!(
        aura_exists,
        "TargetFrame contextual Auras missing; Lua errors: {errors:#?}"
    );
    assert!(
        buffs && debuffs,
        "TargetFrame aura OnLoad must initialize both private groups; Lua errors: {errors:#?}",
    );
    assert_eq!(
        public_util, "nil",
        "private aura utilities must not leak into _G"
    );
    assert_eq!(
        secure_util, "table",
        "private aura utilities must remain secure"
    );
}

/// `TargetFrame.lua:253`: a lost target has a sound, a lost soft target has none.
#[cfg(feature = "client-retail")]
#[test]
fn the_stock_target_frame_closes_without_a_sound_for_a_loose_target() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        local lost = 0
        hooksecurefunc("PlaySound", function(kit)
            if kit == SOUNDKIT.INTERFACE_SOUND_LOST_TARGET_UNIT then lost = lost + 1 end
        end)
        A_Admin.SetTarget("Boss", 63, 1, true)
        A_Admin.SetTargetLoose(true)
        assert(IsTargetLoose() and TargetFrame:IsShown())
        TargetFrame:Hide()
        assert(lost == 0, "loose: " .. lost)
        TargetFrame:Show()
        TargetUnit("player")
        assert(not IsTargetLoose())
        TargetFrame:Hide()
        assert(lost == 1, "chosen: " .. lost)
        "#,
    )
    .unwrap();
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ── TargetUnit ────────────────────────────────────────────────────────────────

#[test]
fn target_unit_target_token_round_trips_via_unit_exists() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            TargetUnit("target")
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(
        exists,
        "UnitExists('target') should be true after TargetUnit"
    );
}

#[test]
fn target_unit_player_token_sets_player_as_target() {
    let env = env();
    let is_player: bool = env
        .eval(
            r#"
            TargetUnit("player")
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(is_player);
}

#[test]
fn target_unit_unknown_token_is_silent_noop() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            TargetUnit("nonexistent_unit_xyz")
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(!exists);
}

#[test]
fn target_unit_enemy1_falls_back_to_default_enemy() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            TargetUnit("enemy1")
            return UnitName("target")
            "#,
        )
        .unwrap();
    assert_eq!(name, "Hogger");
}

#[test]
fn target_unit_does_not_crash_and_target_exists() {
    // Smoke test: TargetUnit against an existing target token doesn't crash
    // and the target is still set afterwards.
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            TargetUnit("target")
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(exists);
}

// ── FocusUnit ─────────────────────────────────────────────────────────────────

#[test]
fn focus_unit_focus_token_round_trips_via_unit_exists() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            A_Admin.SetFocus("Tank", 80, 2, false)
            FocusUnit("focus")
            return UnitExists("focus")
            "#,
        )
        .unwrap();
    assert!(exists, "UnitExists('focus') should be true after FocusUnit");
}

#[test]
fn focus_unit_player_token_sets_player_as_focus() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            FocusUnit("player")
            return UnitExists("focus")
            "#,
        )
        .unwrap();
    assert!(exists);
}

#[test]
fn focus_unit_unknown_token_leaves_focus_empty() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            FocusUnit("nonexistent_unit_xyz")
            return UnitExists("focus")
            "#,
        )
        .unwrap();
    assert!(!exists);
}

// ── ClearTarget ───────────────────────────────────────────────────────────────

#[test]
fn clear_target_removes_current_target() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            ClearTarget()
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(!exists, "ClearTarget should remove target");
}

#[test]
fn clear_target_returns_true_when_existing_target_is_cleared() {
    let env = env();
    let cleared: bool = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            return ClearTarget()
            "#,
        )
        .unwrap();
    assert!(cleared);
}

#[test]
fn clear_target_returns_false_when_no_target_exists() {
    let env = env();
    let cleared: bool = env.eval("return ClearTarget()").unwrap();
    assert!(!cleared);
}

// ── TargetLastTarget ──────────────────────────────────────────────────────────

#[test]
fn target_last_target_swaps_after_clear_target() {
    let env = env();
    let (before, after): (bool, bool) = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            -- Current: Boss. No previous yet.
            ClearTarget()
            -- Current: none. Previous: Boss.
            local before = UnitExists("target")  -- false
            TargetLastTarget()
            -- Current: Boss again. Previous: none.
            local after = UnitExists("target")   -- true
            return before, after
            "#,
        )
        .unwrap();
    assert!(!before, "target should be gone after ClearTarget");
    assert!(after, "TargetLastTarget should restore previous target");
}

#[test]
fn target_last_target_no_previous_is_noop() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            TargetLastTarget()
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(!exists);
}

#[test]
fn target_unit_snapshots_previous_target() {
    let env = env();
    let name_after_swap: String = env
        .eval(
            r#"
            A_Admin.SetTarget("Alpha", 63, 1, true)
            A_Admin.SetTarget("Beta", 60, 1, true)
            -- Now target both sequentially via TargetUnit
            TargetUnit("target")   -- current=Beta, previous=Beta (no-op replay)
            ClearTarget()          -- current=nil, previous=Beta
            TargetLastTarget()     -- current=Beta
            return UnitName("target")
            "#,
        )
        .unwrap();
    assert_eq!(name_after_swap, "Beta");
}

// ── TargetNearestFriend ───────────────────────────────────────────────────────

#[test]
fn target_nearest_friend_picks_first_party_member() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            A_Admin.SetPartySize(2)
            A_Admin.SetPartyMember(1, "Healer", 5, 80)
            A_Admin.SetPartyMember(2, "Tank", 2, 80)
            TargetNearestFriend()
            return UnitName("target")
            "#,
        )
        .unwrap();
    assert_eq!(name, "Healer", "should pick first party member");
}

#[test]
fn target_nearest_friend_noop_when_no_party() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            TargetNearestFriend()
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(!exists);
}

// ── TargetNearestEnemy ────────────────────────────────────────────────────────

#[test]
fn target_nearest_enemy_noop_on_empty_pool() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            TargetNearestEnemy()
            return UnitExists("target")
            "#,
        )
        .unwrap();
    assert!(!exists, "empty enemy pool should be a no-op");
}

#[test]
fn target_nearest_enemy_picks_first_after_admin_seeding() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            A_Admin.SetEnemyPool(
                {name="Kyveza", level=63, class_index=1},
                {name="Minion",  level=60, class_index=1}
            )
            TargetNearestEnemy()
            return UnitName("target")
            "#,
        )
        .unwrap();
    assert_eq!(name, "Kyveza", "should pick first enemy pool entry");
}

#[test]
fn target_nearest_enemy_enemy_pool_is_replaceable() {
    let env = env();
    let (first, second): (String, String) = env
        .eval(
            r#"
            A_Admin.SetEnemyPool({name="Alpha", level=63, class_index=1})
            TargetNearestEnemy()
            local first = UnitName("target")

            ClearTarget()
            A_Admin.SetEnemyPool({name="Beta", level=60, class_index=1})
            TargetNearestEnemy()
            local second = UnitName("target")
            return first, second
            "#,
        )
        .unwrap();
    assert_eq!(first, "Alpha");
    assert_eq!(second, "Beta");
}

#[cfg(feature = "client-retail")]
#[test]
fn unit_is_interactable_reads_supplied_target_state() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetTarget("Talker", 60, 1, false)
        A_Admin.SetTargetInteractable(true)
        assert(UnitIsInteractable("target"))
        A_Admin.SetTargetInteractable(false)
        assert(not UnitIsInteractable("target"))
        A_Admin.ClearTarget()
        assert(not UnitIsInteractable("target"))
        "#,
    )
    .expect("Retail UnitIsInteractable should query supplied target state");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn raid_target_icons_update_real_blizzard_target_frame_consumer() {
    crate::common::with_timeout(90, || {
        crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
            &["Blizzard_UnitFrame"],
            &[],
            |env, _loaded| {
                // Exercise the complete Lua consumer, not historical XML construction.
                let addons = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(
                    std::path::Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")),
                );
                let source = std::fs::read_to_string(
                    addons.join("Blizzard_UnitFrame/Mainline/TargetFrame.lua"),
                )
                .expect("cached Blizzard TargetFrame Lua consumer");
                env.exec(&source)
                    .expect("unmodified TargetFrame Lua consumer loads");
                env.exec(
                    r#"
                    assert(type(TargetFrameMixin.OnEvent) == "function")
                    assert(type(TargetFrameMixin.UpdateRaidTargetIcon) == "function")
                    A_Admin.SetEnemyPool({name="IconAlpha"}, {name="IconBeta"})
                    TargetUnit("enemy1")
                    local firstGuid = UnitGUID("target")

                    local frame = CreateFrame("Frame", nil, UIParent)
                    Mixin(frame, TargetFrameMixin)
                    frame.unit = "target"
                    frame.TargetFrameContent = CreateFrame("Frame", nil, frame)
                    local content = frame.TargetFrameContent
                    content.TargetFrameContentContextual = CreateFrame("Frame", nil, content)
                    local contextual = content.TargetFrameContentContextual
                    contextual.RaidTargetIcon = contextual:CreateTexture(nil, "OVERLAY")
                    local icon = contextual.RaidTargetIcon
                    icon:SetTexture("Interface\\TargetingFrame\\UI-RaidTargetingIcons")
                    frame:SetScript("OnEvent", TargetFrameMixin.OnEvent)
                    frame:RegisterEvent("RAID_TARGET_UPDATE")

                    local observed = {}
                    frame:HookScript("OnEvent", function(self, event)
                        assert(event == "RAID_TARGET_UPDATE")
                        observed[#observed + 1] = {
                            index = GetRaidTargetIndex(self.unit),
                            shown = icon:IsShown(),
                            coords = {icon:GetTexCoord()},
                        }
                    end)
                    local function assert_icon(index, eventCount)
                        assert(#observed == eventCount, "missing or duplicate icon event")
                        local last = observed[eventCount]
                        assert(last.index == index, "event saw stale unit state")
                        assert(last.shown == (index ~= nil), "vendor icon visibility")
                        assert(GetRaidTargetIndex("target") == index)
                        assert(icon:IsShown() == (index ~= nil))
                        if index then
                            local expected = index == 1
                                and {0, 0, 0, 0.25, 0.25, 0, 0.25, 0.25}
                                or {0.75, 0.25, 0.75, 0.5, 1, 0.25, 1, 0.5}
                            assert(#last.coords == 8)
                            for i, value in ipairs(expected) do
                                assert(last.coords[i] == value, "vendor sprite coordinate " .. i)
                            end
                        end
                    end

                    SetRaidTarget("target", 1)
                    assert_icon(1, 1)
                    SetRaidTarget("target", 8)
                    assert_icon(8, 2)
                    SetRaidTarget("target", 0)
                    assert_icon(nil, 3)

                    SetRaidTargetIcon("target", 1)
                    assert_icon(1, 4)
                    SetRaidTargetIcon("target", 1)
                    assert_icon(nil, 5)
                    SetRaidTarget("target", 8)
                    assert_icon(8, 6)

                    TargetUnit("enemy2")
                    assert(UnitGUID("target") ~= firstGuid, "fixture needs distinct identities")
                    frame:UpdateRaidTargetIcon()
                    assert(GetRaidTargetIndex("target") == nil and not icon:IsShown())
                    SetRaidTarget("target", 1)
                    assert_icon(1, 7)
                    TargetUnit("enemy1")
                    assert(UnitGUID("target") == firstGuid)
                    frame:UpdateRaidTargetIcon()
                    assert(GetRaidTargetIndex("target") == 8 and icon:IsShown())
                    local coords = {icon:GetTexCoord()}
                    assert(coords[1] == 0.75 and coords[2] == 0.25)
                    assert(coords[7] == 1 and coords[8] == 0.5)
                    frame:UnregisterAllEvents()
                    "#,
                )
                .expect("real TargetFrame event handler consumes assigned unit raid icons");
            },
        );
    });
}

#[test]
fn raid_target_icons_assign_move_replace_and_clear() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        assert(GetRaidTargetIndex('player') == nil)
        assert(select('#', GetRaidTargetIndex('player')) == 1)
        assert(select('#', SetRaidTarget('player', 8)) == 0)
        assert(GetRaidTargetIndex('self') == 8)
        SetRaidTarget('party1', 7)
        assert(GetRaidTargetIndex('player') == 8)
        assert(GetRaidTargetIndex('party1') == 7)
        SetRaidTargetIcon('party1', 8)
        assert(GetRaidTargetIndex('player') == nil)
        assert(GetRaidTargetIndex('party1') == 8)
        SetRaidTarget('party2', 7)
        assert(GetRaidTargetIndex('party2') == 7)
        SetRaidTarget('party1', 0)
        assert(GetRaidTargetIndex('party1') == nil)
        assert(GetRaidTargetIndex('party2') == 7)
        for index = 1, 8 do
            SetRaidTarget('player', index)
            assert(GetRaidTargetIndex('player') == index)
        end
        SetRaidTarget('player', 0)
        assert(GetRaidTargetIndex('player') == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn raid_target_icons_follow_guid_aliases_not_target_slots() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        TargetUnit('player')
        assert(UnitGUID('target') == UnitGUID('player'), 'player snapshot GUID')
        SetRaidTarget('target', 1)
        TargetUnit('party1')
        assert(UnitGUID('target') == UnitGUID('party1'), 'party1 snapshot GUID')
        assert(UnitGUID('target') ~= UnitGUID('player'), 'distinct player and party GUIDs')
        FocusUnit('target')
        SetRaidTarget('FOCUS', 2)
        assert(GetRaidTargetIndex('party1') == 2)
        assert(GetRaidTargetIndex('target') == 2)
        assert(GetRaidTargetIndex('player') == 1)
        TargetUnit('party2')
        assert(UnitGUID('target') == UnitGUID('party2'), 'party2 snapshot GUID')
        assert(GetRaidTargetIndex('target') == nil)
        assert(GetRaidTargetIndex('focus') == 2)
        SetRaidTarget('target', 3)
        TargetNearestFriend()
        assert(UnitGUID('target') == UnitGUID('party1'), 'nearest friend snapshot GUID')
        assert(GetRaidTargetIndex('target') == 2)
        TargetUnit('enemy1')
        SetRaidTarget('target', 4)
        ClearTarget()
        assert(GetRaidTargetIndex('target') == nil)
        TargetUnit('enemy1')
        assert(GetRaidTargetIndex('target') == 4)
        assert(GetRaidTargetIndex('party2') == 3)
    "#,
    )
    .unwrap();
}

#[test]
fn raid_target_icons_reject_invalid_indices_without_side_effects() {
    let env = env();
    event_log::install(&env);
    env.exec("SetRaidTarget('player', 5)").unwrap();
    assert_eq!(event_log::take(&env), ["RAID_TARGET_UPDATE"]);
    env.exec(r#"
        raidIconEvents = 0
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('RAID_TARGET_UPDATE')
        frame:SetScript('OnEvent', function() raidIconEvents = raidIconEvents + 1 end)
        local invalid = {false, true, '2', 'bad', {}, function() end, -1, 9, 1.5, 0/0, math.huge, -math.huge}
        for _, value in ipairs(invalid) do
            assert(not pcall(SetRaidTarget, 'player', value), 'invalid index accepted')
            assert(GetRaidTargetIndex('player') == 5, 'invalid input changed icon')
        end
        assert(not pcall(SetRaidTarget, 'player'))
        assert(not pcall(SetRaidTarget, 'player', nil))
        assert(raidIconEvents == 0)
    "#).unwrap();
    env.process_timers().unwrap();
    assert!(event_log::take(&env).is_empty());
    assert_eq!(env.eval::<i64>("return raidIconEvents").unwrap(), 0);
    assert_eq!(
        env.eval::<i64>("return GetRaidTargetIndex('player')")
            .unwrap(),
        5
    );
}

#[test]
fn raid_target_icons_record_and_notify_after_mutation() {
    let env = env();
    env.exec(
        r#"
        raidIconEvents = 0
        raidIconObserved = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('RAID_TARGET_UPDATE')
        frame:SetScript('OnEvent', function(_, event, ...)
            assert(event == 'RAID_TARGET_UPDATE' and select('#', ...) == 0)
            raidIconEvents = raidIconEvents + 1
            raidIconObserved[raidIconEvents] = GetRaidTargetIndex('player') or 0
        end)
        SetRaidTarget('player', 6)
        assert(raidIconEvents == 1 and raidIconObserved[1] == 6)
        SetRaidTarget('player', 6)
        assert(raidIconEvents == 2 and raidIconObserved[2] == 6)
        SetRaidTarget('player', 0)
        assert(raidIconEvents == 3 and raidIconObserved[3] == 0)
        assert(select('#', SetRaidTarget(nil)) == 0)
        assert(select('#', SetRaidTarget('unknown', {})) == 0)
        assert(select('#', SetRaidTarget('target')) == 0)
        assert(GetRaidTargetIndex(nil) == nil and GetRaidTargetIndex('unknown') == nil)
        assert(select('#', GetRaidTargetIndex(nil)) == 1)
        assert(raidIconEvents == 3)
    "#,
    )
    .unwrap();
    // No second copy arrives with the next timer pass.
    env.process_timers().unwrap();
    assert_eq!(env.eval::<i64>("return raidIconEvents").unwrap(), 3);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn target_priority_highlight_preserves_selection_and_releases_request() {
    let env = env();
    env.exec("TargetUnit('player'); local guid=UnitGUID('target'); assert(select('#', TargetPriorityHighlightStart(true))==0 and UnitGUID('target')==guid)").unwrap();
    assert_priority_request(&env, true, true, true);
    env.exec("local guid=UnitGUID('target'); assert(select('#', TargetPriorityHighlightEnd())==0 and UnitGUID('target')==guid)").unwrap();
    assert_priority_request(&env, true, true, false);
    env.exec("ClearTarget(); assert(select('#', TargetPriorityHighlightStart())==0 and UnitGUID('target')==nil)").unwrap();
    assert_priority_request(&env, false, false, true);
    env.exec("TargetPriorityHighlightEnd(); assert(UnitGUID('target')==nil)")
        .unwrap();
    assert_priority_request(&env, false, false, false);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_priority_request(env: &WowLuaEnv, delay: bool, has_target: bool, active: bool) {
    let sim = env.state().borrow();
    let held = &sim.target_priority_highlight;
    assert_eq!(held.active, active);
    assert_eq!(held.use_start_delay, delay);
    assert_eq!(held.deadline, None);
    assert_eq!(
        held.saved_guid.as_deref(),
        sim.current_target
            .as_ref()
            .map(|target| target.guid.as_str())
    );
    assert_eq!(held.saved_guid.is_some(), has_target);
}

// ── TargetNearest ─────────────────────────────────────────────────────────────

#[test]
fn target_nearest_cycles_through_enemies_and_party_members() {
    let env = env();
    env.exec(
        r##"
        TargetNearest()
        assert(not UnitExists("target"), "no candidate")
        A_Admin.SetEnemyPool({name="Kyveza", level=63, class_index=1})
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, "Healer", 5, 80)
        local seen = {}
        for step = 1, 2 do
            assert(select("#", TargetNearest()) == 0)
            seen[step] = UnitName("target")
        end
        assert(seen[1] == "Kyveza" and seen[2] == "Healer", table.concat(seen, " "))
        TargetNearest(0)
        assert(UnitName("target") == "Kyveza", "zero counts as true")
        A_Admin.SetEnemyPool()
        A_Admin.SetPartySize(0)
        TargetNearest()
        assert(UnitName("target") == "Kyveza", "a miss keeps the target")
        "##,
    )
    .unwrap();
}

/// See `docs/specs/soft-targets.md`.
#[cfg(modern_retail_api)]
mod soft_targets {
    use super::env;

    const SETUP: &str = r##"
        A_Admin.SetPartySize(1)
        ClearTarget()
        for _, kind in ipairs({ "Enemy", "Friend", "Interact" }) do
            C_CVar.SetCVar("SoftTarget" .. kind, "2")
        end
        C_CVar.SetCVar("SoftTargetForce", "0")
        seen = {}
        local watcher = CreateFrame("Frame")
        for _, event in ipairs({ "PLAYER_TARGET_CHANGED", "PLAYER_SOFT_ENEMY_CHANGED",
                                 "PLAYER_SOFT_FRIEND_CHANGED", "PLAYER_SOFT_INTERACT_CHANGED" }) do
            watcher:RegisterEvent(event)
        end
        watcher:SetScript("OnEvent", function(_, event, ...)
            local short = event:gsub("PLAYER_", ""):gsub("_CHANGED", "")
            seen[#seen + 1] = short .. select("#", ...)
            lastOld, lastNew = ...
        end)
        function expectEvents(wanted)
            local found = table.concat(seen, " ")
            assert(found == wanted, found)
            seen = {}
        end
    "##;

    fn run(body: &str) {
        let env = env();
        env.exec(SETUP).expect("soft target setup");
        env.exec(body).expect("soft targets");
    }

    #[test]
    fn a_refresh_selects_three_units_and_tells_only_the_changes() {
        run(r#"
            A_Admin.SetSoftTargets("enemy1", "party1", "party1")
            expectEvents("SOFT_INTERACT2 SOFT_ENEMY0 SOFT_FRIEND0")
            assert(UnitIsUnit("softfriend", "party1") and UnitIsUnit("softinteract", "party1"))
            assert(UnitExists("softenemy") and UnitName("softenemy") == "Hogger")
            assert(UnitCanAttack("player", "softenemy"))
            assert(not UnitExists("target") and not UnitExists("softtarget"))
            A_Admin.SetSoftTargets("enemy1", "party1", nil)
            assert(lastOld == UnitGUID("party1") and lastNew == nil)
            expectEvents("SOFT_INTERACT2")
            A_Admin.SetSoftTargets("party1", "enemy1", nil)
            expectEvents("SOFT_ENEMY0 SOFT_FRIEND0")
            assert(not UnitExists("softenemy") and not UnitExists("softfriend"))
        "#);
    }

    #[test]
    fn the_settings_allow_a_kind_for_the_input_device() {
        run(r#"
            C_CVar.SetCVar("SoftTargetEnemy", "1")
            A_Admin.SetSoftTargets("enemy1", "party1", nil)
            assert(not UnitExists("softenemy") and UnitExists("softfriend"))
            A_Admin.SetUsingGamepad(true)
            A_Admin.SetSoftTargets("enemy1", "party1", nil)
            assert(UnitExists("softenemy") and not UnitExists("softfriend"))
            A_Admin.SetUsingGamepad(false)
            C_CVar.SetCVar("SoftTargetWithLocked", "0")
            TargetUnit("party1")
            A_Admin.SetSoftTargets(nil, "party1", nil)
            assert(not UnitExists("softfriend"))
        "#);
    }

    #[test]
    fn a_forced_soft_target_is_loose_until_the_player_chooses_it() {
        run(r#"
            C_CVar.SetCVar("SoftTargetForce", "3")
            A_Admin.SetSoftTargets("enemy1", "party1", nil)
            expectEvents("TARGET0 SOFT_ENEMY0 SOFT_FRIEND0")
            assert(IsTargetLoose() and UnitName("target") == "Hogger")
            assert(UnitCanAttack("player", "softenemy"))
            assert(UnitHealth("softenemy") == UnitHealth("target"))
            TargetToggle()
            assert(not IsTargetLoose() and UnitName("target") == "Hogger")
            TargetUnit("softfriend")
            assert(not IsTargetLoose() and UnitIsUnit("target", "party1"))
            A_Admin.SetSoftTargets("enemy1", nil, nil)
            assert(UnitIsUnit("target", "party1"))
            TargetToggle()
            assert(UnitName("target") == "Hogger")
        "#);
    }
}
