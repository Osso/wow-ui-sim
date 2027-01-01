# Player commands of the older clients

## What it must do

- [ ] Wrath `TogglePVP()` and, on the other clients, `C_PvP.TogglePVP()` and `C_PvP.SetPVP(enablePVP)` change one PvP choice. On: `UnitIsPVP("player")` is true and no countdown runs. Off: the flag stays and a countdown of five minutes starts (VERIFIED text: `PVP_TOGGLE_OFF_VERBOSE`).
- [ ] All clients have one state: the choice (`GetPVPDesired`), the PvP flag (`UnitIsPVP("player")`), the timer flag (`IsPVPTimerRunning`) and the deadline. The Booleans never read the time.
- [ ] `GetPVPTimer`: 0 without a player, 301000 with a clear timer flag, the remaining milliseconds + 1000 before the deadline, 999 with the flag still set at or after the deadline. VERIFIED on Retail and Mists (clean-room answer 191); INFERRED on the other clients.
- [ ] VERIFIED on Retail and Mists: the client does not clear a flag by its clock. INFERRED: the simulated server clears the PvP flag and the timer flag in one player-flags update when the five minutes end.
- [ ] An update fires `PVP_TIMER_UPDATE("player")` if the deadline is set or reset, then `PLAYER_FLAGS_CHANGED("player")` (VERIFIED order on Retail and Mists), then `UNIT_FACTION("player")` (INFERRED; VERIFIED consumer: `PlayerFrame.lua` of each client). INFERRED: the clear of the timer flag resets the deadline. `A_Admin.SetPvPEnabled(true)` clears a running countdown too.
- [ ] On all clients except Wrath a tainted caller of the two `C_PvP` members is refused (`HasRestrictions` in the documentation).
- [ ] All clients except Wrath: `C_PlayerInfo.UnitIsSameServer(playerLocation)` and the global `UnitIsSameServer(unit)` compare the server part of the GUIDs. Server 0 marks a made roster member without a realm: same server, as `UnitRealmRelationship` says (INFERRED).
- [ ] Wrath: the global `UnitIsSameServer(unit, unit)` compares two units in the same way (VERIFIED callers: `FriendsFrame.lua:1304`, `UnitPopup.lua:1172`; INFERRED: false for a unit that does not exist).
- [ ] All clients: `AutoEquipCursorItem()` puts the held item into its slot. All clients except Wrath: `C_PaperDollInfo.CanAutoEquipCursorItem()` tells if a slot takes it.
- [ ] Mists, Era and Anniversary: `C_Container.SocketContainerItem(bag, slot)` and `SocketInventoryItem(slot)` publish the sockets of the item and fire `SOCKET_INFO_UPDATE`, which opens the panel. The first returns false for an item without sockets.
- [ ] The same clients: `C_ItemSocketInfo.ClickSocketButton` proposes a gem held from a bag, and `AcceptSockets` writes it into the item link and uses up one gem, as [Wrath](wrath-item-socketing.md) does. INFERRED: an item of class Gem is a gem, and accepting sends `SOCKET_INFO_ACCEPT`, `BAG_UPDATE`, `SOCKET_INFO_SUCCESS`, `SOCKET_INFO_UPDATE`.

## Limits

- The simulated server accepts each [request](pvp-flag-requests.md) at once.
- Auto-equip does not put a held bag into a bag slot.
- Item rows of Mists have socket types only for items in the profession catalog and the shared item rows. Era has no items with sockets.

## Implementation inventory

- `src/c_api/c_pvp/pvp_flag.rs`, `crates/sim-system/src/c_api/c_player_info_guid/same_server.rs`, `src/c_api/item_spell/cursor_slot_compatibility.rs`, `crates/sim-items/src/c_api/container_socketing.rs`, `crates/sim-items/src/c_api/gem_socketing.rs`.

## Tests asserting this spec

- `tests/classic_player_commands.rs`, `tests/auto_equip_cursor.rs`, `tests/wrath_unit_menu_actions.rs`, `tests/classic_item_socketing_panel.rs`.
