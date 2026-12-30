use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn result_of(code: &str) -> Result<String, String> {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    env.exec(code).map_err(|error| error.to_string())?;
    Ok("ok".to_string())
}

fn lockdown_result_of(code: &str) -> Result<String, String> {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    env.state().borrow_mut().spectating = true;
    env.state().borrow_mut().outgoing_addon_chat_restricted = true;
    env.exec(code).map_err(|error| error.to_string())?;
    Ok("ok".to_string())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_returns_success() {
    let result = result_of(
        r#"
        assert(type(C_Commentator.SendAddonMessage) == "function")
        assert(C_Commentator.SendAddonMessage("CDSyncTR", "1,2,3", "PARTY") == 0)
        assert(C_Commentator.SendAddonMessage("CDSyncTR", "1,2,3") == 0)
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
#[test]
fn commentator_send_addon_message_absent_on_classic() {
    // VERIFIED: Classic declarations omit SendAddonMessage and no
    // runtime-selected loader reaches MessageQueue.lua there.
    let published: bool = env()
        .eval("return rawget(C_Commentator, \"SendAddonMessage\") ~= nil")
        .unwrap();
    assert!(!published);
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_rejects_by_body_semantics() {
    let result = result_of(
        r#"
        assert(not pcall(C_Commentator.SendAddonMessage, nil, "data"))
        assert(not pcall(C_Commentator.SendAddonMessage, "ACE", nil))
        assert(not pcall(C_Commentator.SendAddonMessage))
        assert(not pcall(C_Commentator.SendAddonMessage, true, "data"))
        assert(not pcall(C_Commentator.SendAddonMessage, "ACE", {}))
        assert(not pcall(C_Commentator.SendAddonMessage, function() end, "data"))
        assert(C_Commentator.SendAddonMessage("", "data", "PARTY") == 1)
        assert(C_Commentator.SendAddonMessage(string.rep("p", 16), "data") == 1)
        assert(C_Commentator.SendAddonMessage("ACE", "") == 2)
        assert(C_Commentator.SendAddonMessage(123, 456) == 0)
        assert(C_Commentator.SendAddonMessage(-2e14, "m", "PARTY") == 0)
        assert(C_Commentator.SendAddonMessage("-2e+14", "m", "PARTY") == 0)
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
#[test]
fn commentator_send_addon_message_logged_publishes_at_interface_gate() {
    let result = result_of(
        r#"
        assert(type(C_Commentator.SendAddonMessageLogged) == "function")
        assert(C_Commentator.SendAddonMessageLogged("CDSyncTR", "1,2,3", "PARTY") == 0)
        assert(not pcall(C_Commentator.SendAddonMessageLogged, nil, "data"))
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_lockdown_gate_returns_11() {
    let result = lockdown_result_of(
        r#"
        assert(C_Commentator.SendAddonMessage("ACE", "data", "PARTY") == 11)
        assert(C_Commentator.SendAddonMessage("", "data", "PARTY") == 11)
        assert(not pcall(C_Commentator.SendAddonMessage, nil, "data"))
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
#[test]
fn commentator_send_addon_message_logged_stays_unpublished_below_gate() {
    let env = env();
    let published: bool = env
        .eval("return rawget(C_Commentator, \"SendAddonMessageLogged\") ~= nil")
        .unwrap();
    assert!(!published);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn commentator_calls_outside_a_match_give_the_client_results() {
    env()
        .exec(
            r#"
        local C = C_Commentator
        local function count(...) return select('#', ...) end
        assert(count(C.GetCamera()) == 0)
        assert(count(C.GetNumPlayers(1)) == 0)
        assert(count(C.HasTrackedAuras('player')) == 0)
        assert(count(C.GetSmoothFollowTransitioning()) == 0)
        assert(count(C.EnterInstance()) == 0)
        assert(count(C.GetTimeLeftInMatch()) == 1 and C.GetTimeLeftInMatch() == nil)
        assert(C.GetMatchDuration() == 0)
        assert(C.CanUseCommentatorCheats() == false)
        assert(C.GetTrackedSpellsByUnit('player', 0) == nil)
        assert(not pcall(C.GetMapInfo, 'x'))
        assert(not pcall(C.SetBlocklistedAuras, 1))
        assert(C.GetMoveSpeed == nil)
        "#,
        )
        .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn commentator_match_state_and_tracked_spell_result_without_a_match() {
    env()
        .exec(
            r#"
        local C = C_Commentator
        local spells, result = C.GetTrackedSpellsByUnit('player', 0)
        assert(spells == nil and result == Enum.TrackedSpellsResult.PlayerNotFound)
        local match = C.GetCommentatorMatchDataState()
        assert(match.receivedPlayerInfo == false and #match.requestedPlayerCooldowns == 0)
        "#,
        )
        .unwrap();
}

/// The captures of the classic clients do not have these calls.
#[cfg(classic_client_api)]
#[test]
fn modern_commentator_calls_are_absent_on_the_classic_clients() {
    env()
        .exec(
            r#"
        for _, name in ipairs({'GetCommentatorMatchDataState', 'GetPlayerItemCooldownInfo',
            'GetPlayerItemCooldownInfoByUnit', 'SetBlocklistedItemCooldowns',
            'SetRequestedItemCooldowns', 'SpellUsesItemCharges', 'ZoomIn_Position',
            'ZoomOut_Position'}) do
            assert(C_Commentator[name] == nil, name)
        end
        assert(select('#', C_Commentator.GetTrackedSpellsByUnit('player', 0)) == 1)
        "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn commentator_settings_keep_what_is_set_and_gate_the_spectator_flags() {
    let env = env();
    env.exec(
        r#"
        local C = C_Commentator
        assert(C.GetSpeedFactor() == 1)
        C.SetSpeedFactor(2.5)
        assert(C.GetSpeedFactor() == 2.5)
        assert(C.IsUsingSmartCamera() and not C.IsSmartCameraLocked())
        C.SetSmartCameraLocked(true)
        C.SetUseSmartCamera(true)
        assert(C.IsSmartCameraLocked())
        C.SetUseSmartCamera(false)
        C.SetUseSmartCamera(true)
        assert(not C.IsSmartCameraLocked())
        C.SetCameraCollision(false)
        assert(C.GetCameraCollision())
        "#,
    )
    .unwrap();
    env.state().borrow_mut().spectating = true;
    env.exec(
        r#"
        local C = C_Commentator
        C.SetCameraCollision(false)
        assert(not C.GetCameraCollision())
        assert(C.GetSmoothFollowTransitioning() == false)
        C.SetSmoothFollowTransitioning(true)
        assert(C.GetSmoothFollowTransitioning() == true)
        assert(C.GetNumPlayers(1) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn commentator_directories_announce_their_changes_at_once() {
    env()
        .exec(
            r#"
        local C, log = C_Commentator, {}
        local frame = CreateFrame('Frame')
        for _, event in ipairs({
            'COMMENTATOR_PLAYER_NAME_OVERRIDE_UPDATE', 'COMMENTATOR_TEAM_NAME_UPDATE',
            'COMMENTATOR_HISTORY_FLUSHED', 'COMMENTATOR_TEAMS_SWAPPED', 'COMMENTATOR_RESET_SETTINGS',
        }) do frame:RegisterEvent(event) end
        frame:SetScript('OnEvent', function(_, event, first, second)
            table.insert(log, event:sub(13) .. ':' .. tostring(first) .. ':' .. tostring(second))
        end)
        local function expect(text)
            assert(table.concat(log, ' ') == text, table.concat(log, ' '))
            log = {}
        end
        C.AddPlayerOverrideName('Ann-Realm', 'Ann')
        expect('PLAYER_NAME_OVERRIDE_UPDATE:Ann-Realm:Ann')
        local names = C.GetAllPlayerOverrideNames()
        assert(#names == 1 and names[1].originalName == 'Ann-Realm' and names[1].overrideName == 'Ann')
        C.RemovePlayerOverrideName('Ann-Realm')
        expect('PLAYER_NAME_OVERRIDE_UPDATE:Ann-Realm:nil')
        assert(#C.GetAllPlayerOverrideNames() == 0)
        C.AssignPlayersToTeam({'Ann', 'Bob'}, 'Red')
        C.AssignPlayerToTeam('Bob', 'Blue')
        expect('TEAM_NAME_UPDATE:Red:nil TEAM_NAME_UPDATE:Blue:nil')
        assert(C.FindTeamNameInDirectory({'Eve', 'Bob'}) == 'Blue')
        C.SetSeriesScores('Red', 'Blue', 2, 1)
        assert(C.GetOrCreateSeries('Blue', 'Red').teams[1].score == 2)
        C.FlushCommentatorHistory()
        assert(C.FindTeamNameInDirectory({'Bob'}) == nil)
        C.SwapTeamSides()
        assert(C.AreTeamsSwapped() == true)
        C.ResetSettings()
        expect('HISTORY_FLUSHED:nil:nil TEAMS_SWAPPED:true:nil RESET_SETTINGS:nil:nil')
        "#,
        )
        .unwrap();
}
