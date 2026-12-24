# Player commands of the older clients

## What it must do

- [ ] Wrath `TogglePVP()` and, on Mists, Era and Anniversary, `C_PvP.TogglePVP()` and `C_PvP.SetPVP(enablePVP)` change one PvP choice. On: `UnitIsPVP("player")` is true and no countdown runs. Off: the flag stays and a countdown of five minutes starts (VERIFIED text: `PVP_TOGGLE_OFF_VERBOSE`).
- [ ] A change fires `PLAYER_FLAGS_CHANGED("player")`, then `UNIT_FACTION("player")` (INFERRED order). `GetPVPDesired` returns the choice, not the flag. `IsPVPTimerRunning` and `GetPVPTimer` read the countdown.
- [ ] On Mists, Era and Anniversary a tainted caller of the two `C_PvP` members is refused (`HasRestrictions` in the documentation).
- [ ] All clients except Wrath: `C_PlayerInfo.UnitIsSameServer(playerLocation)` and the global `UnitIsSameServer(unit)` compare the server part of the GUIDs. Server 0 marks a made roster member without a realm: same server, as `UnitRealmRelationship` says (INFERRED).
- [ ] Wrath: the global `UnitIsSameServer(unit, unit)` compares two units in the same way (VERIFIED callers: `FriendsFrame.lua:1304`, `UnitPopup.lua:1172`; INFERRED: false for a unit that does not exist).
- [ ] All clients: `AutoEquipCursorItem()` puts the held item into its slot. All clients except Wrath: `C_PaperDollInfo.CanAutoEquipCursorItem()` tells if a slot takes it.
- [ ] Mists, Era and Anniversary: `C_Container.SocketContainerItem(bag, slot)` and `SocketInventoryItem(slot)` publish the sockets of the item and fire `SOCKET_INFO_UPDATE`, which opens the panel. The first returns false for an item without sockets.
- [ ] The same clients: `C_ItemSocketInfo.ClickSocketButton` proposes a gem held from a bag, and `AcceptSockets` writes it into the item link and uses up one gem, as [Wrath](wrath-item-socketing.md) does. INFERRED: an item of class Gem is a gem, and accepting sends `SOCKET_INFO_ACCEPT`, `BAG_UPDATE`, `SOCKET_INFO_SUCCESS`, `SOCKET_INFO_UPDATE`.

## Limits

- The flag stays when the countdown ends.
- Auto-equip does not put a held bag into a bag slot.
- Item rows of Mists have socket types only for items in the profession catalog and the shared item rows. Era has no items with sockets.

## Implementation inventory

- `src/c_api/c_pvp/pvp_flag.rs`, `src/c_api/c_player_info_guid/same_server.rs`, `src/c_api/item_spell/cursor_slot_compatibility.rs`, `src/c_api/container_socketing.rs`, `src/c_api/gem_socketing.rs`.

## Tests asserting this spec

- `tests/classic_player_commands.rs`, `tests/auto_equip_cursor.rs`, `tests/wrath_unit_menu_actions.rs`, `tests/classic_item_socketing_panel.rs`.
