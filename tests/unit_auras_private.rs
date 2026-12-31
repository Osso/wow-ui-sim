use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    crate::common::install_private_aura_api_alias(&env);
    env
}

#[cfg(feature = "retail-12-1-0")]
fn blocked_event_env() -> WowLuaEnv {
    let env = env();
    env.exec(
        r#"
        blockedAll, blockedPlayer = {}, {}
        local all = CreateFrame('Frame')
        all:RegisterEvent('UNIT_AURA_BLOCKED')
        all:SetScript('OnEvent', function(_, event, unit, auraID)
            blockedAll[#blockedAll + 1] = { event, unit, auraID }
        end)
        local player = CreateFrame('Frame')
        player:RegisterUnitEvent('UNIT_AURA_BLOCKED', 'player')
        player:SetScript('OnEvent', function(_, event, unit, auraID)
            blockedPlayer[#blockedPlayer + 1] = { event, unit, auraID }
        end)
        assert(not pcall(all.RegisterEvent, all, 'WOWLESS_NOPE'))
    "#,
    )
    .expect("register the documented aura-blocked event");
    env
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn unit_aura_blocked_supports_registered_and_unit_filtered_dispatch() {
    let env = blocked_event_env();
    for (unit, aura_id) in [("player", 92345.0), ("target", 92346.0)] {
        env.fire_event_with_args(
            "UNIT_AURA_BLOCKED",
            &[env.lua_string(unit), rilua::Val::Num(aura_id)],
        )
        .expect("dispatch aura-blocked payload");
    }
    assert_blocked_event_delivery(&env);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn native_unit_event_dispatch_respects_unit_filter() {
    let env = env();
    env.exec(
        r#"
        local allEvents, playerEvents, targetEvents = {}, {}, {}
        local function record(events)
            return function(_, event, unit, castGUID, spellID, castBarID)
                events[#events + 1] = { event, unit, spellID, castGUID, castBarID }
            end
        end
        local all = CreateFrame('Frame')
        all:RegisterEvent('UNIT_SPELLCAST_START')
        all:SetScript('OnEvent', record(allEvents))
        local player = CreateFrame('Frame')
        player:RegisterUnitEvent('UNIT_SPELLCAST_START', 'player')
        player:SetScript('OnEvent', record(playerEvents))
        local target = CreateFrame('Frame')
        target:RegisterUnitEvent('UNIT_SPELLCAST_START', 'target')
        target:SetScript('OnEvent', record(targetEvents))
        local current = C_SpecializationInfo.GetSpecialization()
        assert(C_SpecializationInfo.SetSpecialization(current == 1 and 2 or 1))
        assert(#allEvents == 1 and #playerEvents == 1 and #targetEvents == 0)
        for _, events in ipairs({ allEvents, playerEvents }) do
            assert(events[1][1] == 'UNIT_SPELLCAST_START')
            assert(events[1][2] == 'player' and events[1][3] == 200749)
            assert(events[1][4] == select(7, UnitCastingInfo('player')))
            assert(events[1][5] == select(10, UnitCastingInfo('player')))
        end
    "#,
    )
    .expect("native specialization cast preserves payload and unit filtering");
}

#[cfg(feature = "retail-12-1-0")]
fn assert_blocked_event_delivery(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(#blockedAll == 2 and #blockedPlayer == 1)
        assert(blockedPlayer[1][1] == 'UNIT_AURA_BLOCKED')
        assert(blockedPlayer[1][2] == 'player' and blockedPlayer[1][3] == 92345)
        assert(blockedAll[2][2] == 'target' and blockedAll[2][3] == 92346)
    "#,
    )
    .expect("preserve payload and unit filtering");
}

#[test]
fn private_aura_anchor_callbacks_and_state_are_tracked() {
    let env = env();
    let (
        ids_increment,
        added_callback_ok,
        anchor_list_ok,
        filtered_list_ok,
        removed_callback_ok,
        anchors_after_remove_ok,
    ): (bool, bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            local added = {}
            local removed = {}
            SecurePrivateAuras.SetPrivateAuraAnchorAddedCallback(function(anchorInfo)
                added[#added + 1] = anchorInfo
            end)
            SecurePrivateAuras.SetPrivateAuraAnchorRemovedCallback(function(anchorID)
                removed[#removed + 1] = anchorID
            end)

            local parent = CreateFrame("Frame")
            local anchorID1 = C_UnitAuras.AddPrivateAuraAnchor({
                unitToken = "player",
                auraIndex = 1,
                parent = parent,
            })
            local anchorID2 = C_UnitAuras.AddPrivateAuraAnchor({
                unitToken = "target",
                auraIndex = 2,
                parent = parent,
            })

            local allAnchors = SecurePrivateAuras.GetPrivateAuraAnchors()
            local playerAnchors = SecurePrivateAuras.GetPrivateAuraAnchors("player")

            local removedOk = select('#', C_UnitAuras.RemovePrivateAuraAnchor(anchorID1)) == 0
            local anchorsAfterRemove = SecurePrivateAuras.GetPrivateAuraAnchors()

            return anchorID1 > 0 and anchorID2 > anchorID1,
                   #added == 2 and added[1].anchorID == anchorID1 and added[1].unitToken == "player",
                   #allAnchors == 2 and allAnchors[2].anchorID == anchorID2,
                   #playerAnchors == 1 and playerAnchors[1].anchorID == anchorID1,
                   removedOk and #removed == 1 and removed[1] == anchorID1,
                   #anchorsAfterRemove == 1 and anchorsAfterRemove[1].anchorID == anchorID2
            "#,
        )
        .unwrap();

    assert!(
        ids_increment,
        "anchor IDs should be generated incrementally"
    );
    assert!(
        added_callback_ok,
        "added callback should receive copied anchor info"
    );
    assert!(
        anchor_list_ok,
        "GetPrivateAuraAnchors should return all tracked anchors"
    );
    assert!(
        filtered_list_ok,
        "GetPrivateAuraAnchors(unit) should filter by unit token"
    );
    assert!(
        removed_callback_ok,
        "remove callback should be fired with removed anchor ID"
    );
    assert!(
        anchors_after_remove_ok,
        "removed anchors should no longer appear in tracked state"
    );
}

#[test]
fn the_private_warning_text_frame_is_stored() {
    env()
        .exec(
            r#"
            local warningFrame = CreateFrame("Frame", "UnitAurasPrivateWarningFrame")
            SecurePrivateAuras.SetPrivateWarningTextFrame(warningFrame)
            assert(C_UnitAurasPrivate._state.warningTextFrame == warningFrame)
            "#,
        )
        .unwrap();
}

#[test]
fn private_aura_update_callbacks_do_not_dispatch_plain_functions() {
    let env = env();
    env.exec(
        r#"
        local called = false
        SecurePrivateAuras.AddPrivateAuraUpdateCallback('player', function() called = true end)
        local ok = pcall(A_Admin.TriggerPrivateAuraUpdate, 'player', 'Private', {})
        assert(not ok, 'plain-function callbacks must not be dispatched')
        assert(not called, 'unsupported callback was invoked')
        "#,
    )
    .expect("update dispatch requires a FunctionContainer");
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn private_aura_update_callbacks_and_lookup_queries_are_stateful() {
    let env = env();
    let (update_callback_fired, lookup_data_ok, read_is_copy): (bool, bool, bool) = env
        .eval(
            r#"
            C_UnitAurasPrivate._state.privateAurasByUnit["player"] = {
                { auraInstanceID = 11, spellId = 1001, applications = 1 },
                { auraInstanceID = 22, spellId = 1002, applications = 2 },
            }
            C_UnitAurasPrivate._state.auraDataByUnit["player"] = {
                [11] = { auraInstanceID = 11, spellId = 1001, applications = 1 },
                [22] = { auraInstanceID = 22, spellId = 1002, applications = 2 },
            }

            local callbackCalls = 0
            local sawFullUpdate = false
            SecurePrivateAuras.AddPrivateAuraUpdateCallback("player", C_FunctionContainers.CreateCallback(function(updateInfo)
                callbackCalls = callbackCalls + 1
                sawFullUpdate = updateInfo and updateInfo.isFullUpdate == true
            end))

            local fired = A_Admin.TriggerPrivateAuraUpdate("player", "Private", { isFullUpdate = true })
            local allAuras = SecurePrivateAuras.GetAllPrivateAuras("player")
            local auraByID = SecurePrivateAuras.GetAuraDataByAuraInstanceIDPrivate("player", 11)

            allAuras[1].spellId = 9999
            local secondRead = SecurePrivateAuras.GetAllPrivateAuras("player")

            return fired == 1 and callbackCalls == 1 and sawFullUpdate,
                   #allAuras == 2 and auraByID and auraByID.spellId == 1001,
                   secondRead[1].spellId == 1001
            "#,
        )
        .unwrap();

    assert!(
        update_callback_fired,
        "registered update callbacks should fire for matching unit"
    );
    assert!(
        lookup_data_ok,
        "private aura query methods should read configured unit aura state"
    );
    assert!(
        read_is_copy,
        "GetAllPrivateAuras should return a copy, not mutable internal state"
    );
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn the_dispel_type_setting_reaches_the_registered_callback() {
    let env = env();
    let shown: String = env
        .eval(
            r#"
            local seen = {}
            C_UnitAurasPrivate.SetShowDispelTypeCallback(C_FunctionContainers.CreateCallback(function(show)
                seen[#seen + 1] = tostring(show)
            end))
            C_UnitAuras.TriggerPrivateAuraShowDispelType(true)
            C_UnitAuras.TriggerPrivateAuraShowDispelType(false)
            return table.concat(seen, ",")
            "#,
        )
        .expect("show the dispel type");
    assert_eq!(shown, "true,false");
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn the_applied_sounds_of_a_spell_are_those_of_its_unit() {
    let env = env();
    let sounds: String = env
        .eval(
            r#"
            local function add(unit, spell, file, channel)
                return C_UnitAuras.AddPrivateAuraAppliedSound({
                    unitToken = unit, spellID = spell, soundFileID = file, outputChannel = channel,
                })
            end
            add("player", 1001, 11, "master")
            add("player", 1001, 12)
            add("player", 1002, 13)
            add("party1", 1001, 14)
            local gone = add("player", 1001, 15)
            C_UnitAuras.RemovePrivateAuraAppliedSound(gone)
            local seen = {}
            for _, sound in ipairs(C_UnitAurasPrivate.GetAuraAppliedSoundsForSpell("player", 1001)) do
                seen[#seen + 1] = sound.soundFileID .. ":" .. tostring(sound.outputChannel)
            end
            local none = #C_UnitAurasPrivate.GetAuraAppliedSoundsForSpell("player", 7)
            return table.concat(seen, ",") .. "|" .. none
            "#,
        )
        .expect("read the applied sounds");
    assert_eq!(sounds, "11:master,12:nil|0");
}
