# C_Debug

Clean-room answer 549 (Retail 70688, Forever 70707, Mists 70631). For PTR, Era and Anniversary the behavior is INFERRED.

## What it must do

- [ ] The Game and the Glue screens have the five calls below (VERIFIED). The simulator has no map debug data, as the public client.
- [ ] `GetMapDebugObjects(uiMapID)` returns an empty table (VERIFIED on Retail and Forever). `GetAllPortLocsForMap(uiMapID)` returns no value, also not nil (VERIFIED).
- [ ] `TeleportToMapDebugObject(debugObjectIndex)` returns no value and `TeleportToMapLocation(uiMapID, mapX, mapY)` returns `false`. Nobody moves (VERIFIED on Forever).
- [ ] `ToggleWindDebugMenu()` reads no argument, returns no value and opens no menu (VERIFIED).
- [ ] A missing argument or a value that is no number is an argument error with the usage text of the client (VERIFIED). The ranges are INFERRED.
- [ ] `PrintToDebugWindow` and `ViewInDebugWindow` do not exist (VERIFIED absent). The stock globals of the same names test for them. Only Wrath keeps them: its client was not read, and the page of patch 3.4.1 lists the first name.
- [ ] `FrameXMLDebug([level])` stores a given level and returns the stored one, 0 at first (VERIFIED). The simulator prints nothing for a level.

## HandleAtlasMemberCommand

- [ ] The global returns no value. On Mists it reads no argument; Retail and Forever need a text and give `Usage: HandleAtlasMemberCommand(atlas)` (VERIFIED). An unknown atlas is no error (VERIFIED). What the modern clients do with a known atlas is UNKNOWN; the simulator does nothing.

## Known gaps

`DashboardIsEnabled` is always false (INFERRED). `ToggleDebugCharInfo` returns no value (VERIFIED) and shows nothing.

## Tests asserting this spec

- `tests/debug_api.rs`
