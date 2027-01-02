# Wrath map units, score rows and long buffs

## What it must do

A server sends these rows to the 3.3.5 client. The simulator has no server, so an input supplies them and the default is none.

- [x] VERIFIED (FrameXML `WorldMapFrame.lua:856-975`): the world map shows the team members, flags and vehicles of `A_Admin.SetServerLists(json)` on the zone of their `uiMapID` and on no other map. A destroyed vehicle has no marker.
- [x] VERIFIED (FrameXML `WorldMapFrame.lua`): a dead player sees the marker of `A_Admin.SetDeathReleasePosition(uiMapID, x, y)`.
- [x] VERIFIED (FrameXML `WorldStateFrame.lua:113-175`): `worldStates` rows show as text rows or as a capture bar. A change sends `UPDATE_WORLD_STATES`.
- [x] VERIFIED (FrameXML `BuffFrame.lua:220`): `UnitAura` marks the buffs that go to the one icon. INFERRED: the mark is bit 28 of `SpellMisc.Attributes_7`, 200 spells in `data/blizzard/consolidated_buffs/wrath.rs` (`tools/gen_cast_times.py`).
- [x] VERIFIED (FrameXML `BattlefieldFrame.lua`): `CloseBattlefield` ends the talk of `A_Admin.OpenBattlemaster(name, canJoinAsGroup, instanceID...)` once, with `BATTLEFIELDS_CLOSED`.

## Tests asserting this spec

- `tests/wrath_host_lists.rs`, `tests/wrath_battlemaster_window.rs`.
