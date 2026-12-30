# CinematicModel camera inputs

CinematicModel objects, including XML-created objects, have all methods of `FrameAPICinematicModelDocumentation.lua` in each client except Wrath, which has no such file. PlayerModel, DressUpModel and ordinary Frame objects do not gain them. They do not change rendered output because 3D model rendering is intentionally unsupported.

- `SetFacingLeft` accepts a boolean or an omitted value; `InitializeCamera` and `InitializePanCamera` accept a number or an omitted value.
- `SetTargetDistance`, `SetHeightFactor`, `SetPanDistance`, `SetAnimOffset`, `SetCreatureData`, `SetSpellVisualKit` and `EquipItem` require a number.
- `SetFadeTimes`, `SetJumpInfo` and `StartPan` require two numbers.
- `StopPan` and `UnequipItems` have no arguments. The original recruiter window calls `UnequipItems` for each recruit that it shows.

## Best-guess basis (best-guess, native UNKNOWN)

The pinned Retail, PTR and WoW Forever `Blizzard_APIDocumentationGenerated/FrameAPICinematicModelDocumentation.lua:20,92,154`, and Mists, Era and Anniversary versions at lines 19, 85 and 141, declare these CinematicModel methods (`InitializeCamera` at line 20 or 19). `SetHeightFactor` is declared at line 113 (Retail, PTR, WoW Forever) or 104 (Mists, Era, Anniversary). `Blizzard_GarrisonMissionTemplates.xml:1172` calls it, and the same OnLoad calls `InitializeCamera` at line 1174 after `SetDisplayInfo`, `SetTargetDistance`, `SetHeightFactor`, and `SetFacing`. `Blizzard_GarrisonTemplates/Blizzard_GarrisonMissionTemplates.lua:2947` calls `SetFacingLeft` on its model children; `Blizzard_GarrisonMissionTemplates.xml:907` calls `SetTargetDistance`. The simulator's no-render behavior is an explicit permanent limitation, not native evidence.

## Known gaps

3D camera and model rendering are unsupported. Native validation beyond the documented argument types is unknown.
