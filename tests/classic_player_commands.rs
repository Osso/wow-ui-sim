//! The PvP flag on all clients; the realm of a unit, auto-equip and the socket panel on the
//! older clients.

#[cfg(classic_client_api)]
use crate::classic_bags_bank::classic_env;
#[cfg(classic_client_api)]
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(classic_client_api)]
fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn toggle_pvp_sets_the_flag_then_starts_the_countdown() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local toggle = C_PvP and C_PvP.TogglePVP or TogglePVP
        local function desired()
            local result = GetPVPDesired()
            return result == 1 or result == true
        end
        local events = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('PVP_TIMER_UPDATE')
        watcher:RegisterEvent('PLAYER_FLAGS_CHANGED')
        watcher:RegisterEvent('UNIT_FACTION')
        watcher:SetScript('OnEvent', function(_, event, unit)
            events[#events + 1] = event .. ':' .. tostring(unit)
        end)

        assert(not UnitIsPVP('player') and not desired())
        toggle()
        assert(UnitIsPVP('player') and desired())
        assert(table.concat(events, ' ') == 'PLAYER_FLAGS_CHANGED:player UNIT_FACTION:player')

        toggle()
        assert(UnitIsPVP('player') and not desired(), 'the flag stays for five minutes')
        assert(IsPVPTimerRunning() and GetPVPTimer() > 299000 and GetPVPTimer() <= 301000)
        local update = 'PVP_TIMER_UPDATE:player PLAYER_FLAGS_CHANGED:player UNIT_FACTION:player'
        assert(#events == 5 and table.concat(events, ' ', 3) == update)

        toggle()
        assert(desired() and not IsPVPTimerRunning() and #events == 8)
        "#,
    )
    .unwrap();
}

/// The simulated server clears both flags at the deadline. Until then a passed deadline gives 999.
#[test]
fn the_pvp_flag_goes_away_when_the_countdown_ends() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local toggle = C_PvP and C_PvP.TogglePVP or TogglePVP
        A_Admin.SetManualClock(100)
        assert(GetPVPTimer() == 301000)
        toggle()
        toggle()
        assert(GetPVPTimer() == 301000 and IsPVPTimerRunning())
        A_Admin.AdvanceTime(299)
        assert(GetPVPTimer() == 2000 and UnitIsPVP('player') and IsPVPTimerRunning())

        local events = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('PVP_TIMER_UPDATE')
        watcher:RegisterEvent('PLAYER_FLAGS_CHANGED')
        watcher:RegisterEvent('UNIT_FACTION')
        watcher:SetScript('OnEvent', function(_, event)
            assert(not UnitIsPVP('player') and not IsPVPTimerRunning(), 'one update')
            events[#events + 1] = event
        end)
        A_Admin.AdvanceTime(2)
        assert(table.concat(events, ' ') == 'PVP_TIMER_UPDATE PLAYER_FLAGS_CHANGED UNIT_FACTION')
        assert(not UnitIsPVP('player') and not IsPVPTimerRunning() and GetPVPTimer() == 301000)
        watcher:UnregisterAllEvents()

        toggle()
        toggle()
        A_Admin.SetPvPEnabled(true)
        assert(not IsPVPTimerRunning() and GetPVPTimer() == 301000)
        A_Admin.AdvanceTime(301)
        assert(UnitIsPVP('player') and GetPVPDesired(), 'a supplied choice stops the countdown')

        A_Admin.SetPVPTimer(true, 5000)
        assert(GetPVPTimer() == 999 and IsPVPTimerRunning(), 'the flag, not the time')
        A_Admin.SetPlayerPresent(false)
        assert(GetPVPTimer() == 0 and not IsPVPTimerRunning())
        "#,
    )
    .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn the_pvp_slash_command_shows_the_flag_on_the_player_frame() {
    let env = classic_env();
    env.exec(
        r#"
        local function typeLine(text)
            local editBox = DEFAULT_CHAT_FRAME.editBox
            editBox:SetText(text)
            editBox:SendText()
        end
        assert(not PlayerPVPIcon:IsShown())
        typeLine('/pvp')
        assert(PlayerPVPIcon:IsShown() and not PlayerPVPTimerText.timeLeft)
        typeLine('/pvp')
        assert(PlayerPVPIcon:IsShown() and PlayerPVPTimerText.timeLeft > 0)
        C_PvP.SetPVP(1)
        assert(GetPVPDesired() == true and not PlayerPVPTimerText.timeLeft)

        C_PvP.SetPVP(nil)
        A_Admin.SetManualClock(100)
        A_Admin.SetPVPTimer(true, 5000)
        A_Admin.AdvanceTime(.1)
        assert(not PlayerPVPIcon:IsShown(), 'the countdown has ended')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[cfg(classic_client_api)]
#[test]
fn a_unit_is_on_the_server_that_its_guid_names() {
    let env = classic_env();
    env.exec(
        r#"
        local function sameServer(guid)
            return C_PlayerInfo.UnitIsSameServer(PlayerLocation:CreateFromGUID(guid))
        end
        assert(C_PlayerInfo.UnitIsSameServer(PlayerLocation:CreateFromUnit('player')) == true)
        assert(sameServer('Player-1-000000AA') == true)
        assert(sameServer('Player-9999-00000001') == false)
        assert(sameServer('Creature-0-0-0-0-1-0000000001') == false)

        A_Admin.SetPartySize(1)
        assert(UnitIsSameServer('player') == true)
        assert(UnitIsSameServer('party1') == true, 'a member without a realm name')
        assert(UnitIsSameServer('party4') == false, 'no such unit')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// 892 Gnoll Casting Gloves fit the hands slot (10); 6948 Hearthstone fits none.
#[cfg(classic_client_api)]
#[test]
fn an_item_dropped_on_the_player_frame_goes_into_its_slot() {
    let env = classic_env();
    env.state().borrow_mut().player.equipped_items.clear();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 892, 1)
        A_Admin.AddBagItem(0, 2, 6948, 1)
        assert(C_PaperDollInfo.CanAutoEquipCursorItem() == false, 'empty cursor')

        C_Container.PickupContainerItem(0, 2)
        assert(C_PaperDollInfo.CanAutoEquipCursorItem() == false)
        PlayerFrame_OnReceiveDrag()
        assert(CursorHasItem(), 'the hearthstone stays on the cursor')
        ClearCursor()

        C_Container.PickupContainerItem(0, 1)
        assert(C_PaperDollInfo.CanAutoEquipCursorItem() == true)
        PlayerFrame_OnReceiveDrag()
        assert(not CursorHasItem() and GetInventoryItemID('player', 10) == 892)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// Few classic item rows have sockets, so the test supplies a ring with a prismatic one.
#[cfg(feature = "client-mists")]
fn socketed_ring_env() -> WowLuaEnv {
    let env = classic_env();
    let ring = wow_ui_sim::items::ItemInfo {
        socket_types: [7, 0, 0],
        ..wow_ui_sim::items::get_item(2933).unwrap().clone()
    };
    env.state().borrow_mut().item_overrides.insert(2933, ring);
    env
}

#[cfg(feature = "client-mists")]
#[test]
fn a_bag_item_with_sockets_opens_the_socket_panel() {
    let env = socketed_ring_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 2933, 1)
        A_Admin.AddBagItem(0, 2, 6948, 1)
        assert(C_Container.SocketContainerItem(0, 2) == false, 'no sockets')
        assert(C_Container.SocketContainerItem(0, 9) == false, 'no item')
        assert(C_Container.SocketContainerItem(0, 1) == true)
        assert(ItemSocketingFrame:IsShown())
        assert(C_ItemSocketInfo.GetNumSockets() == 1)
        assert(C_ItemSocketInfo.GetExistingSocketInfo(1) == nil)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// The gem is Bold Blood Garnet.
#[cfg(feature = "client-mists")]
#[test]
fn a_gem_from_the_cursor_goes_into_the_socket_of_the_item() {
    let env = socketed_ring_env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 2933, 1)
        A_Admin.AddBagItem(0, 2, 23095, 2)
        A_Admin.AddBagItem(0, 3, 6948, 1)
        C_Container.SocketContainerItem(0, 1)
        local container = ItemSocketingFrame.SocketingContainer
        assert(not container.ApplySocketsButton:IsEnabled())

        C_Container.PickupContainerItem(0, 3)
        container.Socket1:Click('LeftButton')
        assert(CursorHasItem(), 'the hearthstone is no gem')
        ClearCursor()

        C_Container.PickupContainerItem(0, 2)
        container.Socket1:Click('LeftButton')
        assert(C_ItemSocketInfo.GetNewSocketInfo(1) == 'Bold Blood Garnet')
        assert(not CursorHasItem(), 'the gem is in the bag and on the cursor')
        assert(C_Container.GetContainerItemID(0, 2) == 23095, 'the gem is back in its slot')
        assert(container.ApplySocketsButton:IsEnabled())

        container.ApplySocketsButton:Click()
        assert(C_ItemSocketInfo.GetExistingSocketInfo(1) == 'Bold Blood Garnet')
        assert(C_ItemSocketInfo.GetNewSocketInfo(1) == nil)
        assert(C_Container.GetContainerItemInfo(0, 2).stackCount == 1, 'one gem is used')
        assert(container.Socket1:IsEnabled() and not container.ApplySocketsButton:IsEnabled())
        local link = C_Container.GetContainerItemLink(0, 1)
        assert(link:find('item:2933::23095:', 1, true), link)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
